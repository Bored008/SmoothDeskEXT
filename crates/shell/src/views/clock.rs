//! Date and time panel: greeting, clock, notifications and calendar.
use super::home;
use crate::state::*;
use crate::ui::*;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    home::clock_size(st, ctx)
}

pub fn draw(ui: &mut Ui) {
    home::clock_draw(ui);
}
