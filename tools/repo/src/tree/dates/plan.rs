use crate::filing;
use crate::ids::{Family, Ids};
use crate::lists::bare;
use crate::record::header;
use crate::settings::Settings;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

pub struct Move {
    pub from: String,
    pub to: String,
    pub old: String,
    pub new: String,
    pub kind: String,
    pub date: String,
    pub name: String,
    pub place: String,
    pub task: bool,
}

type Read = (Vec<Old>, Vec<u64>, Vec<String>);

struct Old {
    from: String,
    id: String,
    n: u64,
    word: String,
    date: String,
    kind: String,
    name: String,
    place: String,
    task: bool,
}

fn default_kind(word: &str) -> &'static str {
    if word == "D" { "design" } else { "feat" }
}

fn slug_of(from: &str) -> String {
    let base = filing::base(from);
    base.splitn(3, '-').nth(2).unwrap_or(base).to_owned()
}

fn read_old(root: &Path, ids: &Ids, place: &str, task: bool) -> Result<Read, String> {
    let (mut old, mut taken, mut parents) = (Vec::new(), Vec::new(), Vec::new());
    for rel in filing::files_under(root, place)
        .iter()
        .filter(|r| r.contains('/'))
    {
        let from = format!("{place}/{rel}");
        let text = fs::read_to_string(root.join(&from)).map_err(|e| format!("{from}: {e}"))?;
        let fields = header::read(&text).fields;
        let id = header::get(&fields, "id");
        let family = if task { Family::Task } else { Family::Question };
        parents.push(header::get(&fields, "parent"));
        let Some(parsed) = ids.parse(&id).filter(|p| p.family == family) else {
            continue;
        };
        if !parsed.old {
            taken.push(parsed.n);
            continue;
        }
        let date = header::get(&fields, if task { "opened" } else { "asked" });
        if date.len() != 10 {
            return Err(format!("{from}: no date in the header"));
        }
        old.push(Old {
            kind: header::get(&fields, "kind"),
            name: slug_of(&from),
            place: place.to_owned(),
            word: parsed.word,
            n: parsed.n,
            from,
            id,
            date,
            task,
        });
    }
    Ok((old, taken, parents))
}

fn numbered(mut old: Vec<Old>, mut taken: HashSet<u64>, first: &[String]) -> Vec<(Old, u64)> {
    let mut top = old
        .iter()
        .map(|o| o.n)
        .chain(taken.iter().copied())
        .max()
        .unwrap_or(0);
    let rank = |o: &Old| (o.n, first.iter().position(|l| *l == o.word));
    old.sort_by_key(rank);
    let mut out = Vec::new();
    for o in old {
        let n = if o.task && taken.contains(&o.n) {
            top += 1;
            top
        } else {
            o.n
        };
        taken.insert(n);
        out.push((o, n));
    }
    out
}

pub struct Wants<'a> {
    pub ids: &'a Ids,
    pub kinds: &'a [String],
    pub given: &'a HashMap<String, String>,
}

fn kind_of(o: &Old, wants: &Wants) -> Result<String, String> {
    if !o.task {
        return Ok("question".to_owned());
    }
    let kind = match wants.given.get(&o.id) {
        Some(k) => k.clone(),
        None if o.kind.is_empty() => default_kind(&o.word).to_owned(),
        None => o.kind.clone(),
    };
    if wants.kinds.contains(&kind) {
        return Ok(kind);
    }
    let all = wants.kinds.join(", ");
    Err(format!("{}: no kind {kind}; the kinds are {all}", o.id))
}

fn made(o: Old, n: u64, wants: &Wants) -> Result<Move, String> {
    let kind = kind_of(&o, wants)?;
    let new = format!("{kind}-{n}");
    Ok(Move {
        to: String::new(),
        name: format!("{new}-{}", o.name),
        old: o.id,
        from: o.from,
        date: o.date,
        place: o.place,
        task: o.task,
        kind,
        new,
    })
}

pub fn plan(root: &Path, settings: &Settings, wants: &Wants) -> Result<Vec<Move>, String> {
    let places = &settings.places;
    let (mut tasks, taken, parents) = read_old(root, wants.ids, bare(&places.tasks), true)?;
    let (questions, _, _) = read_old(root, wants.ids, bare(&places.questions), false)?;
    for t in tasks
        .iter_mut()
        .filter(|t| t.kind.is_empty() && parents.contains(&t.id))
    {
        "goal".clone_into(&mut t.kind);
    }
    if let Some(id) = wants
        .given
        .keys()
        .find(|id| !tasks.iter().any(|t| &t.id == *id))
    {
        return Err(format!("--map names {id}, which is no task to move"));
    }
    let first: Vec<String> = settings
        .tasks
        .milestones
        .iter()
        .map(|m| m.prefix.clone())
        .collect();
    let all = numbered(tasks, taken.into_iter().collect(), &first)
        .into_iter()
        .chain(numbered(questions, HashSet::new(), &first));
    let mut moves = all
        .map(|(o, n)| made(o, n, wants))
        .collect::<Result<Vec<Move>, String>>()?;
    moves.extend(super::requirements::unfiled(
        root,
        bare(&places.requirements),
    )?);
    moves.extend(super::adrs::unfiled(root, bare(&places.adrs))?);
    moves.sort_by(|a, b| (&a.date, &a.old).cmp(&(&b.date, &b.old)));
    Ok(moves)
}
