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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_may_repeat_and_is_found_after_the_words() {
        let args = ["--for", "RQ-1", "x", "--for", "RQ-2"];
        assert_eq!(all(&args, "for"), ["RQ-1", "RQ-2"]);
        assert_eq!(one(&args, "area"), None);
    }
}
