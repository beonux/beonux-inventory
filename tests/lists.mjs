/* The parts of tests/inventory.json, ready to be searched in both languages. */
import { execFileSync } from 'node:child_process';
import '../web/search.js';

const here = new URL('.', import.meta.url).pathname;
const python = (...words) => JSON.parse(execFileSync('python3', words, { maxBuffer: 1 << 26 }));
const words = python('-c', 'import json,sys,tomllib;print(json.dumps(tomllib.load(open(sys.argv[1],"rb"))))', `${here}../web/words.toml`);
const makers = { beonux: 'Beonux', arch: 'Arch Linux', cachyos: 'CachyOS' };

export const make = (language, times = 1) => {
  const list = python(`${here}../web/parts_list.py`, `${here}inventory.json`, language);
  const parts = Array.from({ length: times }, () => list.parts).flat();
  const label = (field, value) => field === 'kind' ? words[language].kinds[value] : makers[value];
  return { parts, same: list.same, ask: globalThis.beonuxSearch(parts, list.same, label) };
};
