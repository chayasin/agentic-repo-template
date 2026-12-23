use super::timeline::Forecast;
use serde::Serialize;

#[derive(Serialize)]
pub struct Milestone {
    pub id: String,
    pub title: String,
    pub done: usize,
    pub total: usize,
    pub open: usize,
    pub claimed: usize,
    pub blocked: usize,
    pub due: Option<String>,
}

#[derive(Serialize)]
pub struct Row {
    pub depth: usize,
    pub id: String,
    pub state: String,
    pub done: usize,
    pub total: usize,
    pub steps_done: i64,
    pub steps: i64,
    pub title: String,
}

#[derive(Serialize)]
pub struct Flight {
    pub id: String,
    pub goal: String,
    pub age_days: Option<i64>,
    pub steps_done: i64,
    pub steps: i64,
    pub title: String,
}

#[derive(Serialize)]
pub struct Blocked {
    pub id: String,
    pub waits: String,
    pub title: String,
}

#[derive(Serialize)]
pub struct Owner {
    pub id: String,
    pub kind: String,
    pub title: String,
}

#[derive(Serialize)]
pub struct Due {
    pub milestone: String,
    pub due: String,
    pub forecast: Option<String>,
    pub days_late: Option<i64>,
    pub left: usize,
}

#[derive(Serialize)]
pub struct Timeline {
    pub from: String,
    pub per_day: Vec<usize>,
    pub forecast: Forecast,
    pub due: Vec<Due>,
}

#[derive(Serialize)]
pub struct Report {
    pub today: String,
    pub scope: String,
    pub milestones: Vec<Milestone>,
    pub tree: Vec<Row>,
    pub hidden: usize,
    pub flight: Vec<Flight>,
    pub blocked: Vec<Blocked>,
    pub owner: Vec<Owner>,
    pub timeline: Timeline,
}
