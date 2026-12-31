/* What holds for any question, tried with a thousand random ones. The numbers are the same in each run. */
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { make } from './lists.mjs';

let state = 1;
const random = below => {
  state = (state * 48271) % 2147483647;
  return state % below;
};
const letters = [...'abcdefghilmnoprstuwxz019+-. éÇ’"\\\u0301😀'];
const { parts, ask } = make('en');
const known = parts.flatMap(part => part.what.split(' '));
const word = () => random(3) ? known[random(known.length)] : Array.from({ length: random(9) }, () => letters[random(letters.length)]).join('');
const questions = Array.from({ length: 1000 }, () => Array.from({ length: random(4) }, word).join(' '));

test('a further word never adds an answer', () => questions.forEach(question => {
  const before = new Set(ask(question).map(([at]) => at));
  assert.ok(ask(`${question} ${word()}`).every(([at]) => before.has(at)), question);
}));

test('the best answer comes first and none comes twice', () => questions.forEach(question => {
  const answers = ask(question);
  assert.equal(new Set(answers.map(([at]) => at)).size, answers.length, question);
  answers.slice(1).forEach(([at, score], before) => {
    const [other, more] = answers[before];
    assert.ok(more > score || (more === score && other < at), question);
  });
}));

test('a question without words finds every part in its order', () => ['', ' ', '’ - …'].forEach(question =>
  assert.deepEqual(ask(question).map(([at]) => at), parts.map((_, at) => at))));

test('only Wi-Fi itself becomes one word', () => {
  const none = { kind: '', words: '', what: '', licence: '', language: '', maker: '', source: '', author: '', why: '', needed_by: [], inside: [] };
  const search = globalThis.beonuxSearch([{ ...none, name: 'kiwi fish' }, { ...none, name: 'wi-fi' }], {}, (_, value) => value);
  assert.deepEqual(['fish', 'kiwi', 'wifi', 'wi fi'].map(question => search(question).map(([at]) => at)), [[0], [0], [1], [1]]);
});

test('every part is found by its own name', () => parts.forEach((part, at) =>
  assert.ok(ask(part.name).some(([place]) => place === at), part.name)));
