//! Least common multiple and greatest common factor, with the working for each method.
//! Results are built from prime factors, so they stay exact however large they get.

use std::collections::BTreeMap;

use crate::json::Json;
use crate::number::Magnitude;

/// Keeps factoring fast enough to run on every key press.
pub const MAX_VALUE: u64 = 1_000_000_000_000;
pub const MAX_NUMBERS: usize = 20;

/// Multiples are only listed when the lists stay short enough to read.
const MAX_MULTIPLES: u64 = 30;
const MAX_LISTED_NUMBERS: usize = 4;

pub enum ParseError {
    /// The person is probably still typing, so this isn't shown as a mistake.
    Waiting(String),
    Invalid(String),
}

pub fn parse(input: &str, zero_message: &str) -> Result<Vec<u64>, ParseError> {
    let mut numbers = Vec::new();
    let mut digits = String::new();

    let finish = |digits: &mut String, numbers: &mut Vec<u64>| -> Result<(), ParseError> {
        if digits.is_empty() {
            return Ok(());
        }
        let too_big = || ParseError::Invalid("Numbers can be up to 1,000,000,000,000.".to_string());
        let value: u64 = digits.parse().map_err(|_| too_big())?;
        if value > MAX_VALUE {
            return Err(too_big());
        }
        if value == 0 {
            return Err(ParseError::Invalid(zero_message.to_string()));
        }
        numbers.push(value);
        digits.clear();
        Ok(())
    };

    for character in input.chars() {
        if character.is_ascii_digit() {
            digits.push(character);
        } else if character.is_whitespace() || matches!(character, ',' | ';' | '|' | '/' | '+' | '&') {
            finish(&mut digits, &mut numbers)?;
        } else if matches!(character, '-' | '\u{2212}') {
            return Err(ParseError::Invalid("Use positive whole numbers only.".to_string()));
        } else if character == '.' {
            return Err(ParseError::Invalid("Use whole numbers only, so remove the point.".to_string()));
        } else {
            return Err(ParseError::Invalid(format!(
                "\"{character}\" isn't a number. Separate your numbers with spaces or commas."
            )));
        }
    }
    finish(&mut digits, &mut numbers)?;

    if numbers.len() > MAX_NUMBERS {
        return Err(ParseError::Invalid(format!("You can enter up to {MAX_NUMBERS} numbers at a time.")));
    }
    if numbers.len() < 2 {
        return Err(ParseError::Waiting("Enter at least two numbers.".to_string()));
    }
    Ok(numbers)
}

pub fn factorize(mut value: u64) -> Vec<(u64, u32)> {
    let mut factors = Vec::new();
    let mut take = |value: &mut u64, prime: u64| {
        let mut power = 0;
        while *value % prime == 0 {
            *value /= prime;
            power += 1;
        }
        if power > 0 {
            factors.push((prime, power));
        }
    };

    take(&mut value, 2);
    take(&mut value, 3);
    let mut candidate = 5;
    while candidate * candidate <= value {
        take(&mut value, candidate);
        take(&mut value, candidate + 2);
        candidate += 6;
    }
    if value > 1 {
        let remaining = value;
        take(&mut value, remaining);
    }
    factors
}

fn product(primes: &BTreeMap<u64, u32>) -> Magnitude {
    let mut result = Magnitude::one();
    for (&prime, &power) in primes {
        for _ in 0..power {
            result.multiply_by(prime);
        }
    }
    result
}

fn array(items: Vec<String>) -> String {
    format!("[{}]", items.join(","))
}

fn numbers_array(values: &[u64]) -> String {
    array(values.iter().map(u64::to_string).collect())
}

fn factors_json(factors: &[(u64, u32)]) -> String {
    array(
        factors
            .iter()
            .map(|(prime, power)| Json::object().num("prime", *prime).num("power", *power as u64).finish())
            .collect(),
    )
}

/// Divides by each prime in turn until only 1s remain.
fn ladder(numbers: &[u64], primes: &BTreeMap<u64, u32>) -> String {
    let mut current = numbers.to_vec();
    let mut rows = Vec::new();
    for &prime in primes.keys() {
        while current.iter().any(|value| value % prime == 0) {
            rows.push(Json::object().num("prime", prime).raw("values", &numbers_array(&current)).finish());
            for value in current.iter_mut() {
                if *value % prime == 0 {
                    *value /= prime;
                }
            }
        }
    }
    rows.push(Json::object().num("prime", 0).raw("values", &numbers_array(&current)).finish());
    array(rows)
}

