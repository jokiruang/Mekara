const DELIMITERS = [';', '\t', ','];

/** Pemisah ditebak dari baris pertama. Sel berkutip boleh berisi pemisah, baris baru, dan kutip ganda (""). */
export function parseCsv(source: string): string[][] {
    const text = source.replace(/^\uFEFF/, '');
    const header = text.split('\n', 1)[0] ?? '';
    const count = (mark: string) => header.split(mark).length;
    const delimiter = DELIMITERS.reduce((best, mark) => (count(mark) > count(best) ? mark : best));

    const rows: string[][] = [];
    let row: string[] = [];
    let cell = '';
    let quoted = false;
    const endRow = () => {
        row.push(cell.trim());
        if (row.some(Boolean)) {
            rows.push(row);
        }
        row = [];
        cell = '';
    };
    for (let at = 0; at < text.length; at++) {
        const char = text[at];
        if (quoted && char === '"' && text[at + 1] === '"') {
            cell += '"';
            at++;
        } else if (char === '"' && (quoted || cell === '')) {
            quoted = !quoted;
        } else if (!quoted && char === delimiter) {
            row.push(cell.trim());
            cell = '';
        } else if (!quoted && char === '\n') {
            endRow();
        } else {
            cell += char;
        }
    }
    endRow();
    return rows;
}

/** Bentuk tabel yang dibaca RichText. Tanda | di dalam sel diganti karena dipakai sebagai batas kolom. */
export function toTable(rows: string[][]): string {
    const width = Math.max(...rows.map((row) => row.length));
    return rows
        .map((row) =>
            Array.from({ length: width }, (_, at) => (row[at] ?? '').replace(/\s+/g, ' ').replaceAll('|', '/')),
        )
        .map((row) => `| ${row.join(' | ')} |`)
        .join('\n');
}
