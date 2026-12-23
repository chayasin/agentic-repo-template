use crate::lists::tasks::Task;
use serde::Serialize;

pub const WINDOW: i64 = 14;

pub fn days_of(date: &str) -> Option<i64> {
    let mut parts = date.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Forecast {
    pub done_in_window: usize,
    pub window_days: i64,
    pub rate: f64,
    pub left: usize,
    pub date: Option<String>,
}

pub fn per_day(leaves: &[&Task], today: i64) -> Vec<usize> {
    let mut days = vec![0; WINDOW as usize];
    for t in leaves.iter().filter(|t| t.state == "done") {
        let Some(at) = days_of(&t.done) else { continue };
        let back = today - at;
        if (0..WINDOW).contains(&back) {
            days[(WINDOW - 1 - back) as usize] += 1;
        }
    }
    days
}

fn window_of(leaves: &[&Task], today: i64) -> i64 {
    let first = leaves.iter().filter_map(|t| days_of(&t.opened)).min();
    first.map_or(WINDOW, |at| (today - at + 1).clamp(1, WINDOW))
}

pub fn forecast(leaves: &[&Task], today: i64) -> Forecast {
    let done_in_window: usize = per_day(leaves, today).iter().sum();
    let window_days = window_of(leaves, today);
    let rate = done_in_window as f64 / window_days as f64;
    let left = leaves
        .iter()
        .filter(|t| crate::lists::tasks::is_open(t))
        .count();
    let date = (rate > 0.0 && left > 0).then(|| {
        let days = (left as f64 / rate).ceil() as i64;
        crate::record::date_of(today + days)
    });
    Forecast {
        done_in_window,
        window_days,
        rate,
        left,
        date,
    }
}

#[cfg(test)]
mod tests;
