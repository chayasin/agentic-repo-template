use super::plan::Move;
use crate::filing::adr;
use crate::record::header;
use std::fs;
use std::path::Path;

fn slug(rel: &str) -> &str {
    let name = rel.strip_suffix(".md").unwrap_or(rel);
    name.split_once('-').map_or(name, |(_, s)| s)
}

pub fn unfiled(root: &Path, place: &str) -> Result<Vec<Move>, String> {
    let mut moves = Vec::new();
    for rel in adr::files(root, place).iter().filter(|r| adr::is_flat(r)) {
        let from = format!("{place}/{rel}");
        let text = fs::read_to_string(root.join(&from)).map_err(|e| format!("{from}: {e}"))?;
        let fields = header::read(&text).fields;
        let date = header::get(&fields, "date");
        if date.len() != 10 {
            return Err(format!("{from}: no date in the header"));
        }
        let n = adr::number(rel).ok_or(format!("{from}: no number"))?;
        let id = header::get(&fields, "id");
        moves.push(Move {
            to: String::new(),
            name: adr::name("adr", n, slug(rel)),
            old: if id.is_empty() {
                format!("ADR-{n:04}")
            } else {
                id
            },
            new: adr::id("adr", n),
            kind: "adr".to_owned(),
            date,
            place: place.to_owned(),
            task: false,
            from,
        });
    }
    Ok(moves)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_adr_is_to_move_by_its_date_and_a_dated_one_is_not() {
        let dir = tempfile::tempdir().expect("dir");
        let body = "---\nid: \"ADR-0003\"\ndate: \"2026-11-30\"\n---\n# ADR-0003 — x\n";
        for path in [
            "a/0003-no-comments.md",
            "a/2026/11/adr-4-b.md",
            "a/README.md",
        ] {
            let full = dir.path().join(path);
            fs::create_dir_all(full.parent().expect("parent")).expect("mk");
            fs::write(full, body).expect("write");
        }
        let found = unfiled(dir.path(), "a").expect("plan");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "adr-3-no-comments.md");
        assert_eq!(
            (found[0].old.as_str(), found[0].new.as_str()),
            ("ADR-0003", "adr-3")
        );
        assert_eq!(found[0].date, "2026-11-30");
    }
}
