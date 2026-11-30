use std::io::{IsTerminal, Read};

const USAGE: &str = "printf '%s' \"<the owner's words>\" | just request <slug> \"<summary>\"";

pub fn quote_from(
    is_terminal: bool,
    read: impl FnOnce() -> std::io::Result<String>,
) -> Result<String, String> {
    if is_terminal {
        return Err(format!("no words piped in; {USAGE}"));
    }
    let words = read().map_err(|e| format!("stdin: {e}"))?;
    if words.trim().is_empty() {
        return Err(format!("the words piped in are empty; {USAGE}"));
    }
    Ok(words)
}

pub fn quote() -> Result<String, String> {
    let stdin = std::io::stdin();
    quote_from(stdin.is_terminal(), || {
        let mut words = String::new();
        stdin.lock().read_to_string(&mut words)?;
        Ok(words)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_is_refused_without_reading() {
        let refused = quote_from(true, || panic!("read"));
        assert!(refused.expect_err("terminal").contains("no words piped in"));
    }

    #[test]
    fn blank_words_are_refused_and_others_kept_exactly() {
        for blank in ["", "  \n"] {
            assert!(quote_from(false, || Ok(blank.to_owned())).is_err());
        }
        let words = "NO I SAID NO\n";
        assert_eq!(
            quote_from(false, || Ok(words.to_owned())).as_deref(),
            Ok(words)
        );
    }
}
