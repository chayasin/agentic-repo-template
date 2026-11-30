mod abandon;
pub mod git;
mod land;
pub mod lock;
pub mod names;
pub mod records;
mod release;
mod report;
mod review;
mod start;
mod version;

use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Ctx {
    pub root: PathBuf,
    pub settings: Settings,
}

impl Ctx {
    pub fn open(root: &Path) -> Result<Ctx, String> {
        Ok(Ctx {
            root: root.to_path_buf(),
            settings: Settings::read(root)?,
        })
    }
}

pub fn just_check(cwd: &Path) -> bool {
    Command::new("just")
        .arg("check")
        .current_dir(cwd)
        .status()
        .is_ok_and(|s| s.success())
}

const USAGE: &str = "abandon <task ID> | start <task ID> [feature|fix|docs|chore] | hotfix <task ID> <X.Y> | review <task ID> approve|changes \"<notes>\" | land <task ID> \"<the result in one line>\" | release <X.Y.Z | X.Y.Z-rc.N> | branches";

fn arg(args: &[String], at: usize) -> Result<&str, String> {
    args.get(at)
        .map(String::as_str)
        .ok_or_else(|| format!("usage: {USAGE}"))
}

fn started(s: &start::Started) -> String {
    format!(
        "{} from {}, in {}\nnext: work in {}; when built, a reviewer runs just review <ID> approve, then just land <ID> \"<result>\"",
        s.branch,
        s.from,
        s.worktree.display(),
        s.worktree.display()
    )
}

fn branches(ctx: &Ctx) -> Result<String, String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let lines: Vec<String> = report::report(ctx, now)?
        .iter()
        .map(|r| {
            let task = if r.task.is_empty() {
                String::new()
            } else {
                format!(" {}", r.task)
            };
            let flags = if r.flags.is_empty() {
                String::new()
            } else {
                format!("  ! {}", r.flags.join("; "))
            };
            format!("{:<48} {}{task}, {} d{flags}", r.name, r.kind, r.age_days)
        })
        .collect();
    Ok(lines.join("\n"))
}

fn landed(l: &land::Landed) -> String {
    let picked = l
        .picked
        .as_ref()
        .map_or(String::new(), |p| format!(", picked onto main as {p}"));
    format!("{} landed on {} as {}{picked}", l.branch, l.onto, l.commit)
}

fn execute(command: &str, args: &[String]) -> Result<String, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    match command {
        "start" => {
            let kind = args
                .get(1)
                .filter(|k| !k.is_empty())
                .map_or("feature", String::as_str);
            start::start(&Ctx::open(&here)?, arg(args, 0)?, kind).map(|s| started(&s))
        }
        "hotfix" => {
            start::hotfix(&Ctx::open(&here)?, arg(args, 0)?, arg(args, 1)?).map(|s| started(&s))
        }
        "land" => land::land(
            &Ctx::open(&git::main_tree(&here))?,
            arg(args, 0)?,
            arg(args, 1)?,
        )
        .map(|l| landed(&l)),
        "review" => review::review(
            &Ctx::open(&git::main_tree(&here))?,
            arg(args, 0)?,
            arg(args, 1)?,
            args.get(2).map_or("", String::as_str),
        ),
        "abandon" => abandon::abandon(&Ctx::open(&git::main_tree(&here))?, arg(args, 0)?),
        "release" => release::release(&Ctx::open(&here)?, arg(args, 0)?)
            .map(|(tag, n)| format!("tagged {tag}, {n} task(s); push it when the owner asks")),
        _ => branches(&Ctx::open(&here)?),
    }
}

pub fn dispatch(command: &str, args: &[String]) -> Option<i32> {
    if ![
        "start", "hotfix", "land", "review", "release", "branches", "abandon",
    ]
    .contains(&command)
    {
        return None;
    }
    if ["start", "hotfix", "land", "abandon"].contains(&command) {
        crate::record::flush_here();
    }
    Some(match execute(command, args) {
        Ok(text) => {
            println!("{text}");
            0
        }
        Err(message) => {
            eprintln!("{message}");
            1
        }
    })
}
