//! Date and time: the clock and calendar, opened from the status island.
use super::home;
use crate::state::*;
use crate::ui::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{capital, long_date};
use smooth_core::{rect, Rect};

const W: f32 = 356.0;
const PAD: f32 = 18.0;
const HEAD: f32 = 78.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h = PAD + HEAD + 10.0 + home::calendar_height(st) + PAD;
    (W.min(ctx.w - 24.0), h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let head = a.cut_top(HEAD);
    let now = st.clock(minutes(st.now));
    ui.text(&now, rect(head.x, head.y, head.w, 42.0), 34.0, 600, c.text);
    ui.text(&capital(&long_date(st.today())), rect(head.x, head.y + 46.0, head.w, 18.0), 13.0, 400, c.dim);
    a.cut_top(10.0);
    home::calendar(ui, a);
}
