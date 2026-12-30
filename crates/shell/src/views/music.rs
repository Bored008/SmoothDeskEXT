//! Native YouTube Music widget view (powered by the LastWave YT Music engine).
use crate::state::*;
use crate::ui::*;
use smooth_core::{rect, Rect};

pub const W: f32 = 420.0;
const PAD: f32 = 16.0;
const ROW: f32 = 54.0;
const LYRIC_ROW: f32 = 28.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W, 560.0_f32.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);

    // Header
    let mut head = a.cut_top(30.0);
    ui.sign(g::HEADPHONES, head.cut_left(24.0).center(20.0, 20.0), 16.0, c.accent);
    head.cut_left(8.0);
    ui.text("YouTube Music", head, 17.0, 600, c.text);
    a.cut_top(10.0);

    // Search bar (Enter submits Field::Music -> search only, never auto-plays)
    ui.field(a.cut_top(36.0), Field::Music, "Search YouTube Music", Some(g::SEARCH), 13.0);
    a.cut_top(10.0);

    // Error banner if any
    if let Some(err) = &st.yt_error {
        let eb = a.cut_top(36.0);
        ui.p.fill(eb, 10.0, c.warn.alpha(0.18));
        ui.text(err, eb.inset(10.0, 6.0), 12.0, 500, c.warn);
        a.cut_top(10.0);
    }

    // Now-playing card
    if st.yt_track.is_some() || st.yt_loading {
        now_playing(ui, a.cut_top(122.0));
        a.cut_top(10.0);
    }

    // Tabs: Results | Queue | Lyrics
    let items = [
        ("Results".to_string(), st.yt_tab == MusicTab::Results, Act::YtTab(MusicTab::Results)),
        (
            if st.yt_queue.is_empty() { "Queue".to_string() } else { format!("Queue  {}", st.yt_queue.len()) },
            st.yt_tab == MusicTab::Queue,
            Act::YtTab(MusicTab::Queue),
        ),
        ("Lyrics".to_string(), st.yt_tab == MusicTab::Lyrics, Act::YtTab(MusicTab::Lyrics)),
    ];
    ui.segments(a.cut_top(34.0), &items);
    a.cut_top(10.0);

    // Body / empty state
    match st.yt_tab {
        MusicTab::Results => {
            if st.yt_searching {
                ui.empty(a, g::SEARCH, "Searching…", "Looking up tracks on YouTube Music");
            } else if st.yt_results.is_empty() {
                ui.empty(a, g::HEADPHONES, "Search for a song", "Type a title or artist and press Enter");
            } else {
                ui.out.body = Some((a, st.yt_results.len() as f32 * ROW));
            }
        }
        MusicTab::Queue => {
            if st.yt_queue.is_empty() {
                ui.empty(a, g::HEADPHONES, "Nothing in queue", "Play a song or add tracks to the queue");
            } else {
                ui.out.body = Some((a, st.yt_queue.len() as f32 * ROW));
            }
        }
        MusicTab::Lyrics => match &st.yt_lyrics {
            Some(l) if !l.lines.is_empty() => {
                ui.out.body = Some((a, l.lines.len() as f32 * LYRIC_ROW));
            }
            _ => {
                ui.empty(a, g::TEXT, "No lyrics available", "Play a track to load synced lyrics");
            }
        },
    }
}

