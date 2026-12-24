use super::flags;
use super::task::close;
use crate::branch::{Ctx, records};
use crate::messages;
use std::collections::HashSet;

const FLAGS: [(&str, bool); 8] = [
    ("kind", true),
    ("for", true),
    ("from", true),
    ("parent", true),
    ("blocked-by", true),
    ("claim", false),
    ("done", true),
    ("body", false),
];

pub fn led_by(ctx: &Ctx, flags: &[&str]) -> Result<Vec<String>, String> {
    let mut ids = flags::all(flags, "from");
    let mut seen = HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    for id in &ids {
        if messages::split(id).is_some() {
            super::request::locate(ctx, id)?;
        } else if records::find_task(ctx, id)?.kind != "retro" {
            return Err(format!(
                "{id} is not a retro task; --from takes an owner's message ID or a retro task's ID"
            ));
        }
    }
    Ok(ids)
}

pub struct Given<'a> {
    pub body: &'a str,
    pub date: &'a str,
}

impl Given<'_> {
    pub fn brief(&self) -> Option<String> {
        let words = self.body.trim();
        (!words.is_empty()).then(|| format!("{words}\n"))
    }
}

pub fn check(flags: &[&str]) -> Result<(), String> {
    flags::check(flags, &FLAGS)?;
    if flags.contains(&"--claim") && flags.contains(&"--done") {
        return Err("a task is claimed to be built, or done now: not both".into());
    }
    Ok(())
}

pub fn then(ctx: &Ctx, id: &str, flags: &[&str], given: &Given) -> Result<&'static str, String> {
    if let Some(result) = flags::one(flags, "done") {
        close(ctx, id, &result, given.date)?;
        return Ok(" and done");
    }
    if flags.contains(&"--claim") {
        records::claim(ctx, &records::find_task(ctx, id)?)?;
        return Ok(" and claimed");
    }
    Ok("")
}

pub fn note(briefed: bool, also: &str) -> String {
    if briefed || !also.is_empty() {
        return String::new();
    }
    "; write what it needs and where the result goes".into()
}
