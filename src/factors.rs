//! Factors of a number, or the factors shared by several numbers.

use crate::json::Json;
use crate::lcm::{factorize, MAX_VALUE};

pub const MAX_NUMBERS: usize = 5;

enum ParseError {
    /// Nothing has been typed yet, so this isn't shown as a mistake.
    Waiting,
    Invalid(String),
}

/// A comma can group thousands, as in 1,000, or separate numbers, as in 12,18.
fn is_grouped_thousands(token: &str) -> bool {
    let mut groups = token.split(',');
    let first = groups.next().unwrap_or("");
    let rest: Vec<&str> = groups.collect();
    !rest.is_empty()
        && (1..=3).contains(&first.len())
        && !first.starts_with('0')
        && rest.iter().all(|group| group.len() == 3)
}

fn parse(input: &str) -> Result<Vec<u64>, ParseError> {
    let mut numbers = Vec::new();

    for token in input.split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '+' | '|')) {
        let pieces: Vec<String> = if is_grouped_thousands(token) {
            vec![token.replace(',', "")]
        } else {
            token.split(',').map(str::to_string).collect()
        };
        for piece in pieces.iter().filter(|piece| !piece.is_empty()) {
            if piece.starts_with(['-', '\u{2212}']) {
                return Err(ParseError::Invalid(
                    "Use a positive number. For -12, enter 12 and put a minus sign on any factor.".to_string(),
                ));
            }
            if piece.contains('.') {
                return Err(ParseError::Invalid("Use whole numbers only, so remove the point.".to_string()));
            }
            if let Some(bad) = piece.chars().find(|c| !c.is_ascii_digit()) {
                return Err(ParseError::Invalid(format!(
                    "\"{bad}\" isn't a number. Enter a whole number such as 36."
                )));
            }
            let too_big = || ParseError::Invalid("Numbers can be up to 1,000,000,000,000.".to_string());
            let value: u64 = piece.parse().map_err(|_| too_big())?;
            if value > MAX_VALUE {
                return Err(too_big());
            }
            if value == 0 {
                return Err(ParseError::Invalid(
                    "Every number divides into 0, so 0 has no list of factors. Use 1 or higher.".to_string(),
                ));
            }
            numbers.push(value);
        }
    }

    if numbers.is_empty() {
        return Err(ParseError::Waiting);
    }
    if numbers.len() > MAX_NUMBERS {
        return Err(ParseError::Invalid(format!("You can enter up to {MAX_NUMBERS} numbers at a time.")));
    }
    Ok(numbers)
}