fn multiples(numbers: &[u64], lcm: &Magnitude) -> Option<String> {
    if numbers.len() > MAX_LISTED_NUMBERS {
        return None;
    }
    let lcm = lcm.to_u64()?;
    if numbers.iter().any(|number| lcm / number > MAX_MULTIPLES) {
        return None;
    }
    Some(array(
        numbers
            .iter()
            .map(|number| {
                let list: Vec<u64> = (1..=lcm / number).map(|step| step * number).collect();
                Json::object().num("number", *number).raw("multiples", &numbers_array(&list)).finish()
            })
            .collect(),
    ))
}

/// Euclid's method on two numbers, one line per division.
pub fn euclid(first: u64, second: u64) -> String {
    let (mut a, mut b) = (first.max(second), first.min(second));
    let mut rows = Vec::new();
    while b != 0 {
        let remainder = a % b;
        rows.push(
            Json::object().num("a", a).num("b", b).num("quotient", a / b).num("remainder", remainder).finish(),
        );
        a = b;
        b = remainder;
    }
    array(rows)
}

/// The answer after adding each number in turn.
fn running(numbers: &[u64], factored: &[Vec<(u64, u32)>]) -> String {
    let mut highest: BTreeMap<u64, u32> = BTreeMap::new();
    let mut rows = Vec::new();
    for (index, factors) in factored.iter().enumerate() {
        for &(prime, power) in factors {
            let entry = highest.entry(prime).or_insert(0);
            *entry = (*entry).max(power);
        }
        if index > 0 {
            rows.push(
                Json::object()
                    .num("number", numbers[index])
                    .str("result", &product(&highest).to_radix(10))
                    .finish(),
            );
        }
    }
    array(rows)
}

