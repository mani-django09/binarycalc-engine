//! The conversion engine, exported to JavaScript as WebAssembly.
//!
//! Strings cross the boundary as UTF-8 in linear memory: JavaScript calls
//! `alloc`, writes its input, and calls an export, which frees the input.
//! The answer stays in `OUTPUT` until the next call, and JavaScript reads it
//! using `output_ptr` and `output_len`. The module is single-threaded.

pub mod factors;
pub mod gcf;
pub mod json;
pub mod lcm;
pub mod morse;
pub mod number;
pub mod text;

use std::cell::RefCell;

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn store(value: String) {
    OUTPUT.with(|output| *output.borrow_mut() = value);
}

/// Takes ownership of memory filled by JavaScript.
///
/// # Safety
/// `ptr` and `len` must come from `alloc`, and the bytes must be valid UTF-8,
/// which `TextEncoder` guarantees.
unsafe fn take(ptr: *mut u8, len: usize) -> String {
    String::from_utf8_unchecked(Vec::from_raw_parts(ptr, len, len))
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buffer = std::mem::ManuallyDrop::new(Vec::<u8>::with_capacity(len));
    buffer.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|output| output.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn output_len() -> usize {
    OUTPUT.with(|output| output.borrow().len())
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn convert(ptr: *mut u8, len: usize, base: u32) {
    let input = take(ptr, len);
    store(number::convert_json(&input, base));
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn encode_morse(ptr: *mut u8, len: usize) {
    let input = take(ptr, len);
    store(morse::encode_json(&input));
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn decode_morse(ptr: *mut u8, len: usize) {
    let input = take(ptr, len);
    store(morse::decode_json(&input));
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn lcm(ptr: *mut u8, len: usize) {
    let input = take(ptr, len);
    store(lcm::lcm_json(&input));
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn factors(ptr: *mut u8, len: usize) {
    let input = take(ptr, len);
    store(factors::factors_json(&input));
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn gcf(ptr: *mut u8, len: usize) {
    let input = take(ptr, len);
    store(gcf::gcf_json(&input));
}

/// 0 is no separator, 1 is a space and 2 is a new line.
fn separator(code: u32) -> &'static str {
    match code {
        1 => " ",
        2 => "\n",
        _ => "",
    }
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn encode_text(ptr: *mut u8, len: usize, separator_code: u32) {
    let input = take(ptr, len);
    store(text::describe_text(&input, separator(separator_code)));
}

/// # Safety
/// See [`take`].
#[no_mangle]
pub unsafe extern "C" fn decode_binary(ptr: *mut u8, len: usize, separator_code: u32) {
    let input = take(ptr, len);
    store(text::decode_json(&input, separator(separator_code)));
}
