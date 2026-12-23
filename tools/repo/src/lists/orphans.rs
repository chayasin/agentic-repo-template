use super::{Ctx, history, text};

fn page_of(stem: &str, name: &str) -> bool {
    let rest = name.strip_prefix(stem).and_then(|r| r.strip_prefix('-'));
    rest.and_then(|r| r.strip_suffix(".md")).is_some_and(|r| {
        !r.is_empty()
            && r.split('-').all(|p| {
                !p.is_empty()
                    && p.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            })
    })
}

fn split(ctx: &Ctx, path: &str) -> bool {
    path.strip_prefix(&format!("{}/", ctx.place(|p| &p.adrs)))
        .is_some_and(crate::filing::adr::is_split_page)
}

pub fn orphans(ctx: &Ctx, paths: &[String]) -> Vec<String> {
    let kept: std::collections::HashSet<&str> = paths.iter().map(String::as_str).collect();
    let done = format!("{}/done/", ctx.place(|p| &p.tasks));
    let answered = format!("{}/", ctx.place(|p| &p.questions));
    let places = ctx.place(|p| &p.requirements);
    let readmes = paths
        .iter()
        .filter_map(|p| p.strip_suffix("/README.md"))
        .filter(|d| d.starts_with(places))
        .map(|d| (d, "rq".to_owned()));
    let mut stems: Vec<(&str, String)> = paths
        .iter()
        .filter_map(|p| p.rsplit_once('/'))
        .filter(|(d, f)| {
            *f != "README.md"
                && (d.starts_with(ctx.place(|p| &p.tasks))
                    || d.starts_with(ctx.place(|p| &p.questions))
                    || d.starts_with(ctx.place(|p| &p.requirements)))
        })
        .map(|(d, f)| (d, f.trim_end_matches(".md").to_owned()))
        .collect();
    stems.extend(readmes);
    let mut gone: Vec<String> = ctx
        .repo
        .files
        .iter()
        .filter(|f| !kept.contains(**f) && f.ends_with(".md"))
        .filter(|f| {
            let (dir, name) = f.rsplit_once('/').unwrap_or(("", f));
            let in_done = f.starts_with(&done);
            let month = f.starts_with(&answered)
                && !dir[answered.len() - 1..].contains('/')
                && name.starts_with("answered-");
            let paged = stems.iter().any(|(d, s)| *d == dir && page_of(s, name));
            in_done || month || paged || split(ctx, f) || **f == history::index(ctx)
        })
        .filter(|f| text::is_generated(&ctx.read(f)))
        .map(|f| (*f).to_owned())
        .collect();
    gone.sort();
    gone
}
