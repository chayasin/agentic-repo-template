use super::file::{self, Found};
use super::undo::served;
use crate::branch::Ctx;
use crate::ledger::Event;

fn all_done(ctx: &Ctx, found: &Found) -> Result<bool, String> {
    let tasks = served(ctx, &found.id())?;
    let live: Vec<_> = tasks.iter().filter(|t| t.state() != "dropped").collect();
    Ok(!live.is_empty() && live.iter().all(|t| t.state() == "done"))
}

pub fn after(ctx: &Ctx, ids: &[String], closed: (&str, &str)) -> Result<(), String> {
    let (task, date) = closed;
    for id in ids {
        let Ok(mut found) = file::find(ctx, id) else {
            continue;
        };
        if found.state() != "wanted" || !all_done(ctx, &found)? {
            continue;
        }
        let met = Event {
            date: date.to_owned(),
            request: found.last_request(),
            kind: "met".into(),
            words: format!("{task} done; every task for it done"),
        };
        found.apply(&met, None);
        file::save(ctx, &found)?;
    }
    Ok(())
}
