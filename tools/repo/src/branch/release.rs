use super::version::Version;
use super::{Ctx, git, just_check};
use regex::Regex;
use std::path::Path;

pub fn versions(root: &Path) -> Vec<Version> {
    let mut all: Vec<Version> = git::text(root, &["tag", "--list", "v*"])
        .lines()
        .filter_map(Version::parse)
        .collect();
    all.sort();
    all
}

pub fn latest_of_line(root: &Path, line: &str) -> Option<Version> {
    versions(root)
        .into_iter()
        .rfind(|v| v.line() == line && v.rc.is_none())
}

fn branch_for(ctx: &Ctx, v: &Version) -> String {
    if v.patch == 0 {
        ctx.settings.branches.main.clone()
    } else {
        format!("release/{}", v.line())
    }
}

fn refuse_order(root: &Path, v: &Version) -> Result<(), String> {
    let all = versions(root);
    if all.contains(v) {
        return Err(format!("{} exists already", v.tag()));
    }
    let same: Vec<&Version> = all.iter().filter(|o| o.line() == v.line()).collect();
    if let Some(last) = same.last().filter(|last| ***last > *v) {
        return Err(format!(
            "{} comes before {}, released already",
            v.tag(),
            last.tag()
        ));
    }
    if v.patch > 0 && !same.iter().any(|o| o.patch == 0 && o.rc.is_none()) {
        return Err(format!("a patch needs v{}.0 first", v.line()));
    }
    Ok(())
}

fn promoted(root: &Path, v: &Version) -> Result<String, String> {
    if v.rc.is_some() {
        return Ok("HEAD".into());
    }
    let last = versions(root)
        .into_iter()
        .rfind(|o| o.rc.is_some() && o.line() == v.line() && o.patch == v.patch);
    let Some(last) = last else {
        let first = Version { rc: Some(1), ..*v };
        return Err(format!(
            "{} promotes a release candidate tried on uat; tag {} first",
            v.tag(),
            first.tag()
        ));
    };
    git::run(root, &["rev-parse", &format!("{}^{{commit}}", last.tag())])
}

fn notes(root: &Path, target: &str) -> Vec<String> {
    let finals = ["--match", "v*", "--exclude", "*-rc.*"];
    let mut args = vec!["describe", "--tags", "--abbrev=0"];
    args.extend(finals);
    args.push(target);
    let previous = git::run(root, &args).ok();
    let range = previous.map_or(target.to_owned(), |p| format!("{p}..{target}"));
    let task = Regex::new(r"^[A-Z]-[0-9]+ ").expect("pattern");
    git::text(root, &["log", "--format=%s", &range])
        .lines()
        .filter(|s| task.is_match(s))
        .map(str::to_owned)
        .collect()
}

pub fn release(ctx: &Ctx, text: &str) -> Result<(String, usize), String> {
    let root = &ctx.root;
    let v = Version::parse(text)
        .ok_or_else(|| format!("{text} is not a version: X.Y.Z, or X.Y.Z-rc.N for uat"))?;
    let branch = branch_for(ctx, &v);
    if git::current_branch(root) != branch {
        return Err(format!("{} is tagged on {branch}", v.tag()));
    }
    if !git::is_clean(root) {
        return Err("the checkout has uncommitted changes".into());
    }
    refuse_order(root, &v)?;
    let target = promoted(root, &v)?;
    if target == "HEAD" {
        just_check(root)
            .map_err(|out| format!("just check fails; a release starts green\n{out}"))?;
    }
    let notes = notes(root, &target);
    let list: Vec<String> = notes.iter().map(|n| format!("- {n}")).collect();
    let body = if list.is_empty() {
        "- no task landed".into()
    } else {
        list.join("\n")
    };
    let message = format!("{}\n\n{body}", v.tag());
    git::run(root, &["tag", "-a", &v.tag(), "-m", &message, &target])?;
    Ok((v.tag(), notes.len()))
}
