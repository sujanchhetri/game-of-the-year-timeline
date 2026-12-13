/**
 * "Played it" tracker: remembers ticks in localStorage, fills the progress
 * meter, bursts confetti and celebrates when every winner is played.
 */
import { burst } from './confetti.js';

const KEY = 'game-of-the-year-timeline:played';

function load(): string[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(raw) ? raw.filter((x): x is string => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

function save(ids: string[]): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(ids));
  } catch {
    /* storage unavailable (private mode): ticks still work for this visit */
  }
}

export function startTracker(): void {
  const boxes = Array.from(document.querySelectorAll<HTMLInputElement>('.entry > input[type=checkbox]'));
  const fill = document.querySelector<HTMLElement>('.progress .meter i');
  const toast = document.querySelector<HTMLElement>('.toast');
  if (!boxes.length) return;

  const saved = new Set(load());
  for (const b of boxes) b.checked = saved.has(b.id);

  const update = (): number => {
    const done = boxes.filter((b) => b.checked).length;
    if (fill) fill.style.width = `${(done / boxes.length) * 100}%`;
    return done;
  };
  update();

  for (const b of boxes) {
    b.addEventListener('change', () => {
      save(boxes.filter((x) => x.checked).map((x) => x.id));
      const done = update();
      if (!b.checked) return;
      const target = b.parentElement?.querySelector('.played') ?? b.parentElement;
      if (target) burst(target);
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
    for (const b of boxes) b.checked = false;
    save([]);
    update();
  });
}
