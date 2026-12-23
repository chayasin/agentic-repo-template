use super::records::Rec;
use super::shared::{bare, problem};
use crate::check::{Problem, Repo};
use crate::filing;
use std::collections::HashMap;

struct Question<'a> {
    path: &'a str,
    word: String,
    number: u64,
    id: String,
    title: String,
    heading: String,
    state: String,
    answered: String,
    now: String,
    recommendation: String,
    answer: String,
    went_to: String,
}

fn read<'a>(path: &'a str, (word, number): (String, u64), h: &Rec) -> Question<'a> {
    Question {
        path,
        word,
        number,
        id: h.text("id"),
        title: h.text("title"),
        heading: h.text("#"),
        state: h.text("state"),
        answered: h.text("answered"),
        now: h.section("Now"),
        recommendation: h.section("Recommendation"),
        answer: h.section("Answer"),
        went_to: h.section("Went to"),
    }
}

fn state_problems(q: &Question) -> Vec<String> {
    let (now, rec) = (&q.now, &q.recommendation);
    let (answer, went) = (&q.answer, &q.went_to);
    match q.state.as_str() {
        "open" if !now.is_empty() && !rec.is_empty() => vec![],
        "open" => vec!["an open question needs ## Now and ## Recommendation".into()],
        "answered" | "dropped"
            if !q.answered.is_empty() && !answer.is_empty() && !went.is_empty() =>
        {
            vec![]
        }
        "answered" | "dropped" => {
            let kind = if q.state == "answered" {
                "an answered"
            } else {
                "a dropped"
            };
            vec![format!(
                "{kind} question needs its answered date, ## Answer and ## Went to"
            )]
        }
        other => vec![format!(
            "the state {other} is not open, answered or dropped"
        )],
    }
}

fn found(q: &Question, same_number: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    if q.id != filing::id_of(&q.word, q.number) {
        found.push(format!("the id {} does not match the file name", q.id));
    }
    if q.heading != format!("{} — {}", q.id, q.title) {
        found.push("the # heading is not the id and the title".into());
    }
    let others: Vec<&str> = same_number
        .iter()
        .copied()
        .filter(|f| *f != name(q))
        .collect();
    if !others.is_empty() {
        found.push(format!("{} is also {}", q.id, others.join(", ")));
    }
    found.extend(state_problems(q));
    found
}

fn name<'a>(q: &Question<'a>) -> &'a str {
    q.path.rsplit_once('/').map_or(q.path, |(_, n)| n)
}

pub fn headers(repo: &Repo) -> Vec<Problem> {
    let prefix = format!("{}/", bare(&repo.settings.places.questions));
    let mut all = Vec::new();
    for (path, rec) in repo.records().iter() {
        let named = path.strip_prefix(&prefix).and_then(filing::parts);
        if let Some(number) = named {
            all.push(read(path, number, rec));
        }
    }
    let mut by_number: HashMap<u64, Vec<&str>> = HashMap::new();
    for q in &all {
        by_number.entry(q.number).or_default().push(name(q));
    }
    all.iter()
        .flat_map(|q| {
            let same = &by_number[&q.number];
            found(q, same)
                .into_iter()
                .map(|m| problem(q.path, 0, "S-5", m))
        })
        .collect()
}
