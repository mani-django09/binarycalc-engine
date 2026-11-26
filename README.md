# binarycalc-engine

Small Rust functions for number bases, binary text, Morse code, LCM, GCF and factors. They return the working as well as the answer, so you can show someone how a result was reached.

This is the engine behind [BinaryCalc](https://www.binarycalc.com/), where you can try it in the browser.

- No dependencies, including no `wasm-bindgen`
- Works as a Rust library, or as WebAssembly with a short TypeScript wrapper
- Every export returns JSON, with a readable error message when the input is wrong

## What it does

| Function | What you get back | Try it |
|---|---|---|
| `convert` | A whole number in bases 2, 8, 10 and 16, up to 16,384 bits, with two's complement | [Binary converter](https://www.binarycalc.com/binary-converter/) |
| `encodeText`, `decodeBinary` | UTF-8 text to binary and back, with the bytes of each character | [Binary translator](https://www.binarycalc.com/binary-translator/) |
| `encodeMorse`, `decodeMorse` | Text to Morse code and back | [Morse code translator](https://www.binarycalc.com/morse-code-translator/) |
| `lcm` | Least common multiple, with the working | [LCM calculator](https://www.binarycalc.com/lcm-calculator/) |
| `gcf` | Greatest common factor, with prime factors and Euclid's method | [GCF calculator](https://www.binarycalc.com/gcf-calculator/) |
| `factors` | Factors, factor pairs and prime factors | [Factor calculator](https://www.binarycalc.com/factor-calculator/) |

## Use it from JavaScript

You need Rust and the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

Then run the example. It needs Node.js 22.18 or newer, which can import the TypeScript wrapper directly.

```sh
node examples/demo.mjs
```

The core of it:

```js
import { readFile } from 'node:fs/promises';
import { createEngine } from './js/engine.ts';

const wasm = await readFile('target/wasm32-unknown-unknown/release/binarycalc_engine.wasm');
const engine = await createEngine(wasm);

engine.convert('1011010111', 2).values[16];    // "2D7"
engine.encodeText('Hi', 'space').binary;       // "01001000 01101001"
engine.decodeBinary('01001111 01001011', 'space').text; // "OK"
engine.encodeMorse('SOS').morse;               // "... --- ..."
engine.lcm('12, 18').lcm;                      // "36"
engine.gcf('48, 180').gcf;                     // 12
engine.factors('12').factors;                  // [1, 2, 3, 4, 6, 12]
```

In TypeScript, check `result.ok` before reading the other fields. When it is `false`, `result.error` says what was wrong with the input.

In a browser, load the `.wasm` file with `fetch` and pass its `arrayBuffer()` to `createEngine`.

## Use it from Rust

```rust
use binarycalc_engine::text::{binary_to_text, text_to_binary};

assert_eq!(text_to_binary("Hi", " "), "01001000 01101001");
assert_eq!(binary_to_text("01001111 01001011"), Ok("OK".to_string()));
```

## Tests

```sh
cargo test
```

## Limits

- Whole numbers only in `convert`.
- `lcm` accepts up to 20 numbers and `factors` up to 5. In both, each number can be up to 1,000,000,000,000.
- The WebAssembly module keeps one output buffer and is meant to be used from a single thread. The wrapper copies each answer out before returning it.

## License

MIT. See [LICENSE](LICENSE).
