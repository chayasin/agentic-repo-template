use super::Ctx;
use super::adrindex::{self, NOTE, Scope};
use super::calendar::{Entry, Spec, lists as calendar};
use super::records::{Rec, within};
use crate::filing::{self, adr};
use crate::ids::Ids;
use std::collections::BTreeSet;

pub struct Adr {
    pub file: String,
    pub n: u64,
    pub id: String,
    pub date: String,
    pub title: String,
    pub status: String,
    pub topic: String,
    pub summary: String,
    pub amends: Vec<String>,
    pub superseded_by: String,
}

fn adr(rec: &Rec, folder: &str) -> Option<Adr> {
    let file = rec.rel(folder).to_string();
    let n = adr::number(&file)?;
    let summary = rec.text("summary");
    Some(Adr {
        id: if rec.has("id") {
            rec.text("id")
        } else {
            adr::id(adr::word(&file), n)
        },
        title: if rec.has("#") {
            rec.text("#")
        } else {
            summary.clone()
        },
        date: rec.text("date"),
        status: rec.text("status"),
        topic: rec.text("topic"),
        amends: rec.array("amends"),
        superseded_by: rec.text("superseded_by"),
        summary,
        file,
        n,
    })
}

pub fn adrs(db: &rusqlite::Connection, folder: &str) -> rusqlite::Result<Vec<Adr>> {
    let mut all: Vec<Adr> = within(db, "adr", folder)?
        .iter()
        .filter_map(|r| adr(r, folder))
        .collect();
    all.sort_by(|a, b| (adr::word(&a.file), a.n).cmp(&(adr::word(&b.file), b.n)));
    Ok(all)
}

pub fn word_of(ids: &Ids, id: &str) -> String {
    ids.parse(id).map_or_else(
        || id.to_owned(),
        |i| adr::id(if i.old { "adr" } else { &i.word }, i.n),
    )
}

pub fn amenders(ids: &Ids, of: &Adr, all: &[Adr]) -> Vec<String> {
    all.iter()
        .filter(|o| o.status == "accepted")
        .filter(|o| o.amends.iter().any(|x| ids.same(x, &of.id)))
        .filter(|o| !ids.same(&o.id, &of.superseded_by))
        .map(|o| word_of(ids, &o.id))
        .collect()
}

fn dated(folder: &str, all: &[&Adr]) -> Vec<Entry> {
    all.iter()
        .filter(|a| !adr::is_flat(&a.file))
        .filter_map(|a| {
            let path = format!("{folder}/{}", a.file);
            Some(Entry {
                file: filing::filed_rel(folder, &a.date, &path)?,
                date: a.date.clone(),
                line: format!("{} ({})", a.summary, a.status),
                messages: None,
            })
        })
        .collect()
}

fn years(entries: &[Entry]) -> String {
    let found: BTreeSet<&str> = entries.iter().filter_map(|e| e.date.get(..4)).collect();
    let links: Vec<String> = found
        .iter()
        .map(|y| format!("[{y}]({y}/README.md)"))
        .collect();
    if links.is_empty() {
        String::new()
    } else {
        format!("By date: {}", links.join(", "))
    }
}

pub fn lists(ctx: &Ctx) -> rusqlite::Result<super::Lists> {
    let folder = ctx.place(|p| &p.adrs);
    let all = adrs(ctx.repo.db, folder)?;
    let ids = Ids::new(ctx.repo.settings, ctx.root);
    let (own, mine): (Vec<&Adr>, Vec<&Adr>) = all.iter().partition(|a| adr::is_own(&a.file));
    let entries = dated(folder, &mine);
    let template = format!(
        "The template's own decisions: [{0}/]({0}/README.md)",
        adr::TEMPLATE
    );
    let linked = if own.is_empty() { None } else { Some(template) };
    let project = Scope {
        dir: folder.to_owned(),
        title: "Decisions",
        all: mine,
        before: linked.into_iter().chain([years(&entries)]).collect(),
        after: super::force::section(ctx, folder).into_iter().collect(),
    };
    let mut found = adrindex::index(ctx, &ids, &project, &all);
    if !own.is_empty() {
        let scope = Scope {
            dir: format!("{folder}/{}", adr::TEMPLATE),
            title: "Decisions of the template",
            all: own,
            before: vec!["[The project's decisions](../README.md)".to_owned()],
            after: Vec::new(),
        };
        found.extend(adrindex::index(ctx, &ids, &scope, &all));
    }
    let spec = Spec {
        folder,
        title: "Decisions",
        line_head: "Decision",
        noun: "decision",
        note: NOTE,
    };
    found.extend(calendar(ctx, &spec, &entries).into_iter().skip(1));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::records::named;

    fn base(path: &str, id: &str) -> Rec {
        named(path)
            .with("id", id)
            .with("summary", "S")
            .with("status", "accepted")
    }

    #[test]
    fn both_counts_are_read_and_only_an_accepted_adr_amends() {
        let all: Vec<Adr> = [
            base("docs/adr/template/tadr-1-x.md", "tadr-1"),
            base("docs/adr/2026/12/adr-1-x.md", "adr-1"),
            base("docs/adr/2026/12/adr-2-x.md", "adr-2").with_list("amends", &["tadr-1"]),
            base("docs/adr/2026/12/adr-3-x.md", "adr-3")
                .with("status", "proposed")
                .with_list("amends", &["tadr-1", "adr-1"]),
            base("docs/adr/2026/12/README.md", ""),
        ]
        .iter()
        .filter_map(|r| adr(r, "docs/adr"))
        .collect();
        let ids = Ids::standard();
        assert_eq!((all.len(), all[0].id.as_str()), (4, "tadr-1"));
        assert_eq!(amenders(&ids, &all[0], &all), ["adr-2"]);
        assert!(amenders(&ids, &all[1], &all).is_empty());
        assert_eq!(word_of(&ids, "ADR-0002"), "adr-2");
        assert_eq!(word_of(&ids, "tadr-9"), "tadr-9");
    }
}
