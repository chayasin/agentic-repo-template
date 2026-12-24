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

fn successors<'a>(known: &'a HashMap<String, Standing>, path: &'a str) -> Vec<&'a str> {
    let mut seen = vec![path];
    while let Some(next) = known
        .get(seen[seen.len() - 1])
        .and_then(|s| s.successor.as_deref())
        .filter(|next| !seen.contains(next))
    {
        seen.push(next);
    }
    seen.split_off(1)
}

pub fn ranked(known: &HashMap<String, Standing>, hits: Vec<Hit>) -> Vec<Hit> {
    let last: HashMap<&str, usize> = hits
        .iter()
        .enumerate()
        .map(|(at, h)| (h.path.as_str(), at))
        .collect();
    let keys: Vec<(usize, usize)> = hits
        .iter()
        .enumerate()
        .map(|(at, h)| {
            let above = successors(known, &h.path);
            let found: Vec<usize> = above.iter().filter_map(|p| last.get(p).copied()).collect();
            (found.iter().copied().fold(at, usize::max), found.len())
        })
        .collect();
    let mut keyed: Vec<((usize, usize), Hit)> = keys.into_iter().zip(hits).collect();
    keyed.sort_by_key(|(key, _)| *key);
    keyed.into_iter().map(|(_, hit)| hit).collect()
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
    fn a_cycle_loses_no_hit() {
        let gone = |next: &str| Standing {
            mark: String::new(),
            successor: Some(next.into()),
        };
        let known = HashMap::from([("a".to_owned(), gone("b")), ("b".into(), gone("a"))]);
        let hits = ["a", "b", "x"].iter().map(|p| hit(p)).collect();
        assert_eq!(ranked(&known, hits).len(), 3);
    }

    #[test]
    fn a_superseded_hit_goes_below_the_one_that_replaced_it_and_others_keep_their_order() {
        assert_eq!(order(&["old", "x", "new", "y"]), ["x", "new", "old", "y"]);
        assert_eq!(order(&["old", "old", "new"]), ["new", "old", "old"]);
        assert_eq!(order(&["new", "old"]), ["new", "old"]);
        assert_eq!(order(&["old", "new", "last"]), ["last", "new", "old"]);
        assert_eq!(order(&["old", "x"]), ["old", "x"]);
        assert_eq!(order(&["new", "old", "last"]), ["last", "new", "old"]);
        assert_eq!(order(&["last", "old"]), ["last", "old"]);
        assert_eq!(order(&["old", "x", "last"]), ["x", "last", "old"]);
    }
}
