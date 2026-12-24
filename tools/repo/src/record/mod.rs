mod adr;
mod answers;
mod fallback;
mod flags;
mod flush;
pub mod goals;
pub mod header;
mod hook;
mod inbox;
mod named;
mod notice;
mod opened;
mod parent;
mod question;
mod repeat;
mod request;
pub mod requirement;
mod result;
mod rollback;
mod said;
mod session;
mod staged;
mod stdin;
pub mod task;
mod taskid;
mod text;
mod tracking;

use crate::branch::git;
use crate::branch::lock::Lock;
use crate::branch::{Ctx, records};

pub use flags::check_all as check_flags;
pub use inbox::machine_made;
pub use rollback::rolled_back;
pub use text::{date_of, now_utc, today};

const USAGE: &str = "usage: adr \"<title>\" --topic <topic> | ask \"<title>\" < body | answer question-n <message ID, such as msg-20261130-4> \"<the answer>\" \"<where it went>\" | request < the owner's words | task <milestone> \"<title>\" [--kind <kind>] [--for req-<n>] [--from <message or retro ID>]... [--parent <goal ID>] [--blocked-by <task ID>]... [--body < what it needs] [--claim | --done \"<result>\"] | parent <goal ID> <task ID>... | done <task ID> \"<the result in one line>\" | session <slug> \"<title>\" | want \"<what the product must do>\" <message ID> [--area <area>] | change req-<n> <message ID> \"<the change>\" | drop req-<n> <message ID> \"<why>\"";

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
        "task" | "done" | "session" | "want" | "parent" => Some(2),
        "migrate-tracking" => Some(0),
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
        "task" => task::add(
            ctx,
            a,
            &opened::Given {
                body: &call.body,
                date,
            },
        ),
        "want" | "change" | "drop" => said::said(ctx, call),
        "done" => task::close(ctx, a[0], a[1], date),
        "parent" => parent::set(ctx, a[0], &a[1..]),
        "migrate-tracking" => tracking::migrate(ctx, date),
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

fn body_of(command: &str, args: &[&str]) -> Result<String, String> {
    if command == "ask" {
        let body = stdin::piped(stdin::ASK_USAGE)?;
        question::check_body(&body)?;
        return Ok(body);
    }
    if command == "task" && args.contains(&"--body") {
        return stdin::piped(stdin::TASK_USAGE);
    }
    Ok(String::new())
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
    let body = body_of(command, &args)?;
    flush::quietly(&here);
    let ctx = Ctx::open(&here)?;
    let date = text::today();
    if command == "adr" {
        if git::current_branch(&ctx.root) == ctx.settings.branches.main {
            return Err("an ADR is a doc: make it on a branch, `just start <ID>`".into());
        }
        let topic = flags::one(&args, "topic");
        let path = adr::add(&ctx, args[0], topic.as_deref(), &date)?;
        crate::lists::rewrite(&ctx.root, crate::lists::bare(&ctx.settings.places.adrs))?;
        return Ok(format!("wrote {path}"));
    }
    let named = named::args(&ctx, command, &args)?;
    recorded(
        &ctx,
        &Call {
            command,
            args: named.iter().map(String::as_str).collect(),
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
        return Some(staged::run(args));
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
