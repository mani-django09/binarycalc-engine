//! Whole-number parsing and conversion with no size limit other than MAX_DIGITS.

use crate::json::Json;

/// Largest value accepted, so a huge paste cannot freeze the page. The limit is in
/// bits rather than digits, so any result can be pasted back in another base.
pub const MAX_BITS: usize = 16384;

/// Largest value that gets step-by-step working, so the output stays readable.
const MAX_STEP_BITS: usize = 32;

const WIDTHS: [u32; 4] = [8, 16, 32, 64];

/// An unsigned integer as little-endian 32-bit limbs, with no trailing zero limb.
#[derive(Clone, Debug, PartialEq)]
pub struct Magnitude(Vec<u32>);

impl Magnitude {
    fn from_digits(digits: &[u32], base: u32) -> Self {
        let mut limbs: Vec<u32> = Vec::with_capacity(digits.len() / 8 + 1);
        for &digit in digits {
            let mut carry = digit as u64;
            for limb in limbs.iter_mut() {
                let next = *limb as u64 * base as u64 + carry;
                *limb = next as u32;
                carry = next >> 32;
            }
            if carry > 0 {
                limbs.push(carry as u32);
            }
        }
        Magnitude(limbs)
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn bit_len(&self) -> usize {
        match self.0.last() {
            Some(top) => (self.0.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
            None => 0,
        }
    }

    pub fn one() -> Self {
        Magnitude(vec![1])
    }

    pub fn multiply_by(&mut self, factor: u64) {
        let mut carry = 0u128;
        for limb in self.0.iter_mut() {
            let next = *limb as u128 * factor as u128 + carry;
            *limb = next as u32;
            carry = next >> 32;
        }
        while carry > 0 {
            self.0.push(carry as u32);
            carry >>= 32;
        }
    }

    /// The value as a u64 when it fits.
    pub fn to_u64(&self) -> Option<u64> {
        match self.0.as_slice() {
            [] => Some(0),
            [low] => Some(*low as u64),
            [low, high] => Some(*low as u64 | (*high as u64) << 32),
            _ => None,
        }
    }

    pub fn to_radix(&self, base: u32) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let mut limbs = self.0.clone();
        let mut digits: Vec<u8> = Vec::new();
        while !limbs.is_empty() {
            let mut remainder = 0u64;
            for limb in limbs.iter_mut().rev() {
                let current = remainder << 32 | *limb as u64;
                *limb = (current / base as u64) as u32;
                remainder = current % base as u64;
            }
            digits.push(char::from_digit(remainder as u32, base).unwrap().to_ascii_uppercase() as u8);
            while limbs.last() == Some(&0) {
                limbs.pop();
            }
        }
        digits.reverse();
        String::from_utf8(digits).unwrap()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub negative: bool,
    pub magnitude: Magnitude,
}

fn base_name(base: u32) -> (&'static str, &'static str, &'static str) {
    match base {
        2 => ("binary", "Binary uses only 0 and 1.", "0b"),
        8 => ("octal", "Octal uses only the digits 0 to 7.", "0o"),
        16 => ("hexadecimal", "Hexadecimal uses 0 to 9 and A to F.", "0x"),
        _ => ("decimal", "Decimal uses only the digits 0 to 9.", ""),
    }
}

/// Parses a whole number, allowing a sign, a base prefix and spaces, commas or underscores between digits.
pub fn parse(raw: &str, base: u32) -> Result<Number, String> {
    let (name, hint, prefix) = base_name(base);
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != ',')
        .collect();
    if cleaned.is_empty() {
        return Err("Enter a number.".to_string());
    }

    let mut rest = cleaned.as_str();
    let mut negative = false;
    // U+2212 is the minus sign that word processors and web pages often paste.
    for sign in ['-', '+', '\u{2212}'] {
        if let Some(stripped) = rest.strip_prefix(sign) {
            negative = sign != '+';
            rest = stripped;
            break;
        }
    }
    if !prefix.is_empty() && rest.len() >= 2 && rest.is_char_boundary(2) && rest[..2].eq_ignore_ascii_case(prefix) {
        rest = &rest[2..];
    }
    if rest.is_empty() {
        return Err("Enter at least one digit.".to_string());
    }
    let too_long = || format!("That number is too long. The limit is 16,384 bits, about 4,900 decimal digits.");
    if rest.chars().count() > MAX_BITS {
        return Err(too_long());
    }

    let mut digits = Vec::with_capacity(rest.len());
    for c in rest.chars() {
        if c == '.' {
            return Err("Only whole numbers are supported, so remove the point.".to_string());
        }
        match c.to_digit(base) {
            Some(digit) => digits.push(digit),
            None => return Err(format!("\"{c}\" is not a valid {name} digit. {hint}")),
        }
    }

    let magnitude = Magnitude::from_digits(&digits, base);
    if magnitude.bit_len() > MAX_BITS {
        return Err(too_long());
    }
    Ok(Number { negative: negative && !magnitude.is_zero(), magnitude })
}

impl Number {
    pub fn to_radix(&self, base: u32) -> String {
        let digits = self.magnitude.to_radix(base);
        if self.negative { format!("-{digits}") } else { digits }
    }

