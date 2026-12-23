use super::report::{Blocked, Flight, Milestone, Row};
use super::shape::Forest;
use crate::lists::tasks::{Task, is_open};
use crate::settings::Milestone as Setting;

pub const SHOWN: usize = 30;
const LOOSE_NAMED: usize = 6;

pub struct Scope<'a> {
    pub label: String,
    pub milestones: Vec<&'a Setting>,
    pub roots: Vec<&'a Task>,
}

pub fn scope<'a>(
    settings: &'a [Setting],
    forest: &Forest<'a>,
    arg: Option<&str>,
) -> Result<Scope<'a>, String> {
    let Some(raw) = arg else {
        let roots = settings.iter().flat_map(|m| forest.roots(&m.id)).collect();
        return Ok(Scope {
            label: "all".into(),
            milestones: settings.iter().collect(),
            roots,
        });
    };
    if let Some(m) = settings.iter().find(|m| m.id.eq_ignore_ascii_case(raw)) {
        return Ok(Scope {
            label: m.id.clone(),
            milestones: vec![m],
            roots: forest.roots(&m.id),
        });
    }
    let old = raw.to_uppercase();
    let found = forest.all().iter().find(|t| t.id == raw || t.id == old);
    let Some(task) = found else {
        return Err(format!("no milestone or task {raw}"));
    };
    let milestones = settings.iter().filter(|m| m.id == task.milestone).collect();
    Ok(Scope {
        label: task.id.clone(),
        milestones,
        roots: vec![task],
    })
}

pub fn milestone_row(m: &Setting, all: &[Task], leaves: &[&Task]) -> Milestone {
    let mine: Vec<&&Task> = leaves.iter().filter(|t| t.milestone == m.id).collect();
    let count = |state: &str| mine.iter().filter(|t| t.state == state).count();
    Milestone {
        id: m.id.clone(),
        title: m.title.clone(),
        done: count("done"),
        total: mine.iter().filter(|t| t.state != "dropped").count(),
        open: count("open"),
        claimed: count("claimed"),
        blocked: mine
            .iter()
            .filter(|t| is_open(t) && (t.state == "blocked" || !waits_on(all, t).is_empty()))
            .count(),
        due: m.due.clone(),
    }
}

fn row(forest: &Forest, depth: usize, t: &Task) -> Row {
    let c = forest.counts(t);
    Row {
        depth,
        id: t.id.clone(),
        state: t.state.clone(),
        done: c.done,
        total: c.total,
        steps_done: c.steps_done,
        steps: c.steps,
        title: t.title.clone(),
    }
}

fn pending(forest: &Forest, t: &Task) -> bool {
    is_open(t) || forest.counts(t).open() > 0
}

fn loose_row(milestone: &str, loose: &[&Task]) -> Row {
    let mut ids: Vec<&str> = loose
        .iter()
        .take(LOOSE_NAMED)
        .map(|t| t.id.as_str())
        .collect();
    if loose.len() > LOOSE_NAMED {
        ids.push("...");
    }
    Row {
        depth: 0,
        id: "-".into(),
        state: "open".into(),
        done: 0,
        total: loose.len(),
        steps_done: 0,
        steps: 0,
        title: format!("no goal in {milestone}: {}", ids.join(" ")),
    }
}

pub fn goal_tree(forest: &Forest, scope: &Scope) -> Vec<Row> {
    let mut rows = Vec::new();
    for m in &scope.milestones {
        let mine: Vec<&&Task> = scope.roots.iter().filter(|t| t.milestone == m.id).collect();
        for root in mine
            .iter()
            .filter(|t| forest.is_goal(t) && pending(forest, t))
        {
            for (depth, t) in forest.walk(root) {
                if forest.is_goal(t) && pending(forest, t) {
                    rows.push(row(forest, depth, t));
                }
            }
        }
        let loose: Vec<&Task> = mine
            .iter()
            .filter(|t| !forest.is_goal(t) && is_open(t))
            .map(|t| **t)
            .collect();
        if !loose.is_empty() {
            rows.push(loose_row(&m.id, &loose));
        }
    }
    rows
}

pub fn subtree(forest: &Forest, scope: &Scope) -> (Vec<Row>, usize) {
    let walked: Vec<(usize, &Task)> = scope.roots.iter().flat_map(|r| forest.walk(r)).collect();
    let all = walked.len() <= SHOWN;
    let shown: Vec<&(usize, &Task)> = walked
        .iter()
        .filter(|(_, t)| all || forest.is_goal(t) || is_open(t))
        .collect();
    let hidden = walked.len() - shown.len();
    (
        shown.iter().map(|(d, t)| row(forest, *d, t)).collect(),
        hidden,
    )
}

pub fn flight(forest: &Forest, nodes: &[&Task], today: i64) -> Vec<Flight> {
    nodes
        .iter()
        .filter(|t| t.state == "claimed")
        .map(|t| Flight {
            id: t.id.clone(),
            goal: if t.parent.is_empty() {
                "-".into()
            } else {
                t.parent.clone()
            },
            age_days: super::timeline::days_of(&t.started).map(|s| (today - s).max(0)),
            steps_done: forest.counts(t).steps_done,
            steps: forest.counts(t).steps,
            title: t.title.clone(),
        })
        .collect()
}

fn waits_on<'a>(all: &[Task], t: &'a Task) -> Vec<&'a str> {
    let cleared = |id: &str| all.iter().any(|o| o.id == id && !is_open(o));
    let waits = t.blocked_by.iter().map(String::as_str);
    waits.filter(|b| !cleared(b)).collect()
}

pub fn blocked(all: &[Task], nodes: &[&Task]) -> Vec<Blocked> {
    nodes
        .iter()
        .filter(|t| is_open(t))
        .filter_map(|t| {
            let waits = waits_on(all, t);
            (!waits.is_empty()).then(|| Blocked {
                id: t.id.clone(),
                waits: waits.join(","),
                title: t.title.clone(),
            })
        })
        .collect()
}
