/** Gold confetti bursts drawn on a full-screen overlay canvas. */
import { fitCanvas, rand, reducedMotion } from './motion.js';

interface Bit {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  size: number;
  spin: number;
  angle: number;
  color: string;
  star: boolean;
}

const COLORS = ['#f2c14e', '#ffe29a', '#fff7dc', '#c8901f', '#ffffff'];
let canvas: HTMLCanvasElement | null = null;
let ctx: CanvasRenderingContext2D | null = null;
let bits: Bit[] = [];
let animating = false;

function ensureCanvas(): void {
  if (canvas) return;
  canvas = document.createElement('canvas');
  canvas.className = 'burst-layer';
  canvas.setAttribute('aria-hidden', 'true');
  document.body.appendChild(canvas);
  ctx = fitCanvas(canvas);
  new ResizeObserver(() => (ctx = canvas ? fitCanvas(canvas) : null)).observe(canvas);
}

function star(c: CanvasRenderingContext2D, r: number): void {
  c.beginPath();
  for (let i = 0; i < 10; i++) {
    const rad = i % 2 ? r * 0.45 : r;
    const a = (i * Math.PI) / 5 - Math.PI / 2;
    c.lineTo(Math.cos(a) * rad, Math.sin(a) * rad);
  }
  c.closePath();
  c.fill();
}

/** Burst from the centre of an element. `big` rains over the whole screen. */
export function burst(from: Element, big = false): void {
  if (reducedMotion()) return;
  ensureCanvas();
  const r = from.getBoundingClientRect();
  const cx = r.left + r.width / 2;
  const cy = r.top + r.height / 2;
  const n = big ? 180 : 30;
  for (let i = 0; i < n; i++) {
    const a = rand(0, Math.PI * 2);
    const speed = big ? rand(2, 9) : rand(1.5, 5.5);
    bits.push({
      x: big ? rand(0, window.innerWidth) : cx,
      y: big ? rand(-60, window.innerHeight * 0.25) : cy,
      vx: Math.cos(a) * speed,
      vy: Math.sin(a) * speed - (big ? 1 : 2),
      life: 1,
      size: rand(3, big ? 9 : 7),
      spin: rand(-0.25, 0.25),
      angle: rand(0, Math.PI),
      color: COLORS[Math.floor(Math.random() * COLORS.length)],
      star: Math.random() < 0.3,
    });
  }
  if (!animating) {
    animating = true;
    requestAnimationFrame(tick);
  }
}

function tick(): void {
  if (!ctx || !canvas) return;
  ctx.clearRect(0, 0, canvas.clientWidth, canvas.clientHeight);
  for (const b of bits) {
    b.vy += 0.15;
    b.vx *= 0.985;
    b.x += b.vx;
    b.y += b.vy;
    b.angle += b.spin;
    b.life -= 0.011;
    ctx.save();
    ctx.globalAlpha = Math.max(0, b.life);
    ctx.translate(b.x, b.y);
    ctx.rotate(b.angle);
    ctx.fillStyle = b.color;
    if (b.star) star(ctx, b.size * 0.7);
    else ctx.fillRect(-b.size / 2, -b.size / 4, b.size, b.size / 2);
    ctx.restore();
  }
  bits = bits.filter((b) => b.life > 0 && b.y < window.innerHeight + 40);
  if (bits.length) requestAnimationFrame(tick);
  else {
    animating = false;
    ctx.clearRect(0, 0, canvas.clientWidth, canvas.clientHeight);
  }
}
