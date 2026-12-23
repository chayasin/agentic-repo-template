use super::*;
use crate::lists::records::named;
use crate::lists::tasks::task;

fn leaf(id: &str, state: &str, opened: &str, done: &str) -> Task {
    let rec = named(&format!("records/tasks/2026/12/{}-x.md", id.to_lowercase()))
        .with("id", id)
        .with("state", state)
        .with("opened", opened)
        .with("done", done);
    task(&rec, "records/tasks").expect("task")
}

#[test]
fn a_date_is_counted_in_days_and_back() {
    let days = days_of("2026-12-18").expect("days");
    assert_eq!(crate::record::date_of(days), "2026-12-18");
    assert_eq!(days_of("2026-12-19"), Some(days + 1));
    assert_eq!(days_of("1970-01-01"), Some(0));
    assert_eq!(days_of("nope"), None);
    assert_eq!(days_of("2026-13-01"), None);
}

#[test]
fn the_rate_is_the_window_s_done_over_the_days_of_the_window_and_the_forecast_follows() {
    let all = [
        leaf("D-1", "done", "2026-12-01", "2026-12-18"),
        leaf("D-2", "done", "2026-12-01", "2026-12-18"),
        leaf("D-3", "done", "2026-12-01", "2026-12-10"),
        leaf("D-4", "done", "2026-12-01", "2026-11-01"),
        leaf("D-5", "open", "2026-12-01", ""),
        leaf("D-6", "claimed", "2026-12-01", ""),
    ];
    let refs: Vec<&Task> = all.iter().collect();
    let today = days_of("2026-12-18").expect("days");
    let days = per_day(&refs, today);
    assert_eq!(days.len(), 14);
    assert_eq!((days[13], days[5], days.iter().sum::<usize>()), (2, 1, 3));
    let f = forecast(&refs, today);
    assert_eq!((f.done_in_window, f.window_days, f.left), (3, 14, 2));
    assert_eq!(f.date.as_deref(), Some("2026-12-28"));
}

#[test]
fn a_young_project_uses_its_age_and_no_rate_gives_no_date() {
    let young = [
        leaf("D-1", "done", "2026-12-17", "2026-12-18"),
        leaf("D-2", "open", "2026-12-17", ""),
    ];
    let refs: Vec<&Task> = young.iter().collect();
    let today = days_of("2026-12-18").expect("days");
    let f = forecast(&refs, today);
    assert_eq!((f.window_days, f.date.as_deref()), (2, Some("2026-12-20")));
    let idle = [leaf("D-1", "open", "2026-11-01", "")];
    let none: Vec<&Task> = idle.iter().collect();
    assert_eq!(forecast(&none, today).date, None);
}