    /// The two's complement bits, or None when the value does not fit in the width.
    pub fn twos_complement(&self, width: u32) -> Option<String> {
        let magnitude = self.magnitude.to_u64()? as i128;
        let value = if self.negative { -magnitude } else { magnitude };
        let limit = 1i128 << (width - 1);
        if value < -limit || value >= limit {
            return None;
        }
        let mask = (1u128 << width) - 1;
        Some(format!("{:0width$b}", value as u128 & mask, width = width as usize))
    }
}

/// Converts and returns everything the page shows, as JSON.
pub fn convert_json(raw: &str, base: u32) -> String {
    let number = match parse(raw, base) {
        Ok(number) => number,
        Err(error) => return Json::object().bool("ok", false).str("error", &error).finish(),
    };

    let bits = number.magnitude.bit_len();
    let mut values = Json::object();
    for base in [2, 8, 10, 16] {
        values = values.str(&base.to_string(), &number.to_radix(base));
    }

    let mut twos = Json::object();
    for width in WIDTHS {
        let limit = 1i128 << (width - 1);
        let mut entry = Json::object()
            .str("min", &(-limit).to_string())
            .str("max", &(limit - 1).to_string());
        if let Some(pattern) = number.twos_complement(width) {
            entry = entry.str("bits", &pattern);
        }
        twos = twos.raw(&width.to_string(), &entry.finish());
    }

    let mut result = Json::object()
        .bool("ok", true)
        .bool("negative", number.negative)
        .num("bits", bits as u64)
        .raw("values", &values.finish())
        .raw("twos", &twos.finish());

    if bits <= MAX_STEP_BITS {
        let value = number.magnitude.to_u64().unwrap_or(0);
        result = result
            .raw("place", &place_steps(value, bits.max(1) as u32))
            .raw("division", &division_steps(value));
    }
    result.finish()
}

/// One entry per bit, most significant first.
fn place_steps(value: u64, bits: u32) -> String {
    let items: Vec<String> = (0..bits)
        .rev()
        .map(|power| {
            let place = 1u64 << power;
            let bit = (value >> power) & 1;
            Json::object()
                .num("bit", bit)
                .num("power", power as u64)
                .num("place", place)
                .num("adds", if bit == 1 { place } else { 0 })
                .finish()
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// Repeated division by 2, in the order it is worked by hand.
fn division_steps(value: u64) -> String {
    let mut items = Vec::new();
    let mut dividend = value;
    loop {
        items.push(
            Json::object()
                .num("dividend", dividend)
                .num("quotient", dividend / 2)
                .num("remainder", dividend % 2)
                .finish(),
        );
        dividend /= 2;
        if dividend == 0 {
            break;
        }
    }
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn radix(raw: &str, from: u32, to: u32) -> String {
        parse(raw, from).unwrap().to_radix(to)
    }

    fn error(raw: &str, base: u32) -> String {
        parse(raw, base).unwrap_err()
    }

    #[test]
    fn converts_between_every_base() {
        assert_eq!(radix("101010", 2, 10), "42");
        assert_eq!(radix("52", 8, 10), "42");
        assert_eq!(radix("2a", 16, 10), "42");
        assert_eq!(radix("42", 10, 2), "101010");
        assert_eq!(radix("42", 10, 8), "52");
        assert_eq!(radix("42", 10, 16), "2A");
        assert_eq!(radix("0", 10, 2), "0");
    }

    #[test]
    fn accepts_prefixes_signs_and_separators() {
        assert_eq!(radix("0b1010", 2, 10), "10");
        assert_eq!(radix("0XFF", 16, 10), "255");
        assert_eq!(radix("0o17", 8, 10), "15");
        assert_eq!(radix("-101", 2, 10), "-5");
        assert_eq!(radix("\u{2212}5", 10, 2), "-101");
        assert_eq!(radix("+7", 10, 10), "7");
        assert_eq!(radix("1,000,000", 10, 10), "1000000");
        assert_eq!(radix(" 1010 1010 ", 2, 10), "170");
        assert_eq!(radix("-0", 10, 10), "0");
    }

    #[test]
    fn rejects_invalid_input_with_a_specific_message() {
        assert!(error("", 2).contains("Enter a number"));
        assert!(error("-", 2).contains("at least one digit"));
        assert!(error("0b", 2).contains("at least one digit"));
        assert!(error("102", 2).contains("\"2\" is not a valid binary digit"));
        assert!(error("8", 8).contains("\"8\" is not a valid octal digit"));
        assert!(error("g", 16).contains("\"g\" is not a valid hexadecimal digit"));
        assert!(error("10.1", 2).contains("whole numbers"));
        assert!(error("१२", 10).contains("not a valid decimal digit"));
        assert!(error(&"1".repeat(MAX_BITS + 1), 2).contains("too long"));
        assert!(error(&"F".repeat(MAX_BITS / 4 + 1), 16).contains("too long"));
    }

    #[test]
    fn stays_exact_beyond_64_bits() {
        assert_eq!(radix(&"1".repeat(64), 2, 10), "18446744073709551615");
        assert_eq!(radix("FFFFFFFFFFFFFFFFFF", 16, 10), "4722366482869645213695");
        let big = "123456789012345678901234567890123456789012345678901234567890";
        assert_eq!(radix(&radix(big, 10, 2), 2, 10), big);
        assert_eq!(radix(&radix(big, 10, 16), 16, 10), big);
    }

    #[test]
    fn handles_the_longest_allowed_input() {
        let longest = "F".repeat(MAX_BITS / 4);
        assert_eq!(radix(&radix(&longest, 16, 10), 10, 16), longest);
        assert_eq!(radix(&radix(&longest, 16, 2), 2, 16), longest);
        assert_eq!(radix(&radix(&longest, 16, 8), 8, 16), longest);
    }

    #[test]
    fn twos_complement_encodes_and_enforces_the_range() {
        let twos = |raw: &str, width| parse(raw, 10).unwrap().twos_complement(width);
        assert_eq!(twos("5", 8).unwrap(), "00000101");
        assert_eq!(twos("-1", 8).unwrap(), "11111111");
        assert_eq!(twos("-5", 8).unwrap(), "11111011");
        assert_eq!(twos("127", 8).unwrap(), "01111111");
        assert_eq!(twos("-128", 8).unwrap(), "10000000");
        assert_eq!(twos("128", 8), None);
        assert_eq!(twos("-129", 8), None);
        assert_eq!(twos("-1", 64).unwrap(), "1".repeat(64));
        assert_eq!(twos("9223372036854775807", 64).unwrap(), format!("0{}", "1".repeat(63)));
        assert_eq!(twos("9223372036854775808", 64), None);
        assert_eq!(twos("18446744073709551616", 64), None);
    }

    #[test]
    fn json_has_steps_only_up_to_32_bits() {
        let small = convert_json("13", 10);
        assert!(small.starts_with("{\"ok\":true"));
        assert!(small.contains("\"division\":[{\"dividend\":13,\"quotient\":6,\"remainder\":1}"));
        assert!(small.contains("\"place\":[{\"bit\":1,\"power\":3,\"place\":8,\"adds\":8}"));
        assert!(convert_json("4294967295", 10).contains("\"place\""));
        assert!(!convert_json("4294967296", 10).contains("\"place\""));
    }

    #[test]
    fn json_reports_errors() {
        assert_eq!(
            convert_json("2", 2),
            "{\"ok\":false,\"error\":\"\\\"2\\\" is not a valid binary digit. Binary uses only 0 and 1.\"}"
        );
    }
}
