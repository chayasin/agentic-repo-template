use super::{Field, field};

pub const TITLE: &str = "# AGENTS.md — ";

pub fn fields(text: &str) -> Vec<Field> {
    let mut found = Vec::new();
    let mut lines = text.lines();
    if let Some(area) = lines.next().and_then(|l| l.strip_prefix(TITLE)) {
        found.push(field("area", -1, area.trim().to_owned()));
    }
    let rules = lines.filter_map(|l| l.strip_prefix("- "));
    for (rule, i) in rules.zip(0..) {
        found.push(field("rules", i, rule.trim().to_owned()));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_gives_the_area_and_each_item_a_rule() {
        let text = "# AGENTS.md — billing\n\n- Cents, never float.\n- Contract first.\n";
        let got: Vec<(String, i64, String)> = fields(text)
            .into_iter()
            .map(|f| (f.key, f.idx, f.value))
            .collect();
        assert_eq!(
            got,
            [
                ("area".into(), -1, "billing".into()),
                ("rules".into(), 0, "Cents, never float.".into()),
                ("rules".into(), 1, "Contract first.".into()),
            ]
        );
        assert!(fields("# Billing\n").is_empty());
    }
}
