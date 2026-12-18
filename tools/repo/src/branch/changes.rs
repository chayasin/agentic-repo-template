use super::diffparse::{Hunk, Span, Spot, covers, parse};
use super::{Ctx, git};
use std::collections::HashMap;

struct Main {
    files: HashMap<String, Vec<(Span, Span)>>,
}

impl Main {
    fn linked(&self, file: &str, old: Spot, new: Spot) -> bool {
        self.files.get(file).is_some_and(|hunks| {
            hunks
                .iter()
                .any(|(o, n)| covers(*o, old) && covers(*n, new))
        })
    }

    fn near(&self, file: &str, old: (Option<&String>, Spot), new: (Option<&String>, Spot)) -> bool {
        old.0 == new.0 || self.linked(file, old.1, new.1)
    }

    fn same_hunk(&self, file: &str, old: &Hunk, new: &Hunk) -> bool {
        let (old_before, old_after) = old.spots();
        let (new_before, new_after) = new.spots();
        old.changes == new.changes
            && old.context == new.context
            && self.near(
                file,
                (old.before.as_ref(), old_before),
                (new.before.as_ref(), new_before),
            )
            && self.near(
                file,
                (old.after.as_ref(), old_after),
                (new.after.as_ref(), new_after),
            )
    }
}

fn diff(ctx: &Ctx, range: [&str; 3], excluded: &[String]) -> Option<String> {
    let mut args = vec!["diff", "--no-renames", "--no-ext-diff"];
    args.extend(range);
    args.extend(["--", "."]);
    args.extend(excluded.iter().map(String::as_str));
    git::run(&ctx.root, &args).ok()
}

fn main_hunks(ctx: &Ctx, from: &str, to: &str) -> Option<Main> {
    let files = parse(&diff(ctx, ["-U0", from, to], &[])?);
    Some(Main {
        files: files
            .into_iter()
            .map(|f| {
                let spans = f.hunks.iter().map(|h| (h.old, h.new)).collect();
                (f.head[0].clone(), spans)
            })
            .collect(),
    })
}

pub struct Changes<'a> {
    pub ctx: &'a Ctx,
    pub excluded: Vec<String>,
}

impl Changes<'_> {
    pub fn same(&self, old: (&str, &str), new: (&str, &str)) -> bool {
        let read = |(base, tip): (&str, &str)| {
            diff(self.ctx, ["-U1", base, tip], &self.excluded).map(|d| parse(&d))
        };
        let (Some(old_files), Some(new_files), Some(main)) =
            (read(old), read(new), main_hunks(self.ctx, old.0, new.0))
        else {
            return false;
        };
        !old_files.is_empty()
            && old_files.len() == new_files.len()
            && old_files.iter().zip(&new_files).all(|(o, n)| {
                !o.binary
                    && !n.binary
                    && o.head == n.head
                    && o.hunks.len() == n.hunks.len()
                    && o.hunks
                        .iter()
                        .zip(&n.hunks)
                        .all(|(a, b)| main.same_hunk(&o.head[0], a, b))
            })
    }
}
