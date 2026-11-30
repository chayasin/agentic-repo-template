use super::{Ctx, Group, bare};
use crate::settings::SETTINGS_PATH;
use crate::walk::Entry;
use rusqlite::{OptionalExtension, params};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

type Stat = (String, u64);

pub fn hash_of(text: &str) -> u64 {
    xxhash_rust::xxh3::xxh3_64(text.as_bytes())
}

fn binary() -> &'static (i64, i64) {
    static STAT: OnceLock<(i64, i64)> = OnceLock::new();
    STAT.get_or_init(|| {
        let meta = std::env::current_exe().and_then(std::fs::metadata);
        meta.ok()
            .and_then(|m| {
                let nanos = m
                    .modified()
                    .ok()?
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?;
                Some((
                    i64::try_from(nanos.as_nanos()).ok()?,
                    i64::try_from(m.len()).ok()?,
                ))
            })
            .unwrap_or_default()
    })
}

fn under<'a>(ctx: &'a Ctx, prefix: &str) -> impl Iterator<Item = &'a Entry> {
    let files = &ctx.repo.tree.files;
    let from = files.partition_point(|e| e.path.as_str() < prefix);
    let folder = format!("{prefix}/");
    files[from..]
        .iter()
        .take_while(move |e| e.path == prefix || e.path.starts_with(&folder))
}

fn results(ctx: &Ctx, hasher: &mut DefaultHasher) -> rusqlite::Result<()> {
    let mut statement = ctx
        .repo
        .db
        .prepare_cached("SELECT DISTINCT value FROM fields WHERE key = 'result' ORDER BY value")?;
    let rows = statement.query_map([], |r| r.get::<_, String>(0))?;
    for value in rows {
        let value = value?;
        let path = bare(&value);
        (&value, ctx.has(path), ctx.repo.folders.contains(path)).hash(hasher);
    }
    Ok(())
}

pub fn input(ctx: &Ctx, group: &Group, own: &HashSet<&str>) -> rusqlite::Result<String> {
    let mut hasher = DefaultHasher::new();
    (group.name, binary()).hash(&mut hasher);
    let mut watched: Vec<&str> = group.watch.iter().map(String::as_str).collect();
    watched.push(SETTINGS_PATH);
    for prefix in watched {
        for e in under(ctx, prefix).filter(|e| !own.contains(e.path.as_str())) {
            (&e.path, e.mtime, e.size).hash(&mut hasher);
        }
    }
    if group.results {
        results(ctx, &mut hasher)?;
    }
    Ok(format!("{:016x}", hasher.finish()))
}

fn parse(text: &str) -> Vec<Stat> {
    text.lines()
        .filter_map(|line| {
            let mut part = line.split('\t');
            let path = part.next()?.to_owned();
            Some((path, part.next()?.parse().ok()?))
        })
        .collect()
}

pub fn fresh(ctx: &Ctx, group: &Group) -> rusqlite::Result<Option<Vec<String>>> {
    let row = ctx
        .repo
        .db
        .query_row(
            "SELECT input, files FROM lists_seen WHERE grp = ?1",
            [group.name],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((seen, files)) = row else {
        return Ok(None);
    };
    let stats = parse(&files);
    let kept = stats.iter().all(|(p, h)| hash_of(&ctx.read(p)) == *h);
    if !kept {
        return Ok(None);
    }
    let own: HashSet<&str> = stats.iter().map(|(p, _)| p.as_str()).collect();
    if input(ctx, group, &own)? != seen {
        return Ok(None);
    }
    Ok(Some(stats.into_iter().map(|(p, _)| p).collect()))
}

pub fn save(ctx: &Ctx, group: &Group, input: &str, stats: &[Stat]) -> rusqlite::Result<()> {
    let files: String = stats.iter().map(|(p, h)| format!("{p}\t{h}\n")).collect();
    ctx.repo.db.execute(
        "INSERT OR REPLACE INTO lists_seen (grp, input, files) VALUES (?1, ?2, ?3)",
        params![group.name, input, files],
    )?;
    Ok(())
}
