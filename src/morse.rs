//! Translation between text and International Morse code.
//! The page's chart lives in src/data/morse.ts, and a test checks the two agree.

use crate::json::{quote, Json};

const TABLE: [(char, &str); 54] = [
    ('A', ".-"), ('B', "-..."), ('C', "-.-."), ('D', "-.."), ('E', "."), ('F', "..-."),
    ('G', "--."), ('H', "...."), ('I', ".."), ('J', ".---"), ('K', "-.-"), ('L', ".-.."),
    ('M', "--"), ('N', "-."), ('O', "---"), ('P', ".--."), ('Q', "--.-"), ('R', ".-."),
    ('S', "..."), ('T', "-"), ('U', "..-"), ('V', "...-"), ('W', ".--"), ('X', "-..-"),
    ('Y', "-.--"), ('Z', "--.."),
    ('0', "-----"), ('1', ".----"), ('2', "..---"), ('3', "...--"), ('4', "....-"),
    ('5', "....."), ('6', "-...."), ('7', "--..."), ('8', "---.."), ('9', "----."),
    ('.', ".-.-.-"), (',', "--..--"), ('?', "..--.."), ('\'', ".----."), ('!', "-.-.--"),
    ('/', "-..-."), ('(', "-.--."), (')', "-.--.-"), ('&', ".-..."), (':', "---..."),
    (';', "-.-.-."), ('=', "-...-"), ('+', ".-.-."), ('-', "-....-"), ('_', "..--.-"),
    ('"', ".-..-."), ('$', "...-..-"), ('@', ".--.-."),
];

/// SOS is sent as one unbroken signal, so it arrives with no letter gaps.
const SOS: &str = "...---...";

/// Longest list of character cards returned, so long pastes stay fast.
const MAX_ROWS: usize = 60;

fn code_for(character: char) -> Option<&'static str> {
    TABLE.iter().find(|(c, _)| *c == character).map(|(_, code)| *code)
}

fn character_for(code: &str) -> Option<char> {
    TABLE.iter().find(|(_, c)| *c == code).map(|(character, _)| *character)
}

struct Token {
    shown: String,
    code: String,
}

/// Words of tokens become one JSON answer.
fn describe(words: &[Vec<Token>], skipped: &[char], unknown: &[String]) -> String {
    let morse: Vec<String> = words
        .iter()
        .map(|word| word.iter().map(|t| t.code.as_str()).collect::<Vec<_>>().join(" "))
        .collect();
    let text: Vec<String> = words
        .iter()
        .map(|word| word.iter().map(|t| t.shown.as_str()).collect::<String>())
        .collect();
    let tokens = words.iter().flatten();
    let count = tokens.clone().count();
    let rows: Vec<String> = tokens
        .take(MAX_ROWS)
        .map(|token| Json::object().str("character", &token.shown).str("code", &token.code).finish())
        .collect();
    let skipped: Vec<String> = skipped.iter().map(|c| quote(&c.to_string())).collect();
    let unknown: Vec<String> = unknown.iter().map(|code| quote(code)).collect();

    Json::object()
        .bool("ok", true)
        .str("text", &text.join(" "))
        .str("morse", &morse.join(" / "))
        .num("characters", count as u64)
        .raw("rows", &format!("[{}]", rows.join(",")))
        .raw("skipped", &format!("[{}]", skipped.join(",")))
        .raw("unknown", &format!("[{}]", unknown.join(",")))
        .finish()
}

pub fn encode_json(text: &str) -> String {
    let mut skipped: Vec<char> = Vec::new();
    let mut words: Vec<Vec<Token>> = Vec::new();

    for word in text.split_whitespace() {
        let mut tokens = Vec::new();
        for character in word.chars().flat_map(char::to_uppercase) {
            match code_for(character) {
                Some(code) => tokens.push(Token { shown: character.to_string(), code: code.to_string() }),
                None => {
                    if !skipped.contains(&character) {
                        skipped.push(character);
                    }
                }
            }
        }
        if !tokens.is_empty() {
            words.push(tokens);
        }
    }
    describe(&words, &skipped, &[])
}

/// Accepts the dots and dashes that word processors and web pages produce.
fn symbol(character: char) -> Option<char> {
    match character {
        '.' | '·' | '•' | '∙' => Some('.'),
        '-' | '–' | '—' | '−' | '_' => Some('-'),
        _ => None,
    }
}

