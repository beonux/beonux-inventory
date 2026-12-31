/* How long a search takes with about ten thousand parts, ten times what Beonux has. It fails over a limit that a person would notice. */
import { make } from './lists.mjs';

const LIMIT = 50;
const { parts, ask } = make('en', 140);
let slowest = 0;
for (const question of ['l', 'li', 'wifi', 'photos', 'passwrod', 'mit rust', 'zzzzqq', 'david tolnay']) {
  const times = Array.from({ length: 21 }, () => {
    const began = performance.now();
    ask(question);
    return performance.now() - began;
  }).sort((one, two) => one - two);
  slowest = Math.max(slowest, times[10]);
  console.log(`${times[10].toFixed(2).padStart(7)} ms  ${question}`);
}
console.log(`${parts.length} parts, slowest ${slowest.toFixed(2)} ms, limit ${LIMIT} ms`);
process.exitCode = slowest > LIMIT ? 1 : 0;
