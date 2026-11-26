//! Translation between UTF-8 text and binary.

use crate::json::{quote, Json};

pub fn text_to_binary(text: &str, separator: &str) -> String {
    let bytes: Vec<String> = text.bytes().map(|byte| format!("{byte:08b}")).collect();
    bytes.join(separator)
}

/// Decodes UTF-8 binary. Groups separated by spaces may drop leading zeros;
/// bits with no separators must come in complete 8-bit bytes.
pub fn binary_to_text(input: &str) -> Result<String, String> {
    let groups: Vec<&str> = input
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|group| !group.is_empty())
        .collect();

    let mut bytes = Vec::new();
    for group in &groups {
        // Code samples often write each byte as 0b01001000.
        let group = group.strip_prefix("0b").or_else(|| group.strip_prefix("0B")).unwrap_or(group);
        if let Some(bad) = group.chars().find(|c| *c != '0' && *c != '1') {
            return Err(format!("\"{bad}\" is not a binary digit. Binary uses only 0 and 1."));
        }
        let length = group.len();
        if length <= 8 && (groups.len() > 1 || length == 8) {
            bytes.push(u8::from_str_radix(group, 2).unwrap());
        } else if length % 8 == 0 {
            for chunk in group.as_bytes().chunks(8) {
                let chunk = std::str::from_utf8(chunk).unwrap();
                bytes.push(u8::from_str_radix(chunk, 2).unwrap());
            }
        } else {
            return Err(format!(
                "A group of {length} bits cannot be split into 8-bit bytes. Check for a missing or extra digit."
            ));
        }
    }

    String::from_utf8(bytes)
        .map_err(|_| "These bytes are not valid UTF-8 text. Check for a missing or changed byte.".to_string())
}

/// Text plus the per-character detail the page shows.
pub fn describe_text(text: &str, separator: &str) -> String {
    Json::object()
        .bool("ok", true)
        .str("text", text)
        .str("binary", &text_to_binary(text, separator))
        .num("characters", text.chars().count() as u64)
        .num("bytes", text.len() as u64)
        .raw("rows", &character_rows(text))
        .finish()
}

pub fn decode_json(input: &str, separator: &str) -> String {
    match binary_to_text(input) {
        Ok(text) => describe_text(&text, separator),
        Err(error) => Json::object().bool("ok", false).str("error", &error).finish(),
    }
}

/// Longest list of character cards returned, so long pastes stay fast.
const MAX_ROWS: usize = 60;

fn character_rows(text: &str) -> String {
    let rows: Vec<String> = text
        .chars()
        .take(MAX_ROWS)
        .map(|c| {
            let mut buffer = [0u8; 4];
            let bytes: Vec<String> = c
                .encode_utf8(&mut buffer)
                .bytes()
                .map(|byte| quote(&format!("{byte:08b}")))
                .collect();
            Json::object()
                .str("character", &c.to_string())
                .str("codePoint", &format!("U+{:04X}", c as u32))
                .raw("bytes", &format!("[{}]", bytes.join(",")))
                .finish()
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_converts_to_binary() {
        assert_eq!(text_to_binary("Hi", " "), "01001000 01101001");
        assert_eq!(text_to_binary("Hi", ""), "0100100001101001");
        assert_eq!(text_to_binary("", " "), "");
        assert_eq!(text_to_binary("é", " "), "11000011 10101001");
    }

    #[test]
    fn binary_converts_back_to_text() {
        assert_eq!(binary_to_text("01001000 01101001").unwrap(), "Hi");
        assert_eq!(binary_to_text("0100100001101001").unwrap(), "Hi");
        assert_eq!(binary_to_text("1001000 1101001").unwrap(), "Hi");
        assert_eq!(binary_to_text("01001000,01101001").unwrap(), "Hi");
        assert_eq!(binary_to_text("0b01001000 0B01101001").unwrap(), "Hi");
        assert_eq!(binary_to_text("   ").unwrap(), "");
        for text in ["Hello, world!", "नमस्ते", "Grüße", "👋🏽"] {
            assert_eq!(binary_to_text(&text_to_binary(text, " ")).unwrap(), text);
        }
    }

    #[test]
    fn binary_to_text_reports_bad_input() {
        assert!(binary_to_text("01002000").unwrap_err().contains("\"2\" is not a binary digit"));
        assert!(binary_to_text("010010001").unwrap_err().contains("9 bits"));
        assert!(binary_to_text("01001").unwrap_err().contains("5 bits"));
        assert!(binary_to_text("11111111").unwrap_err().contains("not valid UTF-8"));
    }

    #[test]
    fn rows_keep_multibyte_characters_whole() {
        let json = describe_text("A👋", " ");
        assert!(json.contains("\"characters\":2,\"bytes\":5"));
        assert!(json.contains("\"codePoint\":\"U+0041\",\"bytes\":[\"01000001\"]"));
        assert!(json.contains("U+1F44B"));
    }

    #[test]
    fn rows_are_capped_but_counts_are_not() {
        let json = describe_text(&"a".repeat(100), "");
        assert!(json.contains("\"characters\":100"));
        assert_eq!(json.matches("codePoint").count(), MAX_ROWS);
    }
}