pub fn lcm_json(input: &str) -> String {
    let numbers = match parse(input, "Zero has no least common multiple, so use numbers from 1 upwards.") {
        Ok(numbers) => numbers,
        Err(ParseError::Waiting(message)) => {
            return Json::object().bool("ok", false).bool("waiting", true).str("error", &message).finish();
        }
        Err(ParseError::Invalid(message)) => {
            return Json::object().bool("ok", false).bool("waiting", false).str("error", &message).finish();
        }
    };

    let factored: Vec<Vec<(u64, u32)>> = numbers.iter().map(|number| factorize(*number)).collect();

    let mut highest: BTreeMap<u64, u32> = BTreeMap::new();
    let mut source: BTreeMap<u64, u64> = BTreeMap::new();
    for (number, factors) in numbers.iter().zip(&factored) {
        for &(prime, power) in factors {
            if power > highest.get(&prime).copied().unwrap_or(0) {
                highest.insert(prime, power);
                source.insert(prime, *number);
            }
        }
    }

    // A prime only counts towards the GCF if every number has it.
    let mut lowest: BTreeMap<u64, u32> = BTreeMap::new();
    for &prime in highest.keys() {
        let power = factored
            .iter()
            .map(|factors| factors.iter().find(|(p, _)| *p == prime).map_or(0, |(_, power)| *power))
            .min()
            .unwrap_or(0);
        if power > 0 {
            lowest.insert(prime, power);
        }
    }

    let lcm = product(&highest);
    let gcf = product(&lowest);

    let factor_rows = numbers
        .iter()
        .zip(&factored)
        .map(|(number, factors)| Json::object().num("number", *number).raw("factors", &factors_json(factors)).finish())
        .collect();
    let highest_rows = highest
        .iter()
        .map(|(prime, power)| {
            Json::object().num("prime", *prime).num("power", *power as u64).num("from", source[prime]).finish()
        })
        .collect();

    let mut result = Json::object()
        .bool("ok", true)
        .raw("numbers", &numbers_array(&numbers))
        .str("lcm", &lcm.to_radix(10))
        .str("gcf", &gcf.to_radix(10))
        .raw("factors", &array(factor_rows))
        .raw("highest", &array(highest_rows))
        .raw("ladder", &ladder(&numbers, &highest))
        .raw("running", &running(&numbers, &factored));

    if let Some(list) = multiples(&numbers, &lcm) {
        result = result.raw("multiples", &list);
    }
    if let [first, second] = numbers[..] {
        result = result.raw("euclid", &euclid(first, second));
    }
    result.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gcd(a: u64, b: u64) -> u64 {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    fn answer(input: &str) -> String {
        lcm_json(input)
    }

    #[test]
    fn finds_lcm_and_gcf() {
        let json = answer("12, 18");
        assert!(json.contains("\"lcm\":\"36\""));
        assert!(json.contains("\"gcf\":\"6\""));
        assert!(answer("4 6 10").contains("\"lcm\":\"60\""));
        assert!(answer("7, 13").contains("\"gcf\":\"1\""));
        assert!(answer("5, 5").contains("\"lcm\":\"5\""));
        assert!(answer("1, 1").contains("\"lcm\":\"1\""));
    }

    #[test]
    fn matches_the_formula_for_every_small_pair() {
        for a in 1..=150u64 {
            for b in 1..=150u64 {
                let json = answer(&format!("{a} {b}"));
                assert!(json.contains(&format!("\"lcm\":\"{}\"", a * b / gcd(a, b))), "{a} {b}");
                assert!(json.contains(&format!("\"gcf\":\"{}\"", gcd(a, b))), "{a} {b}");
            }
        }
    }

    #[test]
    fn stays_exact_beyond_64_bits() {
        // Two large primes share nothing, so the LCM is their product.
        let json = answer("999999999989, 999999999961");
        assert!(json.contains("\"lcm\":\"999999999950000000000429\""), "{json}");
        let range: Vec<String> = (1..=20).map(|n| n.to_string()).collect();
        assert!(answer(&range.join(" ")).contains("\"lcm\":\"232792560\""));
    }

    #[test]
    fn factorizes() {
        assert_eq!(factorize(1), vec![]);
        assert_eq!(factorize(2), vec![(2, 1)]);
        assert_eq!(factorize(360), vec![(2, 3), (3, 2), (5, 1)]);
        assert_eq!(factorize(49), vec![(7, 2)]);
        assert_eq!(factorize(999999999989), vec![(999999999989, 1)]);
        assert_eq!(factorize(1_000_000_000_000), vec![(2, 12), (5, 12)]);
    }

    #[test]
    fn ladder_divides_down_to_ones() {
        let json = answer("12 18");
        assert!(json.contains(
            "\"ladder\":[{\"prime\":2,\"values\":[12,18]},{\"prime\":2,\"values\":[6,9]},{\"prime\":3,\"values\":[3,9]},{\"prime\":3,\"values\":[1,3]},{\"prime\":0,\"values\":[1,1]}]"
        ), "{json}");
    }

    #[test]
    fn highest_powers_name_their_source() {
        assert!(answer("12 18").contains(
            "\"highest\":[{\"prime\":2,\"power\":2,\"from\":12},{\"prime\":3,\"power\":2,\"from\":18}]"
        ));
    }

    #[test]
    fn lists_multiples_only_when_short() {
        assert!(answer("4 6").contains("{\"number\":4,\"multiples\":[4,8,12]}"));
        assert!(!answer("97 89").contains("\"multiples\""));
        assert!(!answer("2 2 2 2 2").contains("\"multiples\""));
    }

    #[test]
    fn shows_euclid_for_two_numbers_only() {
        assert!(answer("18 12").contains(
            "\"euclid\":[{\"a\":18,\"b\":12,\"quotient\":1,\"remainder\":6},{\"a\":12,\"b\":6,\"quotient\":2,\"remainder\":0}]"
        ));
        assert!(!answer("4 6 8").contains("\"euclid\""));
    }

    #[test]
    fn running_totals_build_up() {
        assert!(answer("4 6 10").contains(
            "\"running\":[{\"number\":6,\"result\":\"12\"},{\"number\":10,\"result\":\"60\"}]"
        ));
    }

    #[test]
    fn explains_bad_input() {
        let error = |input: &str| answer(input);
        assert!(error("").contains("\"waiting\":true"));
        assert!(error("12").contains("\"waiting\":true"));
        assert!(error("12, ").contains("\"waiting\":true"));
        assert!(error("0 5").contains("Zero has no"));
        assert!(error("-4 6").contains("positive whole numbers"));
        assert!(error("1.5 2").contains("whole numbers only"));
        assert!(error("abc").contains("isn't a number"));
        assert!(error("1000000000001 2").contains("up to 1,000,000,000,000"));
        assert!(error("99999999999999999999999 2").contains("up to 1,000,000,000,000"));
        let many: Vec<String> = (1..=21).map(|n| n.to_string()).collect();
        assert!(error(&many.join(" ")).contains("up to 20 numbers"));
    }
}
