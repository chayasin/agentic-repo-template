pub fn all(args: &[&str], name: &str) -> Vec<String> {
    let flag = format!("--{name}");
    args.windows(2)
        .filter(|w| w[0] == flag)
        .map(|w| w[1].to_owned())
        .collect()
}

pub fn one(args: &[&str], name: &str) -> Option<String> {
    all(args, name).into_iter().next()
}

pub fn refuse(command: &str, args: &[&str]) -> Result<(), String> {
    let fixed = match command {
        "adr" => return check(&args[1..], &[("topic", true)]),
        "ask" => 1,
        "session" | "done" => 2,
        "change" | "drop" => 3,
        "answer" => 4,
        _ => return Ok(()),
    };
    check(&args[fixed..], &[])
}

pub fn check_all(args: &[String], known: &[(&str, bool)]) -> Result<(), String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    check(&words, known)
}

pub fn check(args: &[&str], known: &[(&str, bool)]) -> Result<(), String> {
    let names: Vec<String> = known.iter().map(|(n, _)| format!("--{n}")).collect();
    let mut at = 0;
    while at < args.len() {
        let arg = args[at];
        let Some(name) = arg.strip_prefix("--") else {
            return Err(format!("unexpected argument {arg:?}"));
        };
        let Some((_, takes)) = known.iter().find(|(n, _)| *n == name) else {
            let allowed = if names.is_empty() {
                "none".to_owned()
            } else {
                names.join(", ")
            };
            return Err(format!("unknown flag {arg}; the flags here: {allowed}"));
        };
        if *takes {
            match args.get(at + 1) {
                Some(value) if !value.starts_with("--") => at += 1,
                _ => return Err(format!("{arg} needs a value")),
            }
        }
        at += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_may_repeat_and_is_found_after_the_words() {
        let args = ["--for", "RQ-1", "x", "--for", "RQ-2"];
        assert_eq!(all(&args, "for"), ["RQ-1", "RQ-2"]);
        assert_eq!(one(&args, "area"), None);
    }

    #[test]
    fn an_unknown_flag_a_missing_value_or_a_stray_word_is_refused() {
        let known = [("for", true), ("all", false)];
        assert!(check(&["--for", "RQ-1", "--all"], &known).is_ok());
        assert!(
            check(&["--group", "x"], &known)
                .unwrap_err()
                .contains("unknown flag --group")
        );
        assert!(
            check(&["--for"], &known)
                .unwrap_err()
                .contains("needs a value")
        );
        assert!(
            check(&["--for", "--all"], &known)
                .unwrap_err()
                .contains("needs a value")
        );
        assert!(
            check(&["stray"], &known)
                .unwrap_err()
                .contains("unexpected argument")
        );
    }
}
