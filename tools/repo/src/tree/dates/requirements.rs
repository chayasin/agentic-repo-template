use super::plan::Move;
use crate::filing;
use crate::ledger;
use crate::record::header;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static DATED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}/\d{2}/").expect("re"));

pub fn unfiled(root: &Path, place: &str) -> Result<Vec<Move>, String> {
    let mut moves = Vec::new();
    for rel in filing::files_under(root, place)
        .iter()
        .filter(|r| !DATED.is_match(r))
    {
        let from = format!("{place}/{rel}");
        let text = fs::read_to_string(root.join(&from)).map_err(|e| format!("{from}: {e}"))?;
        let events = ledger::events(ledger::history_of(&text));
        let Some(first) = events.first() else {
            return Err(format!("{from}: no history to date it by"));
        };
        let id = header::get(&header::read(&text).fields, "id");
        moves.push(Move {
            to: String::new(),
            name: filing::base(&from).to_owned(),
            from,
            old: id.clone(),
            new: id,
            kind: "requirement".to_owned(),
            date: first.date.clone(),
            place: place.to_owned(),
            task: false,
        });
    }
    Ok(moves)
}

pub fn area_pages(moves: &[Move]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = moves
        .iter()
        .filter(|m| m.kind == "requirement")
        .filter_map(|m| {
            let dir = m.from.rsplit_once('/')?.0;
            let area = dir.strip_prefix(&format!("{}/", m.place))?;
            (!area.contains('/')).then(|| (format!("{dir}/README.md"), format!("{dir}.md")))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_requirement_under_an_area_folder_is_to_move_and_a_dated_one_is_not() {
        let dir = tempfile::tempdir().expect("dir");
        let body = "---\nid: \"req-1\"\n---\n# x\n\n## Now\nx\n\n## History\n- 2026-11-30 · msg-20261130-1 · added · x\n";
        for path in ["r/report/req-1-a.md", "r/2026/11/req-2-b.md"] {
            let full = dir.path().join(path);
            fs::create_dir_all(full.parent().expect("parent")).expect("mk");
            fs::write(full, body).expect("write");
        }
        let found = unfiled(dir.path(), "r").expect("plan");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].from, "r/report/req-1-a.md");
        assert_eq!(found[0].date, "2026-11-30");
    }
}