/// Every factor, smallest first.
pub fn divisors(value: u64) -> Vec<u64> {
    let mut list = vec![1u64];
    for (prime, power) in factorize(value) {
        let size = list.len();
        let mut multiplier = 1;
        for _ in 0..power {
            multiplier *= prime;
            for index in 0..size {
                list.push(list[index] * multiplier);
            }
        }
    }
    list.sort_unstable();
    list
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn array(items: Vec<String>) -> String {
    format!("[{}]", items.join(","))
}

fn numbers_array(values: &[u64]) -> String {
    array(values.iter().map(u64::to_string).collect())
}

fn single(value: u64) -> String {
    let factors = divisors(value);
    let primes = factorize(value);
    let sum: u64 = factors.iter().sum();
    let proper = sum - value;

    let kind = match proper.cmp(&value) {
        std::cmp::Ordering::Equal => "perfect",
        std::cmp::Ordering::Greater => "abundant",
        std::cmp::Ordering::Less => "deficient",
    };

    let prime_rows = primes
        .iter()
        .map(|(prime, power)| Json::object().num("prime", *prime).num("power", *power as u64).finish())
        .collect();

    // Pairs meet in the middle of the sorted list, and a square's root pairs with itself.
    let pairs = factors
        .iter()
        .take((factors.len() + 1) / 2)
        .map(|small| numbers_array(&[*small, value / small]))
        .collect();

    let mut tree = Vec::new();
    let mut remaining = value;
    for (prime, power) in &primes {
        for _ in 0..*power {
            tree.push(
                Json::object()
                    .num("value", remaining)
                    .num("prime", *prime)
                    .num("quotient", remaining / prime)
                    .finish(),
            );
            remaining /= prime;
        }
    }

    Json::object()
        .bool("ok", true)
        .bool("multi", false)
        .num("number", value)
        .raw("factors", &numbers_array(&factors))
        .num("sum", sum)
        .num("properSum", proper)
        .str("kind", kind)
        .bool("prime", factors.len() == 2)
        .bool("square", factors.len() % 2 == 1)
        .raw("primes", &array(prime_rows))
        .raw("pairs", &array(pairs))
        .raw("tree", &array(tree))
        .finish()
}

fn several(values: &[u64]) -> String {
    let shared = values.iter().fold(0, |current, value| gcd(current, *value));
    let lists = values
        .iter()
        .map(|value| Json::object().num("number", *value).raw("factors", &numbers_array(&divisors(*value))).finish())
        .collect();

    Json::object()
        .bool("ok", true)
        .bool("multi", true)
        .raw("numbers", &numbers_array(values))
        .raw("common", &numbers_array(&divisors(shared)))
        .num("gcf", shared)
        .raw("lists", &array(lists))
        .finish()
}

pub fn factors_json(input: &str) -> String {
    match parse(input) {
        Ok(numbers) if numbers.len() == 1 => single(numbers[0]),
        Ok(numbers) => several(&numbers),
        Err(ParseError::Waiting) => Json::object()
            .bool("ok", false)
            .bool("waiting", true)
            .str("error", "Enter a number.")
            .finish(),
        Err(ParseError::Invalid(message)) => {
            Json::object().bool("ok", false).bool("waiting", false).str("error", &message).finish()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisors_match_a_brute_force_check() {
        for value in 1..=3000u64 {
            let expected: Vec<u64> = (1..=value).filter(|n| value % n == 0).collect();
            assert_eq!(divisors(value), expected, "{value}");
        }
    }

    #[test]
    fn handles_the_largest_values() {
        let list = divisors(MAX_VALUE);
        assert_eq!(list.len(), 169);
        assert_eq!(list.first(), Some(&1));
        assert_eq!(list.last(), Some(&MAX_VALUE));
        assert_eq!(divisors(999999999989), vec![1, 999999999989]);
        // A highly divisible number below the limit.
        assert_eq!(divisors(963761198400).len(), 6720);
    }

    #[test]
    fn describes_one_number() {
        let json = factors_json("36");
        assert!(json.contains("\"factors\":[1,2,3,4,6,9,12,18,36]"));
        assert!(json.contains("\"sum\":91"));
        assert!(json.contains("\"properSum\":55"));
        assert!(json.contains("\"kind\":\"abundant\""));
        assert!(json.contains("\"prime\":false,\"square\":true"));
        assert!(json.contains("\"pairs\":[[1,36],[2,18],[3,12],[4,9],[6,6]]"));
        assert!(json.contains("\"primes\":[{\"prime\":2,\"power\":2},{\"prime\":3,\"power\":2}]"));
    }

    #[test]
    fn classifies_numbers() {
        assert!(factors_json("6").contains("\"kind\":\"perfect\""));
        assert!(factors_json("28").contains("\"kind\":\"perfect\""));
        assert!(factors_json("12").contains("\"kind\":\"abundant\""));
        assert!(factors_json("97").contains("\"kind\":\"deficient\""));
        assert!(factors_json("97").contains("\"prime\":true"));
        let one = factors_json("1");
        assert!(one.contains("\"factors\":[1]"));
        assert!(one.contains("\"prime\":false,\"square\":true"));
        assert!(one.contains("\"tree\":[]"));
    }

    #[test]
    fn builds_the_factor_tree() {
        assert!(factors_json("12").contains(
            "\"tree\":[{\"value\":12,\"prime\":2,\"quotient\":6},{\"value\":6,\"prime\":2,\"quotient\":3},{\"value\":3,\"prime\":3,\"quotient\":1}]"
        ));
    }

    #[test]
    fn reads_commas_as_thousands_or_separators() {
        assert!(factors_json("1,000").contains("\"number\":1000"));
        assert!(factors_json("1,000,000").contains("\"number\":1000000"));
        assert!(factors_json("12,18").contains("\"common\":[1,2,3,6]"));
        assert!(factors_json("12, 18").contains("\"common\":[1,2,3,6]"));
        assert!(factors_json("12 18 30").contains("\"gcf\":6"));
        // Three digits after a comma read as thousands, and a space makes it two numbers.
        assert!(factors_json("100,200").contains("\"number\":100200"));
        assert!(factors_json("100, 200").contains("\"multi\":true"));
    }

    #[test]
    fn finds_common_factors() {
        let json = factors_json("7 13");
        assert!(json.contains("\"common\":[1]"));
        assert!(json.contains("\"gcf\":1"));
        assert!(json.contains("{\"number\":7,\"factors\":[1,7]}"));
    }

    #[test]
    fn explains_bad_input() {
        assert!(factors_json("").contains("\"waiting\":true"));
        assert!(factors_json("   ").contains("\"waiting\":true"));
        assert!(factors_json("0").contains("Every number divides into 0"));
        assert!(factors_json("-12").contains("positive number"));
        assert!(factors_json("1.5").contains("whole numbers only"));
        assert!(factors_json("abc").contains("isn't a number"));
        assert!(factors_json("1000000000001").contains("up to 1,000,000,000,000"));
        assert!(factors_json("1 2 3 4 5 6").contains("up to 5 numbers"));
    }
}
