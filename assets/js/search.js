/**
 * "Find a game": searches every category on the page (built from the DOM, so
 * it always matches the data) and lists each year and category a game appears in.
 */
const norm = (s) => s.normalize('NFKD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();
function buildIndex() {
    const hits = [];
    for (const entry of document.querySelectorAll('.entry')) {
        const year = entry.querySelector('.badge')?.textContent?.trim() ?? '';
        const details = entry.querySelector('details.all');
        if (!details)
            continue;
        for (const section of details.querySelectorAll('.cat')) {
            const category = section.querySelector('h4')?.textContent ?? '';
            for (const li of section.querySelectorAll('li')) {
                hits.push({
                    year,
                    category,
                    name: li.querySelector('b')?.textContent ?? '',
                    credit: li.querySelector('small')?.textContent ?? '',
                    won: li.classList.contains('won'),
                    entry,
                    details,
                    section,
                });
            }
        }
    }
    return hits;
}
const el = (tag, cls, text) => {
    const n = document.createElement(tag);
    if (cls)
        n.className = cls;
    if (text !== undefined)
        n.textContent = text;
    return n;
};
export function startSearch() {
    const input = document.querySelector('#find');
    const out = document.querySelector('#find-results');
    const status = document.querySelector('#find-status');
    if (!input || !out || !status)
        return;
    let index = null;
    const render = () => {
        const q = norm(input.value);
        out.replaceChildren();
        if (q.length < 2) {
            status.textContent = 'Type at least 2 letters: a game, studio, actor or composer.';
            return;
        }
        index ?? (index = buildIndex());
        const words = q.split(' ');
        const matches = index.filter((h) => {
            const hay = norm(`${h.name} ${h.credit}`);
            return words.every((w) => hay.includes(w));
        });
        // Group by game name so each game is one row with its appearances.
        const groups = new Map();
        for (const h of matches) {
            const k = `${norm(h.name)}|${h.year}`;
            const g = groups.get(k);
            if (g)
                g.push(h);
            else
                groups.set(k, [h]);
        }
        const rows = [...groups.values()].sort((a, b) => Number(b[0].year) - Number(a[0].year) || b.filter((h) => h.won).length - a.filter((h) => h.won).length);
        const wins = matches.filter((h) => h.won).length;
        status.textContent = matches.length
            ? `${matches.length} nomination${matches.length === 1 ? '' : 's'}, ${wins} win${wins === 1 ? '' : 's'}, across ${rows.length} result${rows.length === 1 ? '' : 's'}.`
            : 'No matches. Try a shorter name.';
        for (const group of rows.slice(0, 40)) {
            const first = group[0];
            const li = el('li', 'hit');
            const head = el('div', 'hit-head');
            head.append(el('span', 'hit-year', first.year), el('b', undefined, first.name));
            if (first.credit)
                head.append(el('small', 'hit-credit', first.credit));
            const w = group.filter((h) => h.won).length;
            head.append(el('span', 'hit-count', w ? `${w} won · ${group.length} nominated` : `${group.length} nominated`));
            li.append(head);
            const cats = el('ul', 'hit-cats');
            for (const h of group) {
                const b = el('button', h.won ? 'won' : '', h.category);
                b.type = 'button';
                b.title = h.won ? 'Won' : 'Nominated';
                b.addEventListener('click', () => jump(h));
                const c = el('li');
                c.append(b);
                cats.append(c);
            }
            li.append(cats);
            out.append(li);
        }
    };
    let t = 0;
    input.addEventListener('input', () => {
        window.clearTimeout(t);
        t = window.setTimeout(render, 120);
    });
    render();
}
/** Open the year's category list, scroll to the category and flash it. */
function jump(h) {
    h.details.open = true;
    h.section.scrollIntoView({ behavior: 'smooth', block: 'center' });
    h.section.classList.remove('flash');
    void h.section.offsetWidth;
    h.section.classList.add('flash');
}
