import { shallowRef } from 'vue';

export type Inline = { kind: 'text' | 'math'; value: string };
export type Block = { kind: 'text'; parts: Inline[] } | { kind: 'table'; rows: Inline[][][] };

const isRow = (line: string) => /^\s*\|.*\|\s*$/.test(line);
const isDivider = (line: string) => /^[\s|:-]+$/.test(line);

/** Rumus ditulis di antara tanda $...$. Tanda $ biasa ditulis \$. */
export function parseInline(text: string): Inline[] {
    return text
        .split(/(?<!\\)\$((?:\\\$|[^$\n])+)(?<!\\)\$/)
        .map((value, index): Inline => ({
            kind: index % 2 ? 'math' : 'text',
            value: index % 2 ? value : value.replaceAll('\\$', '$'),
        }))
        .filter((part) => part.value !== '');
}

/** Baris yang diapit tanda | menjadi tabel, sisanya teks biasa. Baris kosong memisahkan dua tabel. */
export function parseBlocks(source: string): Block[] {
    const blocks: Block[] = [];
    let text: string[] = [];
    const flush = () => {
        const joined = text.join('\n').trim();
        if (joined) {
            blocks.push({ kind: 'text', parts: parseInline(joined) });
        }
        text = [];
    };

    for (const line of source.split('\n')) {
        if (!isRow(line)) {
            text.push(line);
            continue;
        }
        const separated = text.length > 0;
        flush();
        const last = blocks.at(-1);
        const table = last?.kind === 'table' && !separated ? last : { kind: 'table' as const, rows: [] };
        if (table !== last) {
            blocks.push(table);
        }
        if (!isDivider(line)) {
            table.rows.push(
                line
                    .trim()
                    .slice(1, -1)
                    .split('|')
                    .map((cell) => parseInline(cell.trim())),
            );
        }
    }
    flush();
    return blocks;
}

type RenderMath = (source: string) => string;
export const renderMath = shallowRef<RenderMath | null>(null);
let loading = false;

/** KaTeX hanya diunduh saat ada soal yang memakai rumus. */
export function loadMath() {
    if (loading) {
        return;
    }
    loading = true;
    Promise.all([import('katex'), import('katex/dist/katex.min.css')])
        .then(([{ default: katex }]) => {
            renderMath.value = (source) => katex.renderToString(source, { throwOnError: false, trust: false });
        })
        .catch(() => {
            loading = false;
        });
}
