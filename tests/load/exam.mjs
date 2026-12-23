// Load test alur siswa: login, dashboard, mulai tryout, simpan jawaban berkala, selesai, lihat hasil.
//
// Jalankan hanya ke demo server (lihat examples/demo_server.rs), jangan ke production:
//   node tests/load/exam.mjs [jumlah siswa, maks 500] [detik mengerjakan] [url]
const [users = 100, seconds = 30, base = 'http://localhost:8100'] = process.argv.slice(2);
const stats = new Map();
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

function track(name, ms, ok) {
    const row = stats.get(name) ?? { times: [], failed: 0 };
    row.times.push(ms);
    row.failed += ok ? 0 : 1;
    stats.set(name, row);
}

class Student {
    cookies = new Map();
    constructor(id) {
        this.id = id;
    }
    async call(name, path, body) {
        const headers = { cookie: [...this.cookies].map((pair) => pair.join('=')).join('; ') };
        if (body !== undefined) {
            Object.assign(headers, {
                accept: 'application/json',
                'content-type': 'application/json',
                'x-xsrf-token': decodeURIComponent(this.cookies.get('XSRF-TOKEN') ?? ''),
            });
        }
        const started = performance.now();
        try {
            const response = await fetch(base + path, {
                method: body === undefined ? 'GET' : 'POST',
                headers,
                body: body === undefined ? undefined : JSON.stringify(body),
                redirect: 'manual',
            });
            const text = await response.text();
            for (const cookie of response.headers.getSetCookie()) {
                const [pair] = cookie.split(';');
                this.cookies.set(pair.slice(0, pair.indexOf('=')), pair.slice(pair.indexOf('=') + 1));
            }
            const json = response.headers.get('content-type')?.includes('json') ? JSON.parse(text) : null;
            const ok = response.status < 400 && json?.ok !== false;
            track(
                ok ? name : `${name} (${response.status} ${json?.problems?.[0] ?? ''})`,
                performance.now() - started,
                ok,
            );
            return json;
        } catch (error) {
            track(`${name} (${error.cause?.code ?? error.message})`, performance.now() - started, false);
            return null;
        }
    }
    async run() {
        await sleep(Math.random() * 5000);
        await this.call('login', `/demo/login/${this.id}`);
        await this.call('halaman dashboard', '/dashboard');
        await this.call('halaman katalog', '/catalog');
        const content = Number(process.env.CONTENT_ID ?? 5);
        const attempt = (await this.call('mulai ujian', '/api/attempts', { content_id: content }))?.id;
        if (!attempt) {
            return;
        }
        await this.call('halaman ujian', `/exam/${attempt}`);
        const room = await this.call('state ujian', `/api/attempts/${attempt}`);
        const section = room.sections.find((item) => item.status === 'active');
        const until = Date.now() + seconds * 1000;
        for (let revision = 1; Date.now() < until; revision += 1) {
            await sleep(1000 + Math.random() * 3000);
            const question = room.questions[revision % room.questions.length];
            const answer = { pg: 'B', majemuk: ['A', 'C'], benar_salah: [true, false, true], isian_angka: '2,5' };
            await this.call('simpan jawaban', `/api/attempts/${attempt}/answers`, {
                answers: [{ question_id: question.id, answer: answer[question.kind], flagged: false, revision }],
            });
        }
        await this.call('selesai', `/api/attempts/${attempt}/sections/${section.id}/finish`, {});
        await this.call('halaman hasil', `/results/${attempt}`);
    }
}

const started = Date.now();
await Promise.all(Array.from({ length: Number(users) }, (_, index) => new Student(index + 1).run()));
const elapsed = (Date.now() - started) / 1000;
const total = [...stats.values()].reduce((sum, row) => sum + row.times.length, 0);
console.log(`${users} siswa, ${total} request, ${(total / elapsed).toFixed(0)} request/detik`);
console.table(
    Object.fromEntries(
        [...stats].map(([name, { times, failed }]) => {
            times.sort((a, b) => a - b);
            const at = (part) => Math.round(times[Math.min(times.length - 1, Math.floor(times.length * part))]);
            return [
                name,
                { jumlah: times.length, gagal: failed, 'p50 ms': at(0.5), 'p95 ms': at(0.95), 'maks ms': at(1) },
            ];
        }),
    ),
);
process.exitCode = [...stats.values()].some((row) => row.failed) ? 1 : 0;
