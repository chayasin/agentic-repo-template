use std::io::{IsTerminal, Read};

const USAGE: &str = "printf '%s' \"<the owner's words>\" | just request <slug> \"<summary>\"";
pub const TASK_USAGE: &str =
    "just task <milestone> \"<title>\" --body < what it needs, and where the result goes";
pub const ASK_USAGE: &str = "just ask \"<title>\" < body, the body holding ## Now (the state), ## Choices (each with its effect) and ## Recommendation";

pub fn quote_from(
    is_terminal: bool,
    read: impl FnOnce() -> std::io::Result<String>,
    usage: &str,
) -> Result<String, String> {
    if is_terminal {
        return Err(format!("no words piped in; {usage}"));
    }
    let words = read().map_err(|e| format!("stdin: {e}"))?;
    if words.trim().is_empty() {
        return Err(format!("the words piped in are empty; {usage}"));
    }
    Ok(words)
}

pub fn piped(usage: &str) -> Result<String, String> {
    let stdin = std::io::stdin();
    quote_from(
        stdin.is_terminal(),
        || {
            let mut words = String::new();
            stdin.lock().read_to_string(&mut words)?;
            Ok(words)
        },
        usage,
    )
}

pub fn quote() -> Result<String, String> {
    piped(USAGE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_is_refused_without_reading() {
        let refused = quote_from(true, || panic!("read"), USAGE);
        assert!(refused.expect_err("terminal").contains("no words piped in"));
    }

    #[test]
    fn blank_words_are_refused_and_others_kept_exactly() {
        for blank in ["", "  \n"] {
            assert!(quote_from(false, || Ok(blank.to_owned()), USAGE).is_err());
        }
        let words = "NO I SAID NO\n";
        assert_eq!(
            quote_from(false, || Ok(words.to_owned()), USAGE).as_deref(),
            Ok(words)
        );
    }
}
