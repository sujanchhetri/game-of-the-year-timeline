/** Pointer-driven card tilt with a moving glare, and scroll-triggered reveals. */
import { finePointer, reducedMotion } from './motion.js';
export function startTilt(selector) {
    if (reducedMotion() || !finePointer())
        return;
    for (const card of document.querySelectorAll(selector)) {
        card.addEventListener('pointermove', (e) => {
            const r = card.getBoundingClientRect();
            const px = (e.clientX - r.left) / r.width;
            const py = (e.clientY - r.top) / r.height;
            card.style.setProperty('--rx', `${(0.5 - py) * 10}deg`);
            card.style.setProperty('--ry', `${(px - 0.5) * 12}deg`);
            card.style.setProperty('--gx', `${px * 100}%`);
            card.style.setProperty('--gy', `${py * 100}%`);
            card.classList.add('tilting');
        });
        card.addEventListener('pointerleave', () => {
            card.classList.remove('tilting');
            card.style.removeProperty('--rx');
            card.style.removeProperty('--ry');
        });
    }
}
/** Adds `.in` to elements as they scroll into view (once). */
export function startReveal(selector) {
    const els = document.querySelectorAll(selector);
    if (reducedMotion() || !('IntersectionObserver' in window)) {
        els.forEach((el) => el.classList.add('in'));
        return;
    }
    const io = new IntersectionObserver((entries) => {
        for (const e of entries) {
            if (e.isIntersecting) {
                e.target.classList.add('in');
                io.unobserve(e.target);
            }
        }
    }, { rootMargin: '0px 0px -8% 0px' });
    els.forEach((el) => io.observe(el));
}
