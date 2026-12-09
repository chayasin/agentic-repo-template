use super::{Call, Written, flags, requirement};
use crate::branch::Ctx;

pub(super) fn said(ctx: &Ctx, call: &Call) -> Result<Written, String> {
    let a = &call.args;
    let date = call.date.as_str();
    if call.command == "want" {
        flags::check(&a[2..], &[("area", true)])?;
        let area = flags::one(&a[2..], "area").unwrap_or_else(|| "general".into());
        let said = requirement::Said {
            request: a[1],
            words: a[0],
            date,
        };
        return requirement::want(ctx, &area, &said);
    }
    let said = requirement::Said {
        request: a[1],
        words: a[2],
        date,
    };
    match call.command {
        "change" => requirement::change(ctx, a[0], &said),
        _ => requirement::drop_it(ctx, a[0], &said),
    }
}