pub fn decode_json(input: &str) -> String {
    let mut words: Vec<Vec<Token>> = vec![Vec::new()];
    let mut unknown: Vec<String> = Vec::new();
    let mut code = String::new();
    let mut spaces = 0;

    let mut finish_letter = |code: &mut String, words: &mut Vec<Vec<Token>>| {
        if code.is_empty() {
            return;
        }
        let shown = if code == SOS {
            "SOS".to_string()
        } else if let Some(character) = character_for(code) {
            character.to_string()
        } else {
            if !unknown.contains(code) {
                unknown.push(code.clone());
            }
            "\u{FFFD}".to_string()
        };
        words.last_mut().unwrap().push(Token { shown, code: std::mem::take(code) });
    };

    for character in input.chars() {
        if let Some(mark) = symbol(character) {
            if spaces > 0 {
                finish_letter(&mut code, &mut words);
                if spaces >= 3 && !words.last().unwrap().is_empty() {
                    words.push(Vec::new());
                }
                spaces = 0;
            }
            code.push(mark);
        } else if matches!(character, '/' | '|' | '\\' | '\n') {
            finish_letter(&mut code, &mut words);
            spaces = 0;
            if !words.last().unwrap().is_empty() {
                words.push(Vec::new());
            }
        } else if character.is_whitespace() {
            spaces += 1;
        } else {
            let error = format!("\"{character}\" isn't Morse code. Use dots, dashes, spaces and slashes.");
            return Json::object().bool("ok", false).str("error", &error).finish();
        }
    }
    finish_letter(&mut code, &mut words);
    words.retain(|word| !word.is_empty());

    describe(&words, &[], &unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_letters_and_word_gaps() {
        let json = encode_json("Hi there");
        assert!(json.contains("\"morse\":\".... .. / - .... . .-. .\""));
        assert!(json.contains("\"text\":\"HI THERE\""));
        assert!(json.contains("\"characters\":7"));
    }

    #[test]
    fn collapses_any_whitespace_into_one_word_gap() {
        assert!(encode_json("  a \n\n b  ").contains("\"morse\":\".- / -...\""));
        assert!(encode_json("   ").contains("\"morse\":\"\""));
    }

    #[test]
    fn reports_characters_it_cannot_send() {
        let json = encode_json("A€ नB€");
        assert!(json.contains("\"morse\":\".- / -...\""));
        assert!(json.contains("\"skipped\":[\"€\",\"न\"]"));
    }

    #[test]
    fn a_word_of_only_unsupported_characters_leaves_no_gap() {
        assert!(encode_json("A € B").contains("\"morse\":\".- / -...\""));
    }

    #[test]
    fn decodes_slashes_triple_spaces_and_new_lines() {
        for input in [".... .. / -", ".... ..   -", ".... ..\n-", ".... .. | -", "  .... ..  /  -  "] {
            assert!(decode_json(input).contains("\"text\":\"HI T\""), "{input}");
        }
    }

    #[test]
    fn decodes_pasted_typographic_marks() {
        assert!(decode_json("•••• ·· / —").contains("\"text\":\"HI T\""));
        assert!(decode_json("– –").contains("\"text\":\"TT\""));
    }

    #[test]
    fn reads_sos_as_one_signal() {
        let json = decode_json("...---...");
        assert!(json.contains("\"text\":\"SOS\""));
        assert!(json.contains("\"characters\":1"));
    }

    #[test]
    fn marks_unknown_codes() {
        let json = decode_json("....... .");
        assert!(json.contains("\"text\":\"\u{FFFD}E\""));
        assert!(json.contains("\"unknown\":[\".......\"]"));
    }

    #[test]
    fn rejects_other_characters() {
        let json = decode_json(".- x");
        assert!(json.starts_with("{\"ok\":false"));
        assert!(json.contains("\\\"x\\\" isn't Morse code"));
    }

    #[test]
    fn every_code_round_trips_and_is_unique() {
        for (character, code) in TABLE {
            assert_eq!(character_for(code), Some(character));
        }
    }

    #[test]
    fn empty_input_is_fine() {
        assert!(decode_json("").contains("\"morse\":\"\""));
        assert!(encode_json("").contains("\"characters\":0"));
    }
}
