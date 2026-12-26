//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 940.0;
pub const H: f32 = 664.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Styles => (g::PICTURE, tr("Styles")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::EDIT, tr("Bar")),
        Page::Parts => (g::APPS, tr("What it shows")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

/// Pages too long to be seen at once show one of their sections at a time.
fn tabbed(p: Page) -> bool {
    matches!(p, Page::Look | Page::Bar | Page::Parts | Page::Ai | Page::Keys)
}
fn query(st: &State) -> Vec<String> {
    fold(st.draft(Field::Option)).split_whitespace().map(|w| w.to_string()).collect()
}
fn fold(s: &str) -> String {
    s.chars().map(smooth_core::search::fold).collect()
}
pub fn searching(st: &State) -> bool {
    !st.draft(Field::Option).trim().is_empty()
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let looking = searching(ui.st);
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(40.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    ui.field(nav.cut_top(36.0), Field::Option, tr("Find a setting"), Some(g::SEARCH), 13.0);
    for (pages, name) in Page::GROUPS.into_iter().zip([tr("Personalise"), tr("How it works"), tr("Connections and more")]) {
        ui.text(name, nav.cut_top(28.0).inset(11.0, 0.0).offset(0.0, 3.0), 11.5, 600, c.faint);
        for x in pages {
            let r = nav.cut_top(33.0).inset(0.0, 1.0);
            let on = *x == p && !looking;
            let (gl, name) = page(*x);
            if on {
                ui.p.fill(r, 11.0, c.accent.alpha(0.18));
            }
            ui.spot(r, name, 11.0, Act::Part(*x, 0)).role = Role::Radio(on);
            let mut q = r.inset(11.0, 0.0);
            ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
            q.cut_left(11.0);
            ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
            if *x == Page::About && ui.st.update.newer().is_some() {
                ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
            }
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    if !ui.st.undo.is_empty() {
        head.cut_right(8.0);
        let w = ui.p.measure(tr("Undo"), 13.0, 600) + 52.0;
        ui.button(head.cut_right(w).center(w, 32.0), Some(g::UNDO), tr("Undo"), Kind::Normal, Act::Undo);
    }
    ui.text(if looking { tr("Found") } else { page(p).1 }, head, 20.0, 600, c.text);
    a.cut_top(6.0);
    // Measure the page by laying it out without painting.
    let (h, names, found) = {
        let mut l = List::new(ui, rect(0.0, 0.0, a.w, 1e5), true, p);
        l.all(p);
        (1e5 - l.a.h, l.names, l.found)
    };
    if looking && found == 0 {
        return ui.empty(a, g::SEARCH, tr("Nothing found"), tr("Try another word, like “colour”, “icons” or “clock”"));
    }
    if tabbed(p) && !looking {
        let part = ui.st.part.min(names.len().saturating_sub(1));
        let tabs: Vec<_> = names.iter().enumerate().map(|(n, s)| (s.clone(), n == part, Act::Part(p, n))).collect();
        let w = tabs.iter().map(|t| ui.p.measure(&t.0, 12.5, 600)).fold(0.0, f32::max) + 34.0;
        let r = a.cut_top(38.0);
        ui.segments(rect(r.x, r.y, (w * tabs.len() as f32).min(r.w), 38.0), &tabs);
        a.cut_top(6.0);
    }
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    List::new(ui, a, false, p).all(p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    page: Page,
    /// The section that is being laid out, from one on, and its name.
    at: usize,
    section: String,
    /// It has not been named yet, because nothing in it was found so far.
    unnamed: bool,
    names: Vec<String>,
    query: Vec<String>,
    /// Other words the next row can be found by.
    also: String,
    found: usize,
}

type Pick<'x> = (&'x str, bool, Change);

impl<'u, 'a, 'p> List<'u, 'a, 'p> {
    fn new(ui: &'u mut Ui<'a, 'p>, a: Rect, dry: bool, page: Page) -> Self {
        let query = query(ui.st);
        List { ui, a, dry, page, at: 0, section: String::new(), unnamed: false, names: vec![], query, also: String::new(), found: 0 }
    }
    /// The page, or whatever was found on all of them.
    fn all(&mut self, p: Page) {
        if self.query.is_empty() {
            return rows(self, p);
        }
        for x in Page::all() {
            (self.page, self.at) = (x, 0);
            rows(self, x);
        }
    }
    fn section(&mut self, s: &str) {
        self.at += 1;
        self.names.push(s.into());
        self.section = s.into();
        self.unnamed = true;
        if self.query.is_empty() && !tabbed(self.page) {
            self.title(s);
        }
    }
    fn title(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Whether what comes next is on show; `words` are what it can be found by.
    fn wants(&mut self, words: &str) -> bool {
        let also = std::mem::take(&mut self.also);
        if self.query.is_empty() {
            return !tabbed(self.page) || self.at == self.ui.st.part.min(self.parts() - 1) + 1;
        }
        let name = page(self.page).1;
        let all = fold(&format!("{name} {} {words} {also}", self.section));
        if !self.query.iter().all(|w| all.contains(w.as_str())) {
            return false;
        }
        self.found += 1;
        if std::mem::take(&mut self.unnamed) {
            let s = if self.section == name { name.to_string() } else { format!("{name}  ›  {}", self.section) };
            self.a.cut_top(8.0);
            let r = self.a.cut_top(30.0);
            if !self.dry {
                let w = self.ui.p.measure(&s, 12.5, 600) + 16.0;
                let part = if tabbed(self.page) { self.at - 1 } else { 0 };
                self.ui.spot(rect(r.x - 4.0, r.y + 2.0, w, r.h - 4.0), &s, 9.0, Act::Part(self.page, part));
                self.ui.text(&s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.accent);
            }
        }
        true
    }
    /// How many parts this page has; a part that has gone since leaves the last one.
    fn parts(&self) -> usize {
        match self.page {
            Page::Look | Page::Parts => 4,
            Page::Bar => 3,
            Page::Keys => 2,
            Page::Ai if self.ui.st.accounts.is_empty() => 3,
            Page::Ai => 4,
            _ => 1,
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        if !self.wants(&format!("{title} {sub}")) {
            return None;
        }
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.dim);
        }
        Some(r)
    }
    /// A choice shown as pictures of the bar.
    fn looks(&mut self, title: &str, items: &[(&'static str, fn(&mut Look))]) {
        self.also = items.iter().map(|i| i.0).collect::<Vec<_>>().join(" ");
        if !self.wants(title) {
            return;
        }
        let r = self.a.cut_top(138.0).inset(0.0, 3.0);
        if self.dry {
            return;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let mut q = r.inset(ROW_PAD, 0.0);
        self.ui.text(title, q.cut_top(34.0), 13.5, 400, c.text);
        for ((name, change), cell) in items.iter().zip(q.columns(items.len(), 10.0)) {
            let now = &self.ui.st.cfg.look;
            let mut look = now.clone();
            change(&mut look);
            let on = look == *now;
            let pic = rect(cell.x, cell.y, cell.w, 62.0);
            small(self.ui, &look, pic);
            if on {
                self.ui.p.stroke(pic.inset(-2.5, -2.5), 13.0, 2.0, c.accent);
            }
            self.ui.center(name, rect(cell.x, cell.y + 66.0, cell.w, 22.0), 12.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
            let f = *change;
            let s = self.ui.spot(cell.inset(-3.0, -3.0), name, 13.0, Act::Set(Rc::new(move |c| f(&mut c.look))));
            s.role = Role::Radio(on);
            s.detail = title.into();
        }
    }
    /// Ways into the single things there are to change.
    fn ways(&mut self) {
        let all = [
            (g::BRUSH, tr("Colours"), Page::Look, 0),
            (g::LEAF, tr("Glass and corners"), Page::Look, 1),
            (g::TEXT, tr("Text and size"), Page::Look, 2),
            (g::PLAY, tr("Motion"), Page::Look, 3),
            (g::EDIT, tr("Shape of the bar"), Page::Bar, 0),
            (g::APPS, tr("Icons"), Page::Bar, 1),
            (g::CLOCK, tr("Clock and status"), Page::Parts, 1),
            (g::ADD, tr("Islands"), Page::Parts, 2),
        ];
        // Whoever searches finds the settings themselves.
        if !self.query.is_empty() {
            return;
        }
        for row in all.chunks(4) {
            let r = self.a.cut_top(56.0).inset(0.0, 3.0);
            if self.dry {
                continue;
            }
            for ((gl, name, p, n), cell) in row.iter().zip(r.columns(4, 8.0)) {
                let c = self.ui.c;
                self.ui.p.fill(cell, ROW_RADIUS, c.card);
                self.ui.spot(cell, name, ROW_RADIUS, Act::Part(*p, *n));
                let mut q = cell.inset(13.0, 0.0);
                self.ui.p.icon(*gl, q.cut_left(18.0), 15.0, c.accent);
                q.cut_left(9.0);
                self.ui.text(name, q, 13.0, 400, c.text);
            }
        }
    }
    /// An island: its place on the bar, and whether it is there.
    fn island(&mut self, i: Island) {
        let bar = &self.ui.st.cfg.bar;
        let at = bar.order.iter().position(|o| *o == i);
        let last = bar.order.len() - 1;
        let name = island_name(i);
        let Some(r) = self.card(name, "", 150.0) else { return };
        if let Some(n) = at {
            for (gl, label, right, can, x) in [(g::LEFT, tr("Move to the left"), false, n > 0, 144.0), (g::RIGHT, tr("Move to the right"), true, n < last, 110.0)] {
                let b = rect(r.right() - x, r.cy() - 15.0, 30.0, 30.0);
                if can {
                    self.ui.icon_button(b, gl, label, Act::Set(Rc::new(move |c| c.bar.shift(i, right)))).detail = name.into();
                } else {
                    self.ui.p.icon(gl, b, 14.0, self.ui.c.faint.alpha(0.25));
                }
            }
        }
        if !i.fixed() {
            let right = rect(r.right() - 74.0, r.y, 74.0, r.h);
            let act = Act::Set(Rc::new(move |c| {
                if i == Island::Tray {
                    c.bar.switch_tray()
                } else if c.bar.order.contains(&i) {
                    c.bar.order.retain(|x| *x != i)
                } else {
                    c.bar.order.push(i)
                }
            }));
            self.ui.toggle(right, ROW_PAD, ROW_RADIUS, at.is_some(), name, act);
        }
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    /// A switch for a program in the background, with its icon from the notification area.
    fn program(&mut self, i: usize) {
        let st = self.ui.st;
        let program = st.tray[i].program.clone();
        let name = if program.is_empty() { tr("App in the background").into() } else { st.app_name(&program) };
        self.also = name.clone();
        let Some(r) = self.card("", "", 44.0) else { return };
        let mut q = r.inset(ROW_PAD, 0.0);
        self.ui.picture(&IconRef::File(format!("tray:{i}")), q.cut_left(20.0).center(16.0, 16.0));
        q.cut_left(10.0);
        q.cut_right(58.0);
        self.ui.text(&name, q, 13.5, 400, self.ui.c.text);
        self.ui.toggle(r, ROW_PAD, ROW_RADIUS, st.cfg.bar.tray_has(&program), &name, Act::Set(Rc::new(move |c| c.bar.switch_tray_of(&program))));
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.74);
        self.also = items.iter().map(|i| i.0).collect::<Vec<_>>().join(" ");
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// The ready looks as small pictures of the bar.
    fn styles(&mut self) {
        let ready = Look::ready();
        if !self.wants(&ready.iter().map(|r| style_name(r.0)).collect::<Vec<_>>().join(" ")) {
            return;
        }
        for row in ready.chunks(4) {
            let r = self.a.cut_top(122.0).inset(0.0, 4.0);
            if self.dry {
                continue;
            }
            for ((name, look), cell) in row.iter().zip(r.columns(4, 10.0)) {
                let on = self.ui.st.cfg.look.wears(look);
                let c = self.ui.c;
                self.ui.p.fill(cell, 16.0, if on { c.accent.alpha(0.16) } else { c.card });
                if on {
                    self.ui.p.stroke(cell, 16.0, 2.0, c.accent);
                }
                small(self.ui, look, rect(cell.x + 6.0, cell.y + 6.0, cell.w - 12.0, 74.0));
                let name = style_name(name);
                self.ui.center(name, rect(cell.x, cell.y + 84.0, cell.w, 24.0), 13.0, if on { 600 } else { 400 }, c.text);
                let l = look.clone();
                self.ui.spot(cell, name, 16.0, Act::Set(Rc::new(move |c| c.wear(&l)))).role = Role::Radio(on);
            }
        }
    }
    fn note(&mut self, s: &str) {
        if !self.query.is_empty() || !self.wants("") {
            return;
        }
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Tray => tr("Apps in the background"),
        Island::Tools => tr("Your programs"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "English" => Lang::En, "Polski" => Lang::Pl, "Español" => Lang::Es));
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Styles => {
            l.section(tr("One click and it is yours"));
            l.styles();
            l.section(tr("Or change one thing"));
            l.ways();
            l.section(tr("My style"));
            let mine = !Look::ready().iter().any(|r| cfg.look.wears(&r.1));
            if let Some(own) = cfg.mine.clone().filter(|m| !cfg.look.wears(m)) {
                l.button(tr("The one you made"), tr("Kept from before you tried another"), tr("Put it back"), Act::Set(Rc::new(move |c| c.look.wear(&own))));
            }
            if mine && cfg.mine.as_ref().is_none_or(|m| !cfg.look.wears(m)) {
                l.button(tr("What you see now"), tr("So you can come back to it"), tr("Keep"), Act::Set(Rc::new(|c| c.mine = Some(c.look.clone()))));
            }
            l.button(tr("Give it to someone"), tr("Copies a line of text with your style"), tr("Copy"), Act::Copy(cfg.look.code()));
            l.field(tr("Use one you were given"), tr("Paste the line and press Enter"), Field::Style, "isla:{…}");
        }
        Page::Look => {
            l.section(tr("Colours"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            accent(l);
            hue(l);
            l.field(tr("Exact colour"), tr("Six digits, for a colour of your own"), Field::Accent, "#7aa2f7");
            l.looks(
                tr("Colour of the glass"),
                &[
                    (tr("Soft"), |k| k.tone = Tone::Tinted),
                    (tr("Neutral"), |k| k.tone = Tone::Neutral),
                    (if st.pal.dark { tr("Black") } else { tr("White") }, |k| k.tone = Tone::Black),
                    (tr("Vivid"), |k| k.tone = Tone::Vivid),
                ],
            );
            l.toggle(tr("Clearer text"), tr("Less grey, easier to read"), cfg.look.clear_text, |c| c.look.clear_text ^= true);
            l.section(tr("Glass"));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            l.looks(tr("Corners"), &[(tr("Round"), |k| k.corners = Corners::Round), (tr("Soft"), |k| k.corners = Corners::Soft), (tr("Square"), |k| k.corners = Corners::Square)]);
            l.pick(tr("Outline"), "", picks!(cfg.look.rim, look.rim; tr("None") => Rim::None, tr("Subtle") => Rim::Subtle, tr("Strong") => Rim::Strong, tr("Accent") => Rim::Accent));
            l.pick(tr("Shadow"), "", picks!(cfg.look.shadow, look.shadow; tr("None") => Shadow::None, tr("Soft") => Shadow::Soft, tr("Normal") => Shadow::Normal, tr("Strong") => Shadow::Strong));
            l.section(tr("Text"));
            l.pick(
                tr("Size of everything"),
                "",
                picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger),
            );
            let fonts: Vec<(&str, bool, Change)> = [("", tr("System")), ("Bahnschrift", "Bahnschrift"), ("Georgia", "Georgia"), ("Consolas", "Consolas")]
                .into_iter()
                .filter(|(f, _)| f.is_empty() || l.ui.p.shared().has_family(f))
                .map(|(f, name)| (name, cfg.look.font == f, Rc::new(move |c: &mut Config| c.look.font = f.into()) as Change))
                .collect();
            l.pick(tr("Typeface"), "", &fonts);
            l.field(tr("Another typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Icons hop when you press them"), "", cfg.look.hop, |c| c.look.hop ^= true);
            if cfg.look.shell == Shell::Islands {
                l.toggle(tr("Islands rise under the pointer"), "", cfg.look.lift, |c| c.look.lift ^= true);
            }
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Shape"));
            l.looks(
                tr("Kind of bar"),
                &[
                    (tr("Islands"), |k| k.shell = Shell::Islands),
                    (tr("One piece"), |k| k.shell = Shell::Joined),
                    (tr("Full width"), |k| k.shell = Shell::Full),
                    (tr("No background"), |k| k.shell = Shell::Bare),
                ],
            );
            if cfg.look.shell == Shell::Bare {
                l.note(tr("Without a background the wallpaper decides what can be read: light theme for a light one, dark for a dark one."));
            }
            l.looks(
                tr("Where the islands go"),
                &[(tr("Left"), |k| k.align = Align::Left), (tr("Centre"), |k| k.align = Align::Center), (tr("Right"), |k| k.align = Align::Right), (tr("Spread"), |k| k.align = Align::Spread)],
            );
            l.pick(tr("Space between islands"), "", picks!(cfg.look.gap, look.gap; tr("Little") => Room::Tight, tr("Normal") => Room::Normal, tr("Much") => Room::Wide));
            if cfg.look.shell != Shell::Full {
                l.pick(
                    tr("Distance from the edge"),
                    "",
                    picks!(cfg.look.away, look.away; tr("None") => Away::Touching, tr("Little") => Away::Near, tr("Normal") => Away::Normal, tr("Much") => Away::Far),
                );
            }
            l.section(tr("Icons"));
            l.looks(
                tr("Size of the icons"),
                &[
                    (tr("Small"), |k| k.icons = IconSize::Small),
                    (tr("Normal"), |k| k.icons = IconSize::Normal),
                    (tr("Large"), |k| k.icons = IconSize::Large),
                    (tr("Larger"), |k| k.icons = IconSize::Huge),
                ],
            );
            l.pick(tr("Space between icons"), "", picks!(cfg.look.spacing, look.spacing; tr("Little") => Room::Tight, tr("Normal") => Room::Normal, tr("Much") => Room::Wide));
            let zoom = |z: Zoom| -> Change { Rc::new(move |c: &mut Config| (c.bar.magnify, c.look.zoom) = (true, z)) };
            let at = |z: Zoom| cfg.bar.magnify && cfg.look.zoom == z;
            l.pick(
                tr("Magnify icons"),
                "",
                &[
                    (tr("Off"), !cfg.bar.magnify, Rc::new(|c: &mut Config| c.bar.magnify = false)),
                    (tr("Little"), at(Zoom::Soft), zoom(Zoom::Soft)),
                    (tr("Normal"), at(Zoom::Medium), zoom(Zoom::Medium)),
                    (tr("Much"), at(Zoom::Large), zoom(Zoom::Large)),
                ],
            );
            l.pick(
                tr("Sign of an open app"),
                "",
                picks!(cfg.look.running, look.running; tr("Dash") => Running::Dash, tr("Dot") => Running::Dot, tr("Line") => Running::Line, tr("None") => Running::None),
            );
            marks(l);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge of the screen to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
        }
        Page::Parts => {
            l.section(tr("Pill"));
            l.pick(
                tr("When nothing is going on"),
                "",
                picks!(cfg.look.rest, look.rest; tr("Greeting") => Rest::Greeting, tr("Time") => Rest::Clock, tr("Date") => Rest::Date, tr("Text") => Rest::Words, tr("Only a dot") => Rest::Dot),
            );
            if cfg.look.rest == Rest::Words {
                l.field(tr("Your text"), tr("Whatever you like, up to 40 letters"), Field::Words, tr("Write something"));
            }
            l.toggle(tr("Music in the pill"), tr("The song that plays, with its cover"), cfg.look.music, |c| c.look.music ^= true);
            l.section(tr("Clock and status"));
            l.pick(
                tr("Date"),
                "",
                picks!(cfg.look.date, look.date; tr("None") => DateStyle::None, tr("Short") => DateStyle::Short, tr("Long") => DateStyle::Long, tr("Numbers") => DateStyle::Numbers),
            );
            l.toggle(tr("Seconds"), "", cfg.look.seconds, |c| c.look.seconds ^= true);
            l.toggle(tr("Weather"), "", cfg.look.weather, |c| c.look.weather ^= true);
            l.toggle(tr("Network"), "", cfg.look.network, |c| c.look.network ^= true);
            l.toggle(tr("Volume"), "", cfg.look.volume, |c| c.look.volume ^= true);
            if st.battery.is_some() {
                l.toggle(tr("Battery in numbers"), "", cfg.look.percent, |c| c.look.percent ^= true);
            }
            l.section(tr("Islands"));
            l.note(tr("You can also drag them along the bar, or press them with the right button."));
            // Those on the bar in their order, then those that could be there.
            for i in cfg.bar.order.iter().copied().chain(Island::ALL.iter().copied().filter(|i| !cfg.bar.order.contains(i))) {
                l.island(i);
            }
            l.toggle(tr("Meters with details"), tr("Charts and amounts, not only the percentage"), cfg.look.details, |c| c.look.details ^= true);
            l.pick(tr("Apps in screen time"), "", picks!(cfg.bar.screen_apps, bar.screen_apps; "0" => 0, "1" => 1, "3" => 3, "5" => 5, "8" => 8));
            l.toggle(tr("Last note on the bar"), tr("Its first words, for anyone who sees your screen"), cfg.bar.note_preview, |c| c.bar.note_preview ^= true);
            l.section(tr("Tray"));
            let on = cfg.bar.order.contains(&Island::Tray);
            let sub = if cfg.general.replace_taskbar { tr("What you switch off here stays in quick settings") } else { tr("Needs “Replace the taskbar”, under General") };
            l.toggle(tr("Show their icons on the bar"), sub, on, |c| c.bar.switch_tray());
            if on {
                l.pick(tr("Icons in sight"), tr("The rest wait behind the three dots"), picks!(cfg.bar.tray_most, bar.tray_most; "5" => 5, "10" => 10, "15" => 15, "24" => 24, "40" => 40));
                // Several icons of one program share a switch.
                let mut seen = std::collections::HashSet::new();
                for i in super::quick::tray(st).into_iter().filter(|i| seen.insert(tray_key(&st.tray[*i].program))) {
                    l.program(i);
                }
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+0–9, Win+A, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 0…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 0…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            if st.claude_ready {
                l.row("Claude Code", tr("Connected: limits update while you use it"), 0.0);
            } else {
                l.button("Claude Code", tr("Reads your limits from its status line, never your account"), tr("Connect"), Act::ClaudeSetup);
            }
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, codes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("Nothing goes online unless you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| format!("{} {}", tr("looked at"), st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Isla {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            // This build has nowhere of its own to fetch versions from; see `release::PUBLISHES`.
            #[cfg(any())]
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Based on Smooth. Free software under the GPL 3.0 licence, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn style_name(n: &str) -> &'static str {
    match n {
        "Crystal" => tr("Crystal"),
        "Midnight" => tr("Midnight"),
        "Paper" => tr("Paper"),
        "Classic" => tr("Classic"),
        "Pier" => tr("Pier"),
        "Neon" => tr("Neon"),
        "Minimal" => tr("Minimal"),
        _ => smooth_core::APP,
    }
}

/// A bar in that look on a piece of a desktop.
fn small(ui: &mut Ui, l: &Look, r: Rect) {
    let st = ui.st;
    let dark = match l.theme {
        Theme::Auto => st.pal.dark,
        t => t == Theme::Dark,
    };
    let c = l.palette(dark, smooth_core::color::Color::parse(&l.accent).unwrap_or(st.accent));
    ui.p.fill_gradient(r, 11.0, &[(0.0, smooth_core::color::rgb(0x4a6fa8)), (0.55, smooth_core::color::rgb(0x9a7bb0)), (1.0, smooth_core::color::rgb(0xe0a08a))], true);
    // The corners belong to that look, not to the one that is on.
    let was = ui.p.shared().corners.replace(1.0);
    ui.p.clip(r);
    let k = 0.4;
    let icon = l.icon() * k;
    let (h, slot, gap) = (l.height() * k, l.slot() * k * 0.9, l.between() * k + 1.0);
    let widths = [22.0, 30.0, slot * 4.0 + 5.0];
    let total = widths.iter().sum::<f32>() + gap * 2.0;
    let full = l.shell == Shell::Full;
    let y = r.bottom() - h - if full { 2.0 } else { l.edge() * k + 5.0 };
    let glass = |a: Rect, q: f32| {
        ui.p.fill(a.inset(-1.5, -1.5).offset(0.0, 1.0), q + 1.5, smooth_core::color::Color::BLACK.alpha(0.16 * l.shadow.factor()));
        ui.p.fill_gradient(a, q, &[(0.0, c.tint.0), (1.0, c.tint.1)], false);
        ui.p.stroke(a, q, 1.0, c.rim);
    };
    let round = h / 2.0 * l.corners.factor();
    let x = match l.align {
        Align::Left => r.x + 6.0,
        Align::Right => r.right() - total - 6.0,
        _ => r.cx() - total / 2.0,
    };
    match l.shell {
        Shell::Full => glass(rect(r.x - 2.0, y - 2.0, r.w + 4.0, h + 8.0), 0.0),
        Shell::Joined => glass(rect(x, y, total, h), round),
        _ => {}
    }
    let mut x = x;
    for (i, w) in widths.into_iter().enumerate() {
        // Spread: the first one stands at the edge.
        let a = rect(if l.align == Align::Spread && i == 0 { r.x + 5.0 } else { x }, y, w, h);
        x += w + gap;
        if l.shell == Shell::Islands {
            glass(a, round);
        }
        match i {
            0 => ui.p.fill(a.center(11.0, 2.6), 1.3, c.dim),
            1 => {
                ui.p.circle(a.x + 7.5, a.cy(), 1.9, c.accent);
                ui.p.fill(rect(a.x + 12.0, a.cy() - 1.3, 12.0, 2.6), 1.3, c.text);
            }
            _ => {
                for n in 0..4 {
                    let b = rect(a.x + 2.5 + slot * n as f32, a.y, slot, h).center(icon, icon);
                    if n == 0 {
                        draw_sprite(ui.p, &c, &Drawn::Mark(l.mark), b);
                        continue;
                    }
                    ui.p.fill(b, 2.6, smooth_core::color::rgb([0xf4b942, 0x4aa3f0, 0x58c08a][n - 1]));
                    if n == 2 {
                        let w = if l.running == Running::Dot { 1.8 } else { 6.0 };
                        ui.p.fill(rect(b.cx() - w / 2.0, a.bottom() - 2.4, w, 1.6), 0.8, c.accent);
                    }
                }
            }
        }
    }
    ui.p.unclip();
    ui.p.shared().corners.set(was);
}

/// Every colour there is, to slide through.
fn hue(l: &mut List) {
    let st = l.ui.st;
    let Some(q) = l.row(tr("Your colour"), tr("Slide to any tone"), 230.0) else { return };
    let r = rect(q.right() - 220.0, q.cy() - 11.0, 220.0, 22.0);
    let v = st.pal.accent.hsl().0 / 359.0;
    let stops: Vec<_> = (0..=12).map(|i| (i as f32 / 12.0, smooth_core::color::vivid(smooth_core::color::Color::from_hsl(i as f32 * 29.9, 0.8, 0.62)))).collect();
    l.ui.p.fill_gradient(r, r.h / 2.0, &stops, true);
    let x = r.x + r.h / 2.0 + (r.w - r.h) * v.clamp(0.0, 1.0);
    l.ui.p.circle(x, r.cy(), 12.5, smooth_core::color::Color::WHITE);
    l.ui.p.circle(x, r.cy(), 9.5, st.pal.accent);
    let s = l.ui.spot(r, tr("Your colour"), r.h / 2.0, Act::Slide(Slide::Hue));
    s.role = Role::Slider;
    s.glow = None;
    s.value = v;
}

/// The button of Start, each kind as it looks.
fn marks(l: &mut List) {
    let cur = l.ui.st.cfg.look.mark;
    let Some(q) = l.row(tr("Start button"), "", 190.0) else { return };
    let c = l.ui.c;
    let mut x = q.right() - 4.0 * 44.0;
    for (m, name) in [(Mark::Drops, tr("Drops")), (Mark::Windows, tr("Squares")), (Mark::Dots, tr("Dots")), (Mark::Ring, tr("Ring"))] {
        let r = rect(x, q.cy() - 17.0, 40.0, 34.0);
        x += 44.0;
        l.ui.p.fill(r, 10.0, if m == cur { c.raised } else { c.well });
        draw_sprite(l.ui.p, &c, &Drawn::Mark(m), r.center(22.0, 22.0));
        l.ui.spot(r, name, 10.0, Act::Set(Rc::new(move |c| c.look.mark = m))).role = Role::Radio(m == cur);
    }
}

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 290.0) else { return };
    let c = l.ui.c;
    let choices = ["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let col = smooth_core::color::Color::parse(hex).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if hex.is_empty() {
            l.ui.center("A", r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = if hex.is_empty() { tr("Automatic") } else { hex };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
