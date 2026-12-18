mod adr;
mod answers;
mod fallback;
mod flags;
mod flush;
mod header;
mod hook;
mod inbox;
mod notice;
mod question;
mod repeat;
mod request;
pub mod requirement;
mod result;
mod said;
mod session;
mod staged;
mod stdin;
pub mod task;
mod text;

use crate::branch::git;
use crate::branch::lock::Lock;
use crate::branch::{Ctx, records};

pub use flags::check_all as check_flags;
pub use text::today;

const USAGE: &str = "usage: adr \"<title>\" | ask \"<title>\" < body | answer Q-n <message ID, such as R-20261130-4> \"<the answer>\" \"<where it went>\" | request < the owner's words | task <milestone> \"<title>\" [--for RQ-<n>] [--group <name>] [--blocked-by <task ID>]... | done <task ID> \"<the result in one line>\" | session <slug> \"<title>\" | want \"<what the product must do>\" <message ID> [--area <area>] | change RQ-<n> <message ID> \"<the change>\" | drop RQ-<n> <message ID> \"<why>\"";

pub struct Written {
    pub path: String,
    pub message: String,
    pub note: String,
}

pub(super) struct Call<'a> {
    pub(super) command: &'a str,
    pub(super) args: Vec<&'a str>,
    pub(super) body: String,
    pub(super) date: String,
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
        "ask" => question::add(ctx, a[0], &call.body, date),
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
        "want" | "change" | "drop" => said::said(ctx, call),
        "done" => task::close(ctx, a[0], a[1], date),
        _ => session::add(ctx, a[0], a[1], date),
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
    let args: Vec<&str> = ["status", "--porcelain", "--untracked-files=all", "--"]
        .into_iter()
        .chain(tail())
        .collect();
    match git::run(&ctx.root, &args) {
        Ok(left) if left.is_empty() => format!("{why}; rolled back"),
        Ok(left) => format!(
            "{why}; rolling back failed, still changed: {}",
            left.replace('\n', ", ")
        ),
        Err(e) => format!("{why}; rolling back could not be checked: {e}"),
    }
}

fn execute(command: &str, args: &[String]) -> Result<String, String> {
    let need = needs(command).ok_or(USAGE)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if args.len() < need || args[..need].iter().any(|a| a.is_empty()) {
        return Err(USAGE.into());
    }
    flags::refuse(command, &args)?;
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    if !args.contains(&"--flush") {
        crate::branch::records::has_commit(&here)?;
    }
    if command == "request" {
        return request::command(&args, &here);
    }
    let body = if command == "ask" {
        let body = stdin::piped(stdin::ASK_USAGE)?;
        question::check_body(&body)?;
        body
    } else {
        String::new()
    };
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
            body,
            date,
        },
    )
}

pub fn fallback_notice(cwd: &std::path::Path) -> Option<String> {
    notice::notice(cwd)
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
    if command == "capture-answers" {
        answers::run();
        return Some(0);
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
