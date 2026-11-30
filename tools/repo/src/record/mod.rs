mod adr;
mod flags;
mod flush;
mod header;
mod hook;
mod inbox;
mod question;
mod request;
pub mod requirement;
mod session;
mod staged;
mod stdin;
pub mod task;
mod text;

use crate::branch::git;
use crate::branch::lock::Lock;
use crate::branch::{Ctx, records};

pub use text::today;

const USAGE: &str = "usage: adr \"<title>\" | ask \"<title>\" | answer Q-n <message ID, such as R-20261130-4> \"<the answer>\" \"<where it went>\" | request < the owner's words | task <milestone> \"<title>\" [--for RQ-<n>] | done <task ID> \"<the result in one line>\" | session <slug> \"<title>\" | want \"<what the product must do>\" <message ID> [--area <area>] | change RQ-<n> <message ID> \"<the change>\" | drop RQ-<n> <message ID> \"<why>\"";

pub struct Written {
    pub path: String,
    pub message: String,
    pub note: String,
}

struct Call<'a> {
    command: &'a str,
    args: Vec<&'a str>,
    date: String,
}

fn needs(command: &str) -> Option<usize> {
    match command {
        "adr" | "ask" => Some(1),
        "request" => Some(0),
        "task" | "done" | "session" | "want" => Some(2),
        "change" | "drop" => Some(3),
        "answer" => Some(4),
        _ => None,
    }
}

fn make(ctx: &Ctx, call: &Call) -> Result<Written, String> {
    let a = &call.args;
    let date = call.date.as_str();
    match call.command {
        "ask" => question::add(ctx, a[0], date),
        "answer" => question::answer(
            ctx,
            &question::Given {
                id: a[0],
                request: a[1],
                answer: a[2],
                went_to: a[3],
                date,
            },
        ),
        "task" => task::add(ctx, a[0], a[1], &a[2..]),
        "want" | "change" | "drop" => said(ctx, call),
        "done" => task::close(ctx, a[0], a[1], date),
        _ => session::add(ctx, a[0], a[1], date),
    }
}

fn said(ctx: &Ctx, call: &Call) -> Result<Written, String> {
    let a = &call.args;
    let date = call.date.as_str();
    if call.command == "want" {
        let area = flags::one(&a[2..], "area").unwrap_or_else(|| "general".into());
        let said = requirement::Said {
            request: a[1],
            words: a[0],
            date,
        };
        return requirement::want(ctx, &area, &said);
    }
    let said = requirement::Said {
        request: a[1],
        words: a[2],
        date,
    };
    match call.command {
        "change" => requirement::change(ctx, a[0], &said),
        _ => requirement::drop_it(ctx, a[0], &said),
    }
}

fn recorded(ctx: &Ctx, call: &Call) -> Result<String, String> {
    let _lock = Lock::acquire(&ctx.root)?;
    records::on_clean_main(ctx)?;
    let done = write_and_commit(ctx, call);
    match done {
        Ok(text) => Ok(text),
        Err(why) => Err(rolled_back(ctx, &why)),
    }
}

fn write_and_commit(ctx: &Ctx, call: &Call) -> Result<String, String> {
    let written = make(ctx, call)?;
    crate::lists::rewrite(&ctx.root, "")?;
    records::commit(ctx, &format!("records: {}", written.message))?;
    Ok(format!("wrote {}{}", written.path, written.note))
}

pub fn rolled_back(ctx: &Ctx, why: &str) -> String {
    let paths = records::record_paths(ctx);
    let tail = || paths.iter().map(String::as_str);
    for head in [
        ["reset", "-q", "--"],
        ["checkout", "-q", "--"],
        ["clean", "-fdq", "--"],
    ] {
        let args: Vec<&str> = head.into_iter().chain(tail()).collect();
        let _ = git::run(&ctx.root, &args);
    }
    format!("{why}; rolled back")
}

fn execute(command: &str, args: &[String]) -> Result<String, String> {
    let need = needs(command).ok_or(USAGE)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if args.len() < need || args[..need].iter().any(|a| a.is_empty()) {
        return Err(USAGE.into());
    }
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    if !args.contains(&"--flush") {
        crate::branch::records::has_commit(&here)?;
    }
    if command == "request" {
        return request::command(&args, &here);
    }
    flush::quietly(&here);
    let ctx = Ctx::open(&here)?;
    let date = text::today();
    if command == "adr" {
        if git::current_branch(&ctx.root) == ctx.settings.branches.main {
            return Err("an ADR is a doc: make it on a branch, `just start <ID> docs`".into());
        }
        let path = adr::add(&ctx, args[0], &date)?;
        crate::lists::rewrite(&ctx.root, crate::lists::bare(&ctx.settings.places.adrs))?;
        return Ok(format!("wrote {path}"));
    }
    recorded(
        &ctx,
        &Call {
            command,
            args,
            date,
        },
    )
}

pub fn fallback_notice(cwd: &std::path::Path) -> Option<String> {
    inbox::fallback_notice(cwd)
}

pub fn flush_here() {
    if let Ok(here) = std::env::current_dir() {
        flush::quietly(&here);
    }
}

pub fn dispatch(command: &str, args: &[String]) -> Option<i32> {
    if command == "tool-untouched" {
        return Some(staged::run());
    }
    if command == "capture" {
        inbox::run();
        return Some(0);
    }
    needs(command)?;
    Some(match execute(command, args) {
        Ok(text) => {
            if !text.is_empty() {
                println!("{text}");
            }
            0
        }
        Err(message) => {
            eprintln!("{message}");
            1
        }
    })
}
