use super::super::{Repo, git};
use super::plain::agent_or_system;
use crate::lists::bare;
use crate::messages::{self, Heading};

const NONE: &str =
    "the commit needs an Owner-Approved: line naming the owner's message, such as msg-20261219-4";

pub fn ids_in(message: &str) -> Vec<String> {
    message
        .lines()
        .filter_map(|line| line.strip_prefix("Owner-Approved:"))
        .flat_map(|rest| rest.split(|c: char| c.is_whitespace() || c == ','))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn found_on_main(repo: &Repo, id: &str, date: &str) -> Option<(Heading, String)> {
    let main = &repo.settings.branches.main;
    let place = bare(&repo.settings.places.requests);
    let files = git::out(&["ls-tree", "-r", "--name-only", main, "--", place])?;
    let want = messages::split(id);
    files
        .lines()
        .filter(|f| f.rsplit('/').next().is_some_and(|n| n.starts_with(date)))
        .filter_map(|f| git::show(main, f))
        .find_map(|text| {
            let found = messages::headings(&text)
                .into_iter()
                .find(|h| messages::split(&h.id) == want)?;
            let words = messages::fenced(&text, &found).unwrap_or_default();
            Some((found, words))
        })
}

fn verify(repo: &Repo, id: &str, now: &str) -> Result<(), String> {
    let Some((day, _)) = messages::split(id) else {
        return Err(format!(
            "Owner-Approved: {id} is not a message ID, such as msg-20261219-4"
        ));
    };
    let date = format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..]);
    let main = &repo.settings.branches.main;
    let Some((heading, words)) = found_on_main(repo, id, &date) else {
        return Err(format!(
            "Owner-Approved: {id} is not a recorded message on {main}"
        ));
    };
    if !heading.hook {
        return Err(format!(
            "Owner-Approved: {id} was recorded by hand, not captured by the hook; the owner sends a new message"
        ));
    }
    if agent_or_system(&words) {
        return Err(format!(
            "Owner-Approved: {id} is an agent's or system text, or has no words of the owner's; the owner sends the approval again as a plain message"
        ));
    }
    let at = format!("{date}T{}", heading.time);
    if at.as_str() > now.get(..16).unwrap_or(now) {
        return Err(format!("Owner-Approved: {id} is dated after the commit"));
    }
    Ok(())
}

pub fn approved(repo: &Repo, message: &str) -> Result<(), String> {
    let ids = ids_in(message);
    if ids.is_empty() {
        return Err(NONE.to_owned());
    }
    if git::out(&["rev-parse", "--verify", "--quiet", "HEAD"]).is_none() {
        return Ok(());
    }
    let now = crate::record::now_utc();
    ids.iter().try_for_each(|id| verify(repo, id, &now))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_owner_approved_line_gives_its_ids() {
        let message =
            "x\n\nOwner-Approved: msg-20261219-4\nOwner-Approved: msg-20261219-5, R-20261218-3\n";
        assert_eq!(
            ids_in(message),
            ["msg-20261219-4", "msg-20261219-5", "R-20261218-3"]
        );
        assert!(ids_in("x\nOwner-Approved:\n").is_empty());
    }
}
