/* Every question of tests/questions.json gets the answers that the file expects.
   With --answers it prints what the search finds. A person reads that before it goes into the file. */
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { make } from './lists.mjs';

const { questions } = JSON.parse(readFileSync(new URL('questions.json', import.meta.url), 'utf8'));
const lists = { en: make('en'), fr: make('fr') };
const found = (language, question) => lists[language].ask(question).map(([at]) => lists[language].parts[at].id);

if (process.argv.includes('--answers')) {
  questions.forEach(({ language, question }) => console.log(JSON.stringify([language, question, found(language, question)])));
} else {
  questions.forEach(({ language, question, answers, why }) =>
    test(`${language}, "${question}": ${why}`, () => assert.deepEqual(found(language, question), answers)));
}
