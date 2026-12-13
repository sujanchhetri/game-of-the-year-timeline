/** Entry point: wires up every interactive piece of the page. */
import { startCounters } from './counters.js';
import { startReveal, startTilt } from './interactions.js';
import { startSearch } from './search.js';
import { startSparkles } from './sparkles.js';
import { startTracker } from './tracker.js';
/** On narrow screens the agreement table stacks; label each cell with its column. */
function labelStackedTables() {
    for (const table of document.querySelectorAll('table.stack')) {
        const heads = Array.from(table.rows[0]?.cells ?? []).map((c) => c.textContent ?? '');
        for (const row of Array.from(table.tBodies[0]?.rows ?? [])) {
            Array.from(row.cells).forEach((cell, i) => {
                if (cell.tagName === 'TD')
                    cell.dataset.l = heads[i] ?? '';
            });
        }
    }
}
labelStackedTables();
const sparkle = document.querySelector('.trophy canvas');
if (sparkle)
    startSparkles(sparkle);
startTracker();
startCounters('.stat b');
startTilt('.card');
startReveal('.panel, .matrix tbody tr, footer');
startSearch();
document.documentElement.classList.add('js');
