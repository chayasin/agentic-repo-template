use super::report::{Report, Row};

fn steps(done: i64, total: i64) -> String {
    if total == 0 {
        "-".into()
    } else {
        format!("{done}/{total}")
    }
}

const TITLE: usize = 80;

fn cut(title: &str) -> String {
    if title.chars().count() <= TITLE {
        return title.to_owned();
    }
    let kept: String = title.chars().take(TITLE - 1).collect();
    format!("{}…", kept.trim_end())
}

fn section(out: &mut String, head: &str, rows: Vec<String>) {
    if rows.is_empty() {
        let name = head.split(':').next().unwrap_or(head);
        out.push_str(&format!("{name}: none\n"));
        return;
    }
    out.push_str(&format!("{head}\n"));
    for row in rows {
        out.push_str(&row);
        out.push('\n');
    }
}

fn tree_line(r: &Row) -> String {
    format!(
        "{}{}\t{}\t{}/{}\t{}\t{}",
        "  ".repeat(r.depth),
        r.id,
        r.state,
        r.done,
        r.total,
        steps(r.steps_done, r.steps),
        cut(&r.title)
    )
}

fn timeline(out: &mut String, r: &Report) {
    let t = &r.timeline;
    let days: Vec<String> = t.per_day.iter().map(ToString::to_string).collect();
    out.push_str(&format!(
        "timeline: done per day from {}: {}\n",
        t.from,
        days.join(" ")
    ));
    let f = &t.forecast;
    let ending = match (&f.date, f.left) {
        (_, 0) => "nothing left".to_owned(),
        (Some(date), left) => format!("{left} left, forecast {date}"),
        (None, left) => format!("{left} left, no forecast: nothing done in the window"),
    };
    out.push_str(&format!(
        "rate {:.1}/day ({} done in {} days); {ending}\n",
        f.rate, f.done_in_window, f.window_days
    ));
    for d in &t.due {
        let against = match (&d.forecast, d.days_late) {
            (Some(date), Some(late)) if late > 0 => format!("forecast {date}, {late} days late"),
            (Some(date), Some(late)) => format!("forecast {date}, {} days early", -late),
            _ if d.left == 0 => "nothing left".to_owned(),
            _ => "no forecast".to_owned(),
        };
        out.push_str(&format!("{} due {}: {against}\n", d.milestone, d.due));
    }
}

fn counts(out: &mut String, r: &Report) {
    let milestones = r.milestones.iter().map(|m| {
        let due = m.due.clone().unwrap_or_else(|| "-".into());
        format!(
            "{}\t{}\t{}/{}\t{}\t{}\t{}\t{due}",
            m.id, m.title, m.done, m.total, m.open, m.claimed, m.blocked
        )
    });
    section(
        out,
        "milestones: id\ttitle\tdone/total\topen\tclaimed\tblocked\tdue",
        milestones.collect(),
    );
    let name = if r.scope == "all" { "goals" } else { "tree" };
    section(
        out,
        &format!("{name}: id\tstate\ttasks\tsteps\ttitle"),
        r.tree.iter().map(tree_line).collect(),
    );
    if r.hidden > 0 {
        out.push_str(&format!("({} done tasks not shown)\n", r.hidden));
    }
}

pub fn render(r: &Report) -> String {
    let mut out = format!("progress {} ({})\n", r.scope, r.today);
    counts(&mut out, r);
    let flight = r.flight.iter().map(|f| {
        let age = f.age_days.map_or("?".to_owned(), |d| format!("{d}d"));
        format!(
            "{}\t{}\t{age}\t{}\t{}",
            f.id,
            f.goal,
            steps(f.steps_done, f.steps),
            cut(&f.title)
        )
    });
    section(
        &mut out,
        "in flight: id\tgoal\tage\tsteps\ttitle",
        flight.collect(),
    );
    let blocked = r
        .blocked
        .iter()
        .map(|b| format!("{}\t{}\t{}", b.id, b.waits, cut(&b.title)));
    section(&mut out, "blocked: id\twaits on\ttitle", blocked.collect());
    if r.scope == "all" {
        let owner = r
            .owner
            .iter()
            .map(|o| format!("{}\t{}\t{}", o.id, o.kind, cut(&o.title)));
        section(&mut out, "owner waits: id\tkind\ttitle", owner.collect());
    }
    timeline(&mut out, r);
    out
}
