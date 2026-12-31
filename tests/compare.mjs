/* The website and the Rust library must agree. Ten thousand random questions go to both, in both languages.
   The numbers are the same in each run, unless another start is given: node tests/compare.mjs 7 */
import { spawnSync } from 'node:child_process';
import { make } from './lists.mjs';

let state = Number(process.argv[2] || 1);
const random = below => {
  state = (state * 48271) % 2147483647;
  return state % below;
};
const here = new URL('.', import.meta.url).pathname;
const signs = [...'abcdefghijklmnopqrstuvwxyz0123456789+-. éÇñŒßİKÅ’"\\/\u0301\u0940😀音'];
const some = text => text.slice(random(3), 1 + random(text.length));
const mistyped = text => {
  const at = random(text.length);
  return text.slice(0, at) + signs[random(signs.length)] + text.slice(at + random(2));
};

let different = 0;
for (const language of ['en', 'fr']) {
  const { parts, ask } = make(language);
  const known = parts.flatMap(part => `${part.name} ${part.words} ${part.what} ${part.licence} ${part.why}`.split(/\s+/)).filter(Boolean);
  const word = () => {
    const one = known[random(known.length)];
    return random(9) ? [one, some(one), mistyped(one), Array.from({ length: random(9) }, () => signs[random(signs.length)]).join('')][random(4)] : ['wi', 'fi', 'wi-fi', 'kiwi', 'fish'][random(5)];
  };
  const questions = Array.from({ length: 5000 }, () => Array.from({ length: 1 + random(4) }, word).join([' ', '-', ' '][random(3)]));
  const program = `${here}../target/release/beonux-inventory`;
  const call = ['--file', `${here}inventory.json`, '--language', language, '--most', '100000'];
  const answered = spawnSync(program, call, { input: questions.join('\n'), encoding: 'utf8', maxBuffer: 1 << 30 });
  if (answered.status) throw new Error(answered.stderr);
  answered.stdout.trimEnd().split('\n').forEach((line, at) => {
    const ours = JSON.parse(line).parts.map(part => part.id);
    const scored = ask(questions[at]);
    const theirs = scored.map(([place]) => parts[place].id);
    if (ours.join() === theirs.join()) return;
    different += 1;
    if (different > 5) return;
    const first = ours.findIndex((id, place) => id !== theirs[place]);
    console.log(`${language}, ${JSON.stringify(questions[at])}: Rust ${ours.slice(first, first + 3)}, web ${theirs.slice(first, first + 3)}, scores ${scored.slice(first, first + 3).map(([, score]) => score)}`);
  });
}
console.log(`compare: 10000 questions, ${different} with another answer`);
process.exitCode = different ? 1 : 0;
