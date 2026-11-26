// Runs the README examples and stops with an error if any answer differs.
// Build first: cargo build --release --target wasm32-unknown-unknown
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createEngine } from '../js/engine.ts';

const wasm = await readFile(new URL('../target/wasm32-unknown-unknown/release/binarycalc_engine.wasm', import.meta.url));
const engine = await createEngine(wasm);

function show(label, actual, expected) {
  assert.deepEqual(actual, expected, label);
  console.log(`${label}: ${JSON.stringify(actual)}`);
}

show('1011010111 in hex', engine.convert('1011010111', 2).values[16], '2D7');
show('Hi in binary', engine.encodeText('Hi', 'space').binary, '01001000 01101001');
show('Binary to text', engine.decodeBinary('01001111 01001011', 'space').text, 'OK');
show('SOS in Morse', engine.encodeMorse('SOS').morse, '... --- ...');
show('LCM of 12 and 18', engine.lcm('12, 18').lcm, '36');
show('GCF of 48 and 180', engine.gcf('48, 180').gcf, 12);
show('Factors of 12', engine.factors('12').factors, [1, 2, 3, 4, 6, 12]);
