pub fn strings(json: &str) -> Option<Vec<(String, String)>> {
    let mut at = Cursor {
        chars: json.chars().collect(),
        at: 0,
    };
    let mut found = Vec::new();
    at.blank();
    at.eat('{')?;
    loop {
        at.blank();
        if at.peek()? == '}' {
            return Some(found);
        }
        let key = at.string()?;
        at.blank();
        at.eat(':')?;
        at.blank();
        if at.peek()? == '"' {
            found.push((key, at.string()?));
        } else {
            at.skip_value()?;
        }
        at.blank();
        if at.peek()? == ',' {
            at.at += 1;
        }
    }
}

pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Cursor {
    chars: Vec<char>,
    at: usize,
}

impl Cursor {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn blank(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, want: char) -> Option<()> {
        (self.peek()? == want).then(|| self.at += 1)
    }

    fn hex4(&mut self) -> Option<u32> {
        let digits: String = self.chars.get(self.at..self.at + 4)?.iter().collect();
        self.at += 4;
        u32::from_str_radix(&digits, 16).ok()
    }

    fn low_surrogate(&mut self) -> Option<u32> {
        let rest = self.chars.get(self.at..self.at + 2)?;
        if rest != ['\\', 'u'] {
            return None;
        }
        let saved = self.at;
        self.at += 2;
        let low = self.hex4().filter(|l| (0xDC00..0xE000).contains(l));
        if low.is_none() {
            self.at = saved;
        }
        low
    }

    fn unicode(&mut self) -> Option<char> {
        let high = self.hex4()?;
        let code = match high {
            0xD800..0xDC00 => self
                .low_surrogate()
                .map(|low| 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)),
            0xDC00..0xE000 => None,
            other => Some(other),
        };
        Some(code.and_then(char::from_u32).unwrap_or('\u{FFFD}'))
    }

    fn escaped(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += 1;
        Some(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'u' => self.unicode()?,
            other => other,
        })
    }

    fn string(&mut self) -> Option<String> {
        self.eat('"')?;
        let mut out = String::new();
        loop {
            let c = self.peek()?;
            self.at += 1;
            match c {
                '"' => return Some(out),
                '\\' => out.push(self.escaped()?),
                other => out.push(other),
            }
        }
    }

    fn skip_value(&mut self) -> Option<()> {
        let mut depth = 0usize;
        loop {
            match self.peek()? {
                '"' => {
                    self.string()?;
                    if depth == 0 {
                        return Some(());
                    }
                    continue;
                }
                '{' | '[' => depth += 1,
                '}' | ']' if depth == 0 => return Some(()),
                '}' | ']' => depth -= 1,
                ',' if depth == 0 => return Some(()),
                _ => {}
            }
            self.at += 1;
            if depth == 0 && self.peek().is_none_or(|c| c == ',' || c == '}') {
                return Some(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prompt(json: &str) -> Option<String> {
        strings(json)?
            .into_iter()
            .find(|(k, _)| k == "prompt")
            .map(|(_, v)| v)
    }

    #[test]
    fn the_prompt_is_read_past_other_fields_with_escapes_and_pairs() {
        let json = r#"{"session_id":"a","meta":{"prompt":"no","x":[1,"y"]},"n":12,"prompt":"hi\n\"q\" \u00e9 \ud83d\ude00","cwd":"/x"}"#;
        assert_eq!(prompt(json).as_deref(), Some("hi\n\"q\" é 😀"));
        assert_eq!(prompt(r#"{"a":1}"#), None);
        assert_eq!(strings("not json"), None);
    }

    #[test]
    fn a_lone_surrogate_becomes_the_replacement_character_and_nothing_else_changes() {
        assert_eq!(
            prompt(r#"{"prompt":"a\ud83dz"}"#).as_deref(),
            Some("a\u{FFFD}z")
        );
        assert_eq!(
            prompt(r#"{"prompt":"a\ude00\u0041"}"#).as_deref(),
            Some("a\u{FFFD}A")
        );
        assert_eq!(
            prompt(r#"{"prompt":"a\ud83d\u0041"}"#).as_deref(),
            Some("a\u{FFFD}A")
        );
    }

    #[test]
    fn quoting_round_trips() {
        let words = "a \"b\" \\ \n\t\u{1} é 😀";
        let json = format!("{{\"prompt\":{}}}", quote(words));
        assert_eq!(prompt(&json).as_deref(), Some(words));
    }
}
