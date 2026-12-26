//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Align, Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

/// Between anything and the edges of the screen.
pub const MARGIN: f32 = 8.0;

/// The middle of the bar, from the top of the screen.
pub fn line(st: &State, ctx: Ctx) -> f32 {
    let l = &st.cfg.look;
    let far = l.edge() + l.pill() / 2.0;
    if st.cfg.bar.edge == Edge::Bottom {
        ctx.h - far
    } else {
        far
    }
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let look = &st.cfg.look;
    let (gap, slot, pill_h, h) = (look.between(), look.slot(), look.pill(), look.height());
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Nobody in the background, or nobody who should be seen.
    items.retain(|i| !matches!(i.kind, Island::Tray | Island::Tools) || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks.len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + gap).sum();
        let (least, room) = (10.0 + slot, ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, slot, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    let mut placed = row(&items, ctx.w, gap);
    align(&mut placed, look.align, ctx.w, gap);
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, gap, MARGIN);
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = line(st, *ctx);
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { pill_h } else { h };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::size(st, sh, *ctx, Island::Pill).1,
            _ => h,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// The row is centred; move it where it should be.
fn align(row: &mut [Placed<Island>], to: Align, width: f32, gap: f32) {
    let (Some(first), Some(last)) = (row.first().map(|p| p.x), row.last().map(|p| p.x + p.w)) else { return };
    let left = MARGIN - first;
    let right = width - MARGIN - last;
    match to {
        Align::Center => {}
        Align::Left => row.iter_mut().for_each(|p| p.x += left),
        Align::Right => row.iter_mut().for_each(|p| p.x += right),
        Align::Spread => {
            let main = |p: &Placed<Island>| matches!(p.kind, Island::Pill | Island::Apps);
            let (Some(a), Some(b)) = (row.iter().position(main), row.iter().rposition(main)) else { return };
            row[..a].iter_mut().for_each(|p| p.x += left);
            row[b + 1..].iter_mut().for_each(|p| p.x += right);
            // The middle of the screen, unless one of the sides is in the way.
            let (x, w) = (row[a].x, row[b].x + row[b].w - row[a].x);
            let from = if a > 0 { row[a - 1].x + row[a - 1].w + gap } else { MARGIN };
            let to = if b + 1 < row.len() { row[b + 1].x - gap } else { width - MARGIN };
            let by = ((width - w) / 2.0).min(to - w).max(from).round() - x;
            row[a..=b].iter_mut().for_each(|p| p.x += by);
        }
    }
}

/// The button of Start, which is the first thing on the island of the apps.
pub fn start_button(st: &State, apps: Rect) -> Rect {
    rect(apps.x + bar::APPS_LEAD, apps.y, st.cfg.look.slot(), apps.h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let (line, half) = (line(st, ctx), st.cfg.look.pill() / 2.0 - 3.0);
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(line - half) - gap - s.1 } else { from.bottom().max(line + half) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let strip = st.cfg.look.strip();
    if if bottom { y > ctx.h - strip } else { y < strip } {
        return above(st, ctx, rect(x, if bottom { ctx.h - strip } else { strip }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn every_look_fits_the_screen() {
        use smooth_core::config::*;
        let sh = shared();
        for (name, l) in Look::ready() {
            for to in Align::ALL {
                for (edge, w) in [(Edge::Bottom, 1920.0), (Edge::Top, 1366.0)] {
                    let (mut ctx, mut st) = screen(w, 900.0);
                    st.cfg.look = Look { align: *to, ..l.clone() };
                    st.cfg.bar.edge = edge;
                    let v = islands(&st, &sh, &mut ctx, None);
                    for p in v.windows(2) {
                        assert!(p[1].1.x - p[0].1.right() >= l.between() - 1.1, "{name} {to:?} {w}: {p:?}");
                    }
                    assert!(v.iter().all(|(_, r)| r.x >= MARGIN - 1.0 && r.right() <= w - MARGIN + 1.0 && r.y >= 0.0 && r.bottom() <= 900.0), "{name} {to:?} {w}: {v:?}");
                }
            }
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn icons_in_the_background_take_only_the_space_they_need() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let mut tray = |st: &State| islands(st, &sh, &mut ctx, None).into_iter().find(|i| i.0 == Island::Tray).map(|i| i.1.w);
        let image = smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] };
        let icon = |i| smooth_platform::tray::Icon::example(format!(r"C:\{i}.exe"), "", Some(image.clone().into()));
        st.tray = vec![icon(0), icon(1)];
        assert_eq!(tray(&st), None, "not unless somebody wants them there");
        st.cfg.bar.switch_tray();
        let two = tray(&st).unwrap();
        st.cfg.bar.switch_tray_of(r"C:\1.exe");
        assert_eq!(tray(&st), Some(two), "one switched off leaves its place to the three dots");
        assert_eq!(crate::views::quick::split(&st), (vec![0], vec![1]));
        st.tray.iter_mut().for_each(|i| i.hidden = true);
        assert_eq!(tray(&st), None, "an empty island is none");
        st.tray = (2..40).map(icon).collect();
        let most = tray(&st);
        st.tray = (2..60).map(icon).collect();
        assert!(most.is_some() && tray(&st) == most, "the rest is behind the three dots");
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
