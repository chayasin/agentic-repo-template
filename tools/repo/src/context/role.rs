use crate::roles::Role;

pub fn lines(role: &Role) -> Vec<String> {
    let mut out: Vec<String> = role
        .reads
        .iter()
        .map(|p| format!("read      {p}"))
        .collect();
    for (condition, paths) in &role.reads_when {
        out.extend(
            paths
                .iter()
                .map(|p| format!("if needed {p}  ({condition})")),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_come_first_then_each_condition_with_its_paths() {
        let text = "---\nname: r\ndescription: D.\nmodel: opus\nreads: [a.md]\nreadsWhen: { \"b holds\": [b.md, c/] }\n---\n";
        let role = crate::roles::parse("docs/roles/r.md", text).expect("role");
        assert_eq!(
            lines(&role),
            [
                "read      a.md",
                "if needed b.md  (b holds)",
                "if needed c/  (b holds)"
            ]
        );
    }
}
