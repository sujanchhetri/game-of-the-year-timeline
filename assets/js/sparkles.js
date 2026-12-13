/** Twinkling gold sparkles that orbit the hero trophy and drift upward. */
import { fitCanvas, rand, reducedMotion } from './motion.js';
export function startSparkles(canvas) {
    if (reducedMotion())
        return;
    let ctx = fitCanvas(canvas);
    let w = canvas.clientWidth;
    let h = canvas.clientHeight;
    const make = () => ({
        angle: rand(0, Math.PI * 2),
        radius: rand(0.18, 0.48),
        speed: rand(0.002, 0.008) * (Math.random() < 0.5 ? -1 : 1),
        rise: rand(0.05, 0.35),
        y: rand(-0.4, 0.4),
        size: rand(0.8, 2.6),
        phase: rand(0, Math.PI * 2),
    });
    const sparks = Array.from({ length: 70 }, make);
    new ResizeObserver(() => {
        ctx = fitCanvas(canvas);
        w = canvas.clientWidth;
        h = canvas.clientHeight;
    }).observe(canvas);
    let visible = true;
    new IntersectionObserver(([e]) => {
        visible = e.isIntersecting;
        if (visible)
            requestAnimationFrame(frame);
    }).observe(canvas);
    function frame(t) {
        if (!visible || !ctx)
            return;
        ctx.clearRect(0, 0, w, h);
        const cx = w / 2;
        const cy = h / 2;
        const scale = Math.min(w, h);
        for (const s of sparks) {
            s.angle += s.speed;
            s.y -= s.rise * 0.004;
            if (s.y < -0.55)
                Object.assign(s, make(), { y: 0.5 });
            const x = cx + Math.cos(s.angle) * s.radius * scale;
            const y = cy + s.y * scale + Math.sin(s.angle) * s.radius * scale * 0.25;
            const twinkle = 0.5 + 0.5 * Math.sin(t / 260 + s.phase);
            const r = s.size * (0.6 + twinkle * 0.8);
            ctx.globalAlpha = 0.25 + twinkle * 0.75;
            ctx.fillStyle = '#ffe29a';
            ctx.shadowColor = '#f2c14e';
            ctx.shadowBlur = 10;
            // four-point glint
            ctx.beginPath();
            ctx.moveTo(x, y - r * 2.4);
            ctx.quadraticCurveTo(x, y, x + r * 2.4, y);
            ctx.quadraticCurveTo(x, y, x, y + r * 2.4);
            ctx.quadraticCurveTo(x, y, x - r * 2.4, y);
            ctx.quadraticCurveTo(x, y, x, y - r * 2.4);
            ctx.fill();
        }
        ctx.globalAlpha = 1;
        requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
}
