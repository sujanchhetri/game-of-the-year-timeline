/**
 * "Played it" tracker: remembers ticks in localStorage, fills the progress
 * meter, bursts confetti and celebrates when every winner is played.
 */
import { burst } from './confetti.js';
const KEY = 'game-of-the-year-timeline:played';
function load() {
    try {
        const raw = JSON.parse(localStorage.getItem(KEY) ?? '[]');
        return Array.isArray(raw) ? raw.filter((x) => typeof x === 'string') : [];
    }
    catch {
        return [];
    }
}
function save(ids) {
    try {
        localStorage.setItem(KEY, JSON.stringify(ids));
    }
    catch {
        /* storage unavailable (private mode): ticks still work for this visit */
    }
}
export function startTracker() {
    const boxes = Array.from(document.querySelectorAll('.entry > input[type=checkbox]'));
    const fill = document.querySelector('.progress .meter i');
    const toast = document.querySelector('.toast');
    if (!boxes.length)
        return;
    const saved = new Set(load());
    for (const b of boxes)
        b.checked = saved.has(b.id);
    const update = () => {
        const done = boxes.filter((b) => b.checked).length;
        if (fill)
            fill.style.width = `${(done / boxes.length) * 100}%`;
        return done;
    };
    update();
    for (const b of boxes) {
        b.addEventListener('change', () => {
            save(boxes.filter((x) => x.checked).map((x) => x.id));
            const done = update();
            if (!b.checked)
                return;
            const target = b.parentElement?.querySelector('.played') ?? b.parentElement;
            if (target)
                burst(target);
            if (done === boxes.length) {
                burst(document.body, true);
                if (toast) {
                    toast.classList.add('show');
                    window.setTimeout(() => toast.classList.remove('show'), 5000);
                }
            }
        });
    }
    document.querySelector('.reset')?.addEventListener('click', () => {
        for (const b of boxes)
            b.checked = false;
        save([]);
        update();
    });
}
