use super::adrs::{Adr, adrs, amenders, word_of};
use crate::ids::Ids;
use crate::search::Hit;
use std::collections::HashMap;

pub struct Standing {
    pub mark: String,
    pub successor: Option<String>,
}

fn standing(ids: &Ids, folder: &str, of: &Adr, all: &[Adr]) -> Standing {
    let next = all
        .iter()
        .find(|b| !of.superseded_by.is_empty() && ids.same(&b.id, &of.superseded_by));
    let by = amenders(ids, of, all);
    let mut mark = if of.status == "superseded" && !of.superseded_by.is_empty() {
        format!("superseded by {}", word_of(ids, &of.superseded_by))
    } else {
        of.status.clone()
    };
    if !by.is_empty() {
        mark = format!("{mark}, amended by {}", by.join(", "));
    }
    Standing {
        mark,
        successor: next.map(|b| format!("{folder}/{}", b.file)),
    }
}

pub fn standings(
    db: &rusqlite::Connection,
    ids: &Ids,
    folder: &str,
) -> rusqlite::Result<HashMap<String, Standing>> {
    let all = adrs(db, folder)?;
    let by_path = all.iter().map(|a| {
        (
            format!("{folder}/{}", a.file),
            standing(ids, folder, a, &all),
        )
    });
    Ok(by_path.collect())
}

fn replaced_by(known: &HashMap<String, Standing>, hit: &Hit, later: &[Hit]) -> Option<usize> {
    let successor = known.get(&hit.path)?.successor.as_ref()?;
    later.iter().rposition(|h| &h.path == successor)
}

pub fn ranked(known: &HashMap<String, Standing>, mut hits: Vec<Hit>) -> Vec<Hit> {
    let mut at = hits.len();
    while at > 0 {
        at -= 1;
        if let Some(below) = replaced_by(known, &hits[at], &hits[at + 1..]) {
            let hit = hits.remove(at);
            hits.insert(at + below + 1, hit);
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(path: &str) -> Hit {
        Hit {
            path: path.into(),
            line: 1,
            heading: String::new(),
            snippet: String::new(),
        }
    }

    fn order(paths: &[&str]) -> Vec<String> {
        let gone = |next: &str| Standing {
            mark: String::new(),
            successor: Some(next.into()),
        };
        let known = HashMap::from([
            ("old".to_owned(), gone("new")),
            ("new".into(), gone("last")),
        ]);
        let hits = paths.iter().map(|p| hit(p)).collect();
        ranked(&known, hits).into_iter().map(|h| h.path).collect()
    }

    #[test]
    fn a_superseded_hit_goes_below_the_one_that_replaced_it_and_others_keep_their_order() {
        assert_eq!(order(&["old", "x", "new", "y"]), ["x", "new", "old", "y"]);
        assert_eq!(order(&["old", "old", "new"]), ["new", "old", "old"]);
        assert_eq!(order(&["new", "old"]), ["new", "old"]);
        assert_eq!(order(&["old", "new", "last"]), ["last", "new", "old"]);
        assert_eq!(order(&["old", "x"]), ["old", "x"]);
    }
}
