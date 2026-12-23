use super::*;
use crate::lists::records::named;
use crate::lists::tasks::task;

fn made(id: &str, state: &str, parent: &str, steps: (&str, &str)) -> Task {
    let file = format!("{}-x.md", id.to_lowercase());
    let rec = named(&format!("records/tasks/2026/12/{file}"))
        .with("id", id)
        .with("milestone", "M1")
        .with("state", state)
        .with("title", "T")
        .with("parent", parent)
        .with("steps", steps.0)
        .with("steps_done", steps.1);
    task(&rec, "records/tasks").expect("task")
}

#[test]
fn a_goal_counts_its_leaf_tasks_and_steps_and_leaves_dropped_ones_out() {
    let all = [
        made("D-1", "open", "", ("2", "1")),
        made("D-2", "open", "D-1", ("0", "0")),
        made("D-3", "done", "D-2", ("4", "4")),
        made("D-4", "open", "D-2", ("3", "1")),
        made("D-5", "dropped", "D-1", ("0", "0")),
        made("D-6", "done", "", ("0", "0")),
    ];
    let forest = Forest::new(&all);
    let c = forest.counts(&all[0]);
    assert_eq!((c.done, c.total, c.steps_done, c.steps), (1, 2, 6, 9));
    assert_eq!(forest.counts(&all[5]).total, 1);
    let ids: Vec<&str> = forest.roots("M1").iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["D-1", "D-6"]);
    let walked: Vec<(usize, &str)> = forest
        .walk(&all[0])
        .iter()
        .map(|(d, t)| (*d, t.id.as_str()))
        .collect();
    assert_eq!(
        walked,
        [(0, "D-1"), (1, "D-2"), (2, "D-3"), (2, "D-4"), (1, "D-5")]
    );
    let leaves: Vec<&str> = forest
        .leaves(&[&all[0]])
        .iter()
        .map(|t| t.id.as_str())
        .collect();
    assert_eq!(leaves, ["D-3", "D-4", "D-5"]);
}

#[test]
fn a_cycle_or_a_missing_parent_cannot_hang_the_count() {
    let all = [
        made("D-1", "open", "D-2", ("0", "0")),
        made("D-2", "open", "D-1", ("0", "0")),
        made("D-3", "open", "D-9", ("0", "0")),
    ];
    let forest = Forest::new(&all);
    assert!(forest.counts(&all[0]).total < 10);
    let ids: Vec<&str> = forest.roots("M1").iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["D-3"]);
}
