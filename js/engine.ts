// JavaScript interface to the Rust engine in ../src.

export type Base = 2 | 8 | 10 | 16;
export type Width = 8 | 16 | 32 | 64;

export interface PlaceStep { bit: number; power: number; place: number; adds: number }
export interface DivisionStep { dividend: number; quotient: number; remainder: number }

export type Conversion =
  | { ok: false; error: string }
  | {
      ok: true;
      negative: boolean;
      bits: number;
      values: Record<Base, string>;
      twos: Record<Width, { min: string; max: string; bits?: string }>;
      place?: PlaceStep[];
      division?: DivisionStep[];
    };

export interface CharacterRow { character: string; codePoint: string; bytes: string[] }

export type Translation =
  | { ok: false; error: string }
  | { ok: true; text: string; binary: string; characters: number; bytes: number; rows: CharacterRow[] };

interface Exports {
  memory: WebAssembly.Memory;
  alloc(length: number): number;
  output_ptr(): number;
  output_len(): number;
  convert(pointer: number, length: number, base: number): void;
  encode_text(pointer: number, length: number, separator: number): void;
  decode_binary(pointer: number, length: number, separator: number): void;
  encode_morse(pointer: number, length: number): void;
  decode_morse(pointer: number, length: number): void;
  lcm(pointer: number, length: number): void;
  factors(pointer: number, length: number): void;
  gcf(pointer: number, length: number): void;
}

export type GcfResult =
  | { ok: false; waiting: boolean; error: string }
  | {
      ok: true;
      numbers: number[];
      gcf: number;
      lcm: string;
      common: number[];
      factors: { number: number; factors: PrimePower[] }[];
      shared: PrimePower[];
      euclid: {
        first: number;
        second: number;
        result: number;
        rows: { a: number; b: number; quotient: number; remainder: number }[];
      }[];
      lists?: { number: number; factors: number[] }[];
      fraction?: [number, number];
    };

export type FactorResult =
  | { ok: false; waiting: boolean; error: string }
  | {
      ok: true;
      multi: false;
      number: number;
      factors: number[];
      sum: number;
      properSum: number;
      kind: 'perfect' | 'abundant' | 'deficient';
      prime: boolean;
      square: boolean;
      primes: PrimePower[];
      pairs: [number, number][];
      tree: { value: number; prime: number; quotient: number }[];
    }
  | {
      ok: true;
      multi: true;
      numbers: number[];
      common: number[];
      gcf: number;
      lists: { number: number; factors: number[] }[];
    };

export interface PrimePower { prime: number; power: number }

export type LcmResult =
  | { ok: false; waiting: boolean; error: string }
  | {
      ok: true;
      numbers: number[];
      lcm: string;
      gcf: string;
      factors: { number: number; factors: PrimePower[] }[];
      highest: (PrimePower & { from: number })[];
      ladder: { prime: number; values: number[] }[];
      running: { number: number; result: string }[];
      multiples?: { number: number; multiples: number[] }[];
      euclid?: { a: number; b: number; quotient: number; remainder: number }[];
    };

export interface MorseRow { character: string; code: string }

export type MorseResult =
  | { ok: false; error: string }
  | { ok: true; text: string; morse: string; characters: number; rows: MorseRow[]; skipped: string[]; unknown: string[] };

export type Separator = 'none' | 'space' | 'newline';

const SEPARATOR_CODES: Record<Separator, number> = { none: 0, space: 1, newline: 2 };

export interface Engine {
  convert(input: string, base: Base): Conversion;
  encodeText(text: string, separator: Separator): Translation;
  decodeBinary(binary: string, separator: Separator): Translation;
  encodeMorse(text: string): MorseResult;
  decodeMorse(morse: string): MorseResult;
  lcm(numbers: string): LcmResult;
  factors(numbers: string): FactorResult;
  gcf(numbers: string): GcfResult;
}

export async function createEngine(wasm: BufferSource): Promise<Engine> {
  const { instance } = await WebAssembly.instantiate(wasm);
  const exports = instance.exports as unknown as Exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  function call<T>(run: (pointer: number, length: number) => void, input: string): T {
    const bytes = encoder.encode(input);
    const pointer = exports.alloc(bytes.length);
    new Uint8Array(exports.memory.buffer, pointer, bytes.length).set(bytes);
    run(pointer, bytes.length);
    // Read the memory only now, because the call may have grown it.
    const output = new Uint8Array(exports.memory.buffer, exports.output_ptr(), exports.output_len());
    return JSON.parse(decoder.decode(output)) as T;
  }

  return {
    convert: (input, base) => call((p, l) => exports.convert(p, l, base), input),
    encodeText: (text, separator) => call((p, l) => exports.encode_text(p, l, SEPARATOR_CODES[separator]), text),
    decodeBinary: (binary, separator) => call((p, l) => exports.decode_binary(p, l, SEPARATOR_CODES[separator]), binary),
    encodeMorse: (text) => call((p, l) => exports.encode_morse(p, l), text),
    decodeMorse: (morse) => call((p, l) => exports.decode_morse(p, l), morse),
    lcm: (numbers) => call((p, l) => exports.lcm(p, l), numbers),
    factors: (numbers) => call((p, l) => exports.factors(p, l), numbers),
    gcf: (numbers) => call((p, l) => exports.gcf(p, l), numbers),
  };
}

/** Splits digits into groups counted from the right, for example 101010 becomes 10 1010. */
export function groupDigits(text: string, size: number): string {
  const negative = text.startsWith('-');
  const digits = negative ? text.slice(1) : text;
  const groups: string[] = [];
  for (let end = digits.length; end > 0; end -= size) {
    groups.unshift(digits.slice(Math.max(0, end - size), end));
  }
  return (negative ? '-' : '') + groups.join(' ');
}
