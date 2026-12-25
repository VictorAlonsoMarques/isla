//! What Lightning Note and Capto have to show: the last notes and the last captures.
use crate::state::{Act, Menu, What};
use crate::tools::Tool;
use crate::ui::{g, Kind, Ui};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 16.0;
const NOTE: f32 = 62.0;
const SHOT: (f32, f32) = (150.0, 96.0);

pub fn size(ui_notes: usize, captures: usize, tool: Tool) -> (f32, f32) {
    let body = match tool {
        Tool::Notes => (ui_notes as f32 * NOTE).max(56.0),
        _ => (captures.div_ceil(2) as f32 * (SHOT.1 + 8.0)).max(56.0),
    };
    (PAD * 2.0 + SHOT.0 * 2.0 + 8.0, PAD * 2.0 + 30.0 + body + 42.0)
}

pub fn draw(ui: &mut Ui, tool: Tool) {
    let c = ui.c;
    let mut a = ui.p.area().inset(PAD, PAD);
    let Some(path) = ui.st.tools.path(tool).map(str::to_owned) else { return };
    let head = a.cut_top(30.0);
    ui.text(if tool == Tool::Notes { tr("Last notes") } else { tr("Last captures") }, head, 15.0, 600, c.text);
    let foot = rect(a.x, a.y + a.h - 34.0, a.w, 34.0);
    let half = (foot.w - 8.0) / 2.0;
    let (main, label, mark) = match tool {
        Tool::Notes => (Act::Chord(path.clone(), crate::tools::note_keys().0), tr("Quick note"), g::EDIT),
        _ => (Act::Run(path.clone(), "--flow=capturar".into()), tr("Capture"), g::PICTURE),
    };
    ui.button(rect(foot.x, foot.y, half, 34.0), Some(mark), label, Kind::Primary, main);
    ui.button(rect(foot.x + half + 8.0, foot.y, half, 34.0), Some(g::WINDOW), tr("Open"), Kind::Normal, Act::Run(path, String::new()));
    match tool {
        Tool::Notes => notes(ui, a),
        _ => captures(ui, a),
    }
}

fn notes(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    if ui.st.tool_data.notes.is_empty() {
        return ui.text(tr("Nothing written yet"), a.cut_top(56.0), 13.0, 400, c.dim);
    }
    for n in ui.st.tool_data.notes.clone() {
        let r = a.cut_top(NOTE);
        let r = rect(r.x, r.y, r.w, r.h - 6.0);
        ui.card(r);
        let mut inner = r.inset(12.0, 7.0);
        ui.text(&n.title, inner.cut_top(19.0), 13.0, 600, c.text);
        ui.text(&n.text.replace('\n', " · "), inner.cut_top(17.0), 12.0, 400, c.dim);
        ui.spot(r, &n.title, 12.0, Act::Copy(n.text.clone())).tip = Some(tr("Click to copy").into());
    }
}

fn captures(ui: &mut Ui, a: Rect) {
    let c = ui.c;
    if ui.st.tool_data.captures.is_empty() {
        return ui.text(tr("Nothing captured yet"), rect(a.x, a.y, a.w, 56.0), 13.0, 400, c.dim);
    }
    for (i, shot) in ui.st.tool_data.captures.clone().into_iter().enumerate() {
        let r = rect(a.x + (i % 2) as f32 * (SHOT.0 + 8.0), a.y + (i / 2) as f32 * (SHOT.1 + 8.0), SHOT.0, SHOT.1);
        ui.p.fill(r, 12.0, c.track);
        if let Some(b) = ui.st.icon(&format!("big:{}", shot.thumb)) {
            ui.p.image(&b, r, 12.0, 1.0);
        }
        if shot.video {
            ui.p.icon(g::PLAY, r, 22.0, c.text);
        }
        let act = if shot.video { Act::Url(shot.file.clone()) } else { Act::CopyPicture(shot.file.clone()) };
        let tip = if shot.video { tr("Open") } else { tr("Click to copy") };
        let s = ui.spot(r, tip, 12.0, act);
        s.alt = Act::Open(What::Menu(Menu::File(shot.file)));
    }
}
