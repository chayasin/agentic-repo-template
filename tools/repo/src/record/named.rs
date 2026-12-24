use super::{question, requirement};
use crate::branch::{Ctx, records};
use crate::messages;

struct At<'a> {
    command: &'a str,
    at: usize,
    last: &'a str,
}

fn requirement_id(ctx: &Ctx, id: &str) -> String {
    requirement::find(ctx, id).map_or_else(|_| id.to_owned(), |found| found.id())
}

fn heading_id(ctx: &Ctx, id: &str) -> String {
    match super::request::locate(ctx, id) {
        Ok((_, heading)) => heading.split(" · ").next().unwrap_or(id).to_owned(),
        Err(_) => id.to_owned(),
    }
}

fn one(ctx: &Ctx, place: &At, arg: &str) -> Result<String, String> {
    match (place.command, place.at, place.last) {
        _ if arg.starts_with("--") => Ok(arg.to_owned()),
        ("done", 0, _) | ("parent", _, _) | ("task", _, "--parent" | "--blocked-by") => {
            records::task_id(ctx, arg)
        }
        ("task", _, "--from") if messages::split(arg).is_none() => records::task_id(ctx, arg),
        ("task", _, "--from") => Ok(heading_id(ctx, arg)),
        ("answer", 0, _) => question::stored_id(ctx, arg),
        ("answer" | "want" | "change" | "drop", 1, _) => Ok(heading_id(ctx, arg)),
        ("change" | "drop", 0, _) | ("task", _, "--for") => Ok(requirement_id(ctx, arg)),
        _ => Ok(arg.to_owned()),
    }
}

pub fn args(ctx: &Ctx, command: &str, args: &[&str]) -> Result<Vec<String>, String> {
    let mut last = "";
    let mut out = Vec::new();
    for (at, arg) in args.iter().enumerate() {
        out.push(one(ctx, &At { command, at, last }, arg)?);
        last = arg;
    }
    Ok(out)
}
