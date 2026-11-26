//! Greatest common factor, with the working for each method.

use std::collections::BTreeMap;

use crate::factors::divisors;
use crate::json::Json;
use crate::lcm::{euclid, factorize, parse, ParseError};
use crate::number::Magnitude;

/// Factor lists are only shown when they stay short enough to compare by eye.
const MAX_LISTED_NUMBERS: usize = 4;
const MAX_LISTED_FACTORS: usize = 60;

const ZERO_MESSAGE: &str =
    "The GCF of 0 and any number is that number, so use numbers from 1 upwards. Write large numbers without commas.";

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn array(items: Vec<String>) -> String {
    format!("[{}]", items.join(","))
}

fn numbers_array(values: &[u64]) -> String {
    array(values.iter().map(u64::to_string).collect())
}

fn powers_json(factors: &[(u64, u32)]) -> String {
    array(
        factors
            .iter()
            .map(|(prime, power)| Json::object().num("prime", *prime).num("power", *power as u64).finish())
            .collect(),
    )
}

fn lcm_of(factored: &[Vec<(u64, u32)>]) -> String {
    let mut highest: BTreeMap<u64, u32> = BTreeMap::new();
    for &(prime, power) in factored.iter().flatten() {
        let entry = highest.entry(prime).or_insert(0);
        *entry = (*entry).max(power);
    }
    let mut result = Magnitude::one();
    for (prime, power) in highest {
        for _ in 0..power {
            result.multiply_by(prime);
        }
    }
    result.to_radix(10)
}

/// Euclid's method, one run for each pair worked through.
fn euclid_runs(numbers: &[u64]) -> String {
    let mut current = numbers[0];
    let mut runs = Vec::new();
    for &next in &numbers[1..] {
        let result = gcd(current, next);
        runs.push(
            Json::object()
                .num("first", current)
                .num("second", next)
                .num("result", result)
                .raw("rows", &euclid(current, next))
                .finish(),
        );
        current = result;
    }
    array(runs)
}

fn factor_lists(numbers: &[u64]) -> Option<String> {
    if numbers.len() > MAX_LISTED_NUMBERS {
        return None;
    }
    let lists: Vec<Vec<u64>> = numbers.iter().map(|number| divisors(*number)).collect();
    if lists.iter().any(|list| list.len() > MAX_LISTED_FACTORS) {
        return None;
    }
    Some(array(
        numbers
            .iter()
            .zip(&lists)
            .map(|(number, list)| Json::object().num("number", *number).raw("factors", &numbers_array(list)).finish())
            .collect(),
    ))
}

pub fn gcf_json(input: &str) -> String {
    let numbers = match parse(input, ZERO_MESSAGE) {
        Ok(numbers) => numbers,
        Err(ParseError::Waiting(message)) => {
            return Json::object().bool("ok", false).bool("waiting", true).str("error", &message).finish();
        }
        Err(ParseError::Invalid(message)) => {
            return Json::object().bool("ok", false).bool("waiting", false).str("error", &message).finish();
        }
    };

    let factored: Vec<Vec<(u64, u32)>> = numbers.iter().map(|number| factorize(*number)).collect();
    let gcf = numbers.iter().fold(0, |current, number| gcd(current, *number));

    let factor_rows = numbers
        .iter()
        .zip(&factored)
        .map(|(number, factors)| Json::object().num("number", *number).raw("factors", &powers_json(factors)).finish())
        .collect();

    let mut result = Json::object()
        .bool("ok", true)
        .raw("numbers", &numbers_array(&numbers))
        .num("gcf", gcf)
        .str("lcm", &lcm_of(&factored))
        .raw("common", &numbers_array(&divisors(gcf)))
        .raw("factors", &array(factor_rows))
        .raw("shared", &powers_json(&factorize(gcf)))
        .raw("euclid", &euclid_runs(&numbers));

    if let Some(lists) = factor_lists(&numbers) {
        result = result.raw("lists", &lists);
    }
    if let [first, second] = numbers[..] {
        result = result
            .raw("fraction", &numbers_array(&[first / gcf, second / gcf]));
    }
    result.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_gcf_and_lcm() {
        let json = gcf_json("48, 180");
        assert!(json.contains("\"gcf\":12"));
        assert!(json.contains("\"lcm\":\"720\""));
        assert!(json.contains("\"common\":[1,2,3,4,6,12]"));
        assert!(json.contains("\"shared\":[{\"prime\":2,\"power\":2},{\"prime\":3,\"power\":1}]"));
        assert!(json.contains("\"fraction\":[4,15]"));
    }

    #[test]
    fn matches_a_brute_force_check() {
        for a in 1..=150u64 {
            for b in 1..=150u64 {
                let expected = (1..=a.min(b)).rev().find(|n| a % n == 0 && b % n == 0).unwrap();
                assert!(gcf_json(&format!("{a} {b}")).contains(&format!("\"gcf\":{expected},")), "{a} {b}");
            }
        }
    }

    #[test]
    fn shows_euclid_runs() {
        assert!(gcf_json("48 180").contains(
            "\"euclid\":[{\"first\":48,\"second\":180,\"result\":12,\"rows\":[{\"a\":180,\"b\":48,\"quotient\":3,\"remainder\":36},{\"a\":48,\"b\":36,\"quotient\":1,\"remainder\":12},{\"a\":36,\"b\":12,\"quotient\":3,\"remainder\":0}]}]"
        ));
        let three = gcf_json("18 30 42");
        assert!(three.contains("\"gcf\":6"));
        assert_eq!(three.matches("\"first\"").count(), 2);
    }

    #[test]
    fn handles_numbers_with_nothing_shared() {
        let json = gcf_json("17 40");
        assert!(json.contains("\"gcf\":1"));
        assert!(json.contains("\"shared\":[]"));
        assert!(json.contains("\"common\":[1]"));
        assert!(json.contains("\"fraction\":[17,40]"));
    }

    #[test]
    fn only_lists_short_factor_lists() {
        assert!(gcf_json("12 18").contains("\"lists\":[{\"number\":12,\"factors\":[1,2,3,4,6,12]}"));
        assert!(!gcf_json("963761198400 12").contains("\"lists\""));
        assert!(!gcf_json("2 2 2 2 2").contains("\"lists\""));
    }

    #[test]
    fn fraction_only_appears_for_two_numbers() {
        assert!(!gcf_json("4 6 8").contains("\"fraction\""));
    }

    #[test]
    fn keeps_a_large_lcm_exact() {
        assert!(gcf_json("999999999989 999999999961").contains("\"lcm\":\"999999999950000000000429\""));
    }

    #[test]
    fn explains_bad_input() {
        assert!(gcf_json("").contains("\"waiting\":true"));
        assert!(gcf_json("12").contains("\"waiting\":true"));
        assert!(gcf_json("0 5").contains("The GCF of 0"));
        assert!(gcf_json("-4 6").contains("positive whole numbers"));
        assert!(gcf_json("1.5 2").contains("whole numbers only"));
        assert!(gcf_json("abc").contains("isn't a number"));
    }
}
