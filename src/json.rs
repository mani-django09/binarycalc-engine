//! A tiny JSON object writer, so the WebAssembly file stays small.

pub struct Json {
    text: String,
}

impl Json {
    pub fn object() -> Self {
        Json { text: String::from("{") }
    }

    fn key(mut self, key: &str) -> Self {
        if self.text.len() > 1 {
            self.text.push(',');
        }
        self.text.push('"');
        self.text.push_str(key);
        self.text.push_str("\":");
        self
    }

    pub fn str(self, key: &str, value: &str) -> Self {
        let mut this = self.key(key);
        this.text.push_str(&quote(value));
        this
    }

    pub fn bool(self, key: &str, value: bool) -> Self {
        let mut this = self.key(key);
        this.text.push_str(if value { "true" } else { "false" });
        this
    }

    pub fn num(self, key: &str, value: u64) -> Self {
        let mut this = self.key(key);
        this.text.push_str(&value.to_string());
        this
    }

    /// Adds a value that is already valid JSON.
    pub fn raw(self, key: &str, value: &str) -> Self {
        let mut this = self.key(key);
        this.text.push_str(value);
        this
    }

    pub fn finish(mut self) -> String {
        self.text.push('}');
        self.text
    }
}

pub fn quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_backslashes_and_control_characters() {
        assert_eq!(quote("a\"b\\c\n"), "\"a\\\"b\\\\c\\u000a\"");
        assert_eq!(quote("नमस्ते"), "\"नमस्ते\"");
    }

    #[test]
    fn builds_objects() {
        let json = Json::object().bool("ok", true).num("n", 3).str("s", "x").raw("r", "[1]").finish();
        assert_eq!(json, "{\"ok\":true,\"n\":3,\"s\":\"x\",\"r\":[1]}");
    }
}
