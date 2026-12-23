use super::orphans::orphans;
use super::seen::{fresh, hash_of, input, save};
use super::{Ctx, Group, Lists, groups};
use std::collections::HashSet;

enum Outcome {
    Kept(Vec<String>),
    Made(Group, Lists, String),
}

fn outcomes(ctx: &Ctx) -> rusqlite::Result<Vec<Outcome>> {
    groups(ctx)
        .into_iter()
        .map(|group| {
            if let Some(paths) = fresh(ctx, &group)? {
                return Ok(Outcome::Kept(paths));
            }
            let lists = group.lists(ctx)?;
            let own: HashSet<&str> = lists.iter().map(|(p, _)| p.as_str()).collect();
            let seen = input(ctx, &group, &own)?;
            Ok(Outcome::Made(group, lists, seen))
        })
        .collect()
}

fn paths(all: &[Outcome]) -> Vec<String> {
    all.iter()
        .flat_map(|o| match o {
            Outcome::Kept(paths) => paths.clone(),
            Outcome::Made(_, lists, _) => lists.iter().map(|(p, _)| p.clone()).collect(),
        })
        .collect()
}

fn remember(ctx: &Ctx, group: &Group, lists: &Lists, seen: &str) -> rusqlite::Result<()> {
    let stats: Vec<_> = lists.iter().map(|(p, t)| (p.clone(), hash_of(t))).collect();
    save(ctx, group, seen, &stats)
}

pub fn stale(ctx: &Ctx) -> rusqlite::Result<Vec<String>> {
    let all = outcomes(ctx)?;
    let mut found = Vec::new();
    for outcome in &all {
        if let Outcome::Made(group, lists, seen) = outcome {
            let before = found.len();
            found.extend(
                lists
                    .iter()
                    .filter(|(path, text)| &ctx.read(path) != text)
                    .map(|(path, _)| path.clone()),
            );
            if found.len() == before {
                remember(ctx, group, lists, seen)?;
            }
        }
    }
    found.extend(orphans(ctx, &paths(&all)));
    Ok(found)
}

pub fn write(ctx: &Ctx, under: &str, left: &dyn Fn(&str) -> bool) -> rusqlite::Result<usize> {
    let all = outcomes(ctx)?;
    let io = |e: std::io::Error| rusqlite::Error::ToSqlConversionFailure(Box::new(e));
    let mut written = 0;
    for outcome in &all {
        let Outcome::Made(group, lists, seen) = outcome else {
            continue;
        };
        let mut whole = true;
        for (path, text) in lists {
            if left(path) {
                whole = false;
                continue;
            }
            if path.starts_with(under) && &ctx.read(path) != text {
                let full = ctx.root.join(path);
                std::fs::create_dir_all(full.parent().unwrap_or(ctx.root)).map_err(io)?;
                std::fs::write(full, text).map_err(io)?;
                written += 1;
            }
        }
        if under.is_empty() && whole {
            remember(ctx, group, lists, seen)?;
        }
    }
    for path in orphans(ctx, &paths(&all))
        .iter()
        .filter(|p| p.starts_with(under) && !left(p))
    {
        std::fs::remove_file(ctx.root.join(path)).map_err(io)?;
        let mut dir = ctx.root.join(path);
        while dir.pop() && std::fs::remove_dir(&dir).is_ok() {}
        written += 1;
    }
    Ok(written)
}
