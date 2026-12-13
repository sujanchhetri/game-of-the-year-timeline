/** Counts stat numbers up from zero the first time they scroll into view. */
import { reducedMotion } from './motion.js';
export function startCounters(selector) {
    const els = Array.from(document.querySelectorAll(selector));
    if (reducedMotion() || !('IntersectionObserver' in window))
        return;
    const run = (el) => {
        const text = el.textContent ?? '';
        const m = text.match(/^(\D*)(\d[\d,]*)(\D*)$/);
        if (!m)
            return;
        const [, before, digits, after] = m;
        const target = Number(digits.replace(/,/g, ''));
        const start = performance.now();
        const dur = 1200 + Math.min(target, 400) * 2;
        const step = (now) => {
            const p = Math.min(1, (now - start) / dur);
            const eased = 1 - Math.pow(1 - p, 4);
            el.textContent = `${before}${Math.round(target * eased).toLocaleString('en')}${after}`;
            if (p < 1)
                requestAnimationFrame(step);
            else
                el.textContent = text;
        };
        requestAnimationFrame(step);
    };
    const io = new IntersectionObserver((entries) => {
        for (const e of entries) {
            if (e.isIntersecting) {
                run(e.target);
                io.unobserve(e.target);
            }
        }
    });
    els.forEach((el) => io.observe(el));
}