fn now_playing(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let tint = st.yt_cover.as_ref().and_then(|k| k.2).unwrap_or(c.accent);
    ui.p.fill_gradient(r, 16.0, &[(0.0, tint.alpha(0.24)), (1.0, tint.alpha(0.06))], true);
    let mut a = r.inset(12.0, 12.0);
    let cover = a.cut_left(96.0);
    match &st.yt_cover {
        Some((_, bmp, _)) => ui.p.image(bmp, cover, 12.0, 1.0),
        None => {
            ui.p.fill(cover, 12.0, c.track);
            ui.sign(g::HEADPHONES, cover.center(32.0, 32.0), 26.0, c.dim);
        }
    }
    a.cut_left(12.0);

    let mut top = a.cut_top(40.0);
    let stop_r = top.cut_right(26.0);
    ui.icon_button(rect(stop_r.x, top.cy() - 13.0, 26.0, 26.0), g::CLOSE, "Stop music", Act::YtStop);
    top.cut_right(4.0);
    let lb = top.cut_right(54.0);
    ui.button(
        rect(lb.x, top.cy() - 13.0, 54.0, 26.0),
        None,
        "Lyrics",
        if st.yt_tab == MusicTab::Lyrics { Kind::Primary } else { Kind::Normal },
        Act::YtLyrics,
    );
    top.cut_right(6.0);

    let (title, artist) = match &st.yt_track {
        Some(t) => (
            if st.yt_loading { format!("Loading: {}", t.name) } else { t.name.clone() },
            if t.artists.is_empty() { "YouTube Music".to_string() } else { t.artists.join(", ") },
        ),
        None => ("Loading…".to_string(), "YouTube Music".to_string()),
    };
    ui.text(&title, rect(top.x, top.y + 1.0, top.w, 20.0), 14.0, 600, c.text);
    ui.text(&artist, rect(top.x, top.y + 21.0, top.w, 17.0), 12.0, 400, c.dim);

    let mut keys = a.cut_bottom(30.0);
    a.cut_bottom(4.0);

    // Seek bar
    let dur = st.yt_duration_ms;
    let now = st.yt_now_ms();
    if dur > 0 {
        let mut line = rect(a.x, a.y + 2.0, a.w, 14.0);
        let time_str = format!("{} / {}", fmt_ms(now), fmt_ms(dur));
        let tw = ui.p.measure(&time_str, 10.5, 400) + 6.0;
        ui.right(&time_str, line.cut_right(tw), 10.5, 400, c.dim);
        line.cut_right(6.0);
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now as f32 / dur as f32).clamp(0.0, 1.0);
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        ui.p.circle(bar.x + bar.w * v, bar.cy(), 4.5, tint.mix(c.text, 0.3));
        let s = ui.spot(line, "Position", 0.0, Act::Slide(Slide::Seek));
        s.role = Role::Slider;
        s.value = Some((v * 100.0).round() as u8);
    }

    // Transport buttons
    let mut mid = rect(keys.x, keys.y, 114.0, keys.h).center(114.0, 28.0);
    ui.icon_button(mid.cut_left(28.0), g::PREV, "Previous", Act::YtPrev);
    mid.cut_left(10.0);
    let pp = if st.yt_playing { g::PAUSE } else { g::PLAY };
    let pp_label = if st.yt_playing { "Pause" } else { "Play" };
    ui.icon_button(mid.cut_left(38.0), pp, pp_label, Act::YtToggle);
    mid.cut_left(10.0);
    ui.icon_button(mid.cut_left(28.0), g::NEXT, "Next", Act::YtNext);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match st.yt_tab {
        MusicTab::Results => {
            for t in &st.yt_results {
                let r = a.cut_top(ROW);
                track_row(ui, r, t, true);
            }
        }
        MusicTab::Queue => {
            for t in &st.yt_queue {
                let r = a.cut_top(ROW);
                track_row(ui, r, t, false);
            }
        }
        MusicTab::Lyrics => {
            let Some(lyrics) = &st.yt_lyrics else { return };
            let cur = lyrics.current_line(st.yt_now_ms());
            for (i, line) in lyrics.lines.iter().enumerate() {
                let r = a.cut_top(LYRIC_ROW);
                let active = cur == Some(i);
                let col = if active { c.accent } else { c.text.alpha(0.78) };
                let weight = if active { 600 } else { 400 };
                ui.text(&line.text, r.inset(6.0, 2.0), 13.0, weight, col);
            }
        }
    }
}

fn track_row(ui: &mut Ui, r: Rect, t: &lastwave_core::catalog::Track, is_search: bool) {
    let (st, c) = (ui.st, ui.c);
    let mut inner = r.inset(6.0, 4.0);

    // Action on right: "+ Queue" for search results, duration beside it
    if is_search {
        let qb = inner.cut_right(28.0);
        ui.icon_button(rect(qb.x, inner.cy() - 13.0, 26.0, 26.0), g::ADD, "Add to queue", Act::YtQueue(t.uri.clone()));
        inner.cut_right(4.0);
    }
    let dur = fmt_ms(t.duration_ms);
    let dw = ui.p.measure(&dur, 11.5, 400) + 6.0;
    ui.right(&dur, inner.cut_right(dw), 11.5, 400, c.dim);
    inner.cut_right(6.0);

    // Clickable row area
    let click_act = if is_search {
        Act::YtPlay(t.uri.clone(), Some(t.uri.clone()))
    } else {
        Act::YtSkipTo(t.uri.clone())
    };
    ui.spot(rect(r.x, r.y, inner.right() - r.x, r.h), &t.name, 10.0, click_act);

    // Thumbnail
    let thumb = inner.cut_left(40.0).center(38.0, 38.0);
    if let Some(url) = &t.image_url {
        if let Some(bmp) = st.icon(&format!("yt:{url}")) {
            ui.p.image(&bmp, thumb, 8.0, 1.0);
        } else {
            ui.p.fill(thumb, 8.0, c.track);
            ui.sign(g::HEADPHONES, thumb.center(18.0, 18.0), 15.0, c.dim);
        }
    } else {
        ui.p.fill(thumb, 8.0, c.track);
        ui.sign(g::HEADPHONES, thumb.center(18.0, 18.0), 15.0, c.dim);
    }
    inner.cut_left(10.0);

    let active = st.yt_track.as_ref().is_some_and(|cur| cur.uri == t.uri);
    let title_col = if active { c.accent } else { c.text };
    let artist = if t.artists.is_empty() { "YouTube Music".to_string() } else { t.artists.join(", ") };
    ui.text(&t.name, rect(inner.x, inner.y + 4.0, inner.w, 20.0), 13.0, 600, title_col);
    ui.text(&artist, rect(inner.x, inner.y + 24.0, inner.w, 16.0), 11.5, 400, c.dim);
}

fn fmt_ms(ms: u32) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}
