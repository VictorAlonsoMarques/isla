//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::{Color, Palette};
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl, Es });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });
choice!(
    /// What the glass itself is coloured with.
    Tone { Tinted, Neutral, Black, Vivid }
);
choice!(Corners { Round, Soft, Square });
choice!(Rim { Subtle, Strong, Accent, None });
choice!(Shadow { Normal, Soft, Strong, None });
choice!(
    /// What the islands stand on: each its own glass, one glass for all, a strip along the whole edge, or nothing.
    Shell { Islands, Joined, Full, Bare }
);
choice!(
    /// Spread: what comes before the pill and the apps goes to the left, what comes after them to the right.
    Align { Center, Left, Right, Spread }
);
choice!(Room { Normal, Tight, Wide });
choice!(Away { Normal, Near, Touching, Far });
choice!(IconSize { Normal, Small, Large, Huge });
choice!(Zoom { Soft, Medium, Large });
choice!(Mark { Drops, Windows, Dots, Ring });
choice!(
    /// What says that an app is running.
    Running { Dash, Dot, Line, None }
);
choice!(DateStyle { Short, Long, Numbers, None });
choice!(
    /// What the pill says when nothing is going on.
    Rest { Greeting, Clock, Date, Words, Dot }
);

impl Corners {
    /// How much is left of a corner.
    pub fn factor(self) -> f32 {
        match self {
            Corners::Round => 1.0,
            Corners::Soft => 0.6,
            Corners::Square => 0.25,
        }
    }
}
impl Zoom {
    pub fn factor(self) -> f32 {
        match self {
            Zoom::Soft => 1.15,
            Zoom::Medium => 1.3,
            Zoom::Large => 1.5,
        }
    }
}
impl Shadow {
    pub fn factor(self) -> f32 {
        match self {
            Shadow::Normal => 1.0,
            Shadow::Soft => 0.5,
            Shadow::Strong => 1.5,
            Shadow::None => 0.0,
        }
    }
}

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    /// Buttons of the programs of the user that the bar can talk to.
    Tools,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::Tools,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    /// The user's own style, kept while another one is tried on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mine: Option<Look>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
    pub tone: Tone,
    pub corners: Corners,
    pub rim: Rim,
    pub shadow: Shadow,
    /// Less grey in the text.
    pub clear_text: bool,
    pub shell: Shell,
    pub align: Align,
    /// Between the islands.
    pub gap: Room,
    /// Between the bar and the edge of the screen.
    pub away: Away,
    pub icons: IconSize,
    /// Between the apps.
    pub spacing: Room,
    pub zoom: Zoom,
    pub mark: Mark,
    pub running: Running,
    /// Islands rise under the pointer.
    pub lift: bool,
    /// Icons hop when they are pressed.
    pub hop: bool,
    pub date: DateStyle,
    pub seconds: bool,
    pub weather: bool,
    pub network: bool,
    pub volume: bool,
    pub percent: bool,
    pub rest: Rest,
    pub words: String,
    /// Music takes the pill.
    pub music: bool,
    /// Meters with words and charts, or only with what matters.
    pub details: bool,
}
impl Look {
    pub fn icon(&self) -> f32 {
        match self.icons {
            IconSize::Small => 20.0,
            IconSize::Normal => 26.0,
            IconSize::Large => 32.0,
            IconSize::Huge => 38.0,
        }
    }
    /// The place an app takes on the bar.
    pub fn slot(&self) -> f32 {
        self.icon()
            + match self.spacing {
                Room::Tight => 10.0,
                Room::Normal => 16.0,
                Room::Wide => 26.0,
            }
    }
    /// Height of an island; the pill is a little taller.
    pub fn height(&self) -> f32 {
        40.0 + (self.icon() - 26.0).max(0.0)
    }
    pub fn pill(&self) -> f32 {
        self.height() + 6.0
    }
    pub fn between(&self) -> f32 {
        match self.gap {
            Room::Tight => 2.0,
            Room::Normal => 8.0,
            Room::Wide => 18.0,
        }
    }
    /// From the edge of the screen to the pill. A strip along the whole edge has nothing below it but itself.
    pub fn edge(&self) -> f32 {
        match self.away {
            _ if self.shell == Shell::Full => 3.0,
            Away::Touching => 1.0,
            Away::Near => 4.0,
            Away::Normal => 8.0,
            Away::Far => 18.0,
        }
    }
    /// What maximised windows leave free.
    pub fn strip(&self) -> f32 {
        let edge = self.edge();
        self.pill() + edge + if self.shell == Shell::Full { edge } else { (edge - 4.0).max(1.0) }
    }
    pub fn palette(&self, dark: bool, accent: Color) -> Palette {
        let mut p = Palette::new(dark, accent, self.tint);
        let (h, ..) = accent.hsl();
        let (top, bottom) = match (self.tone, dark) {
            (Tone::Tinted, _) => (p.tint.0, p.tint.1),
            (Tone::Neutral, true) => (Color::from_hsl(0.0, 0.0, 0.11), Color::from_hsl(0.0, 0.0, 0.085)),
            (Tone::Neutral, false) => (Color::from_hsl(0.0, 0.0, 0.97), Color::from_hsl(0.0, 0.0, 0.94)),
            (Tone::Black, true) => (Color::BLACK, Color::BLACK),
            (Tone::Black, false) => (Color::WHITE, Color::WHITE),
            (Tone::Vivid, true) => (Color::from_hsl(h, 0.55, 0.17), Color::from_hsl(h + 38.0, 0.55, 0.12)),
            (Tone::Vivid, false) => (Color::from_hsl(h, 0.8, 0.93), Color::from_hsl(h + 38.0, 0.75, 0.88)),
        };
        if self.tone != Tone::Tinted {
            p.solid = top.mix(bottom, 0.5).alpha(1.0);
            p.tint = (top.alpha(p.tint.0.a), bottom.alpha(p.tint.1.a));
        }
        p.rim = match self.rim {
            Rim::Subtle => p.rim,
            Rim::Strong => {
                if dark {
                    Color::WHITE.alpha(0.42)
                } else {
                    Color::BLACK.alpha(0.3)
                }
            }
            Rim::Accent => p.accent.alpha(0.85),
            Rim::None => p.rim.alpha(0.0),
        };
        if self.clear_text {
            p.dim = p.dim.alpha(0.88);
            p.faint = p.faint.alpha(0.7);
        }
        p
    }
    /// Put on the appearance of another look. What the bar tells and how it moves stay as they are.
    pub fn wear(&mut self, s: &Look) {
        *self = Look {
            theme: s.theme,
            glass: s.glass,
            tint: s.tint,
            accent: s.accent.clone(),
            tone: s.tone,
            corners: s.corners,
            rim: s.rim,
            shadow: s.shadow,
            shell: s.shell,
            align: s.align,
            gap: s.gap,
            away: s.away,
            icons: s.icons,
            spacing: s.spacing,
            zoom: s.zoom,
            mark: s.mark,
            running: s.running,
            ..self.clone()
        };
    }
    pub fn wears(&self, s: &Look) -> bool {
        let mut l = self.clone();
        l.wear(s);
        l == *self
    }
    /// The looks that come with the program, by name.
    pub fn ready() -> Vec<(&'static str, Look)> {
        let d = Look::default;
        vec![
            ("Isla", d()),
            ("Crystal", Look { tone: Tone::Neutral, tint: 0.3, rim: Rim::Strong, shadow: Shadow::Soft, ..d() }),
            ("Midnight", Look { theme: Theme::Dark, tone: Tone::Black, tint: 0.92, accent: "#a78bfa".into(), rim: Rim::Subtle, running: Running::Dot, ..d() }),
            ("Paper", Look { theme: Theme::Light, tone: Tone::Neutral, tint: 0.9, accent: "#fb923c".into(), corners: Corners::Soft, shadow: Shadow::Soft, ..d() }),
            (
                "Classic",
                Look { shell: Shell::Full, align: Align::Spread, tone: Tone::Neutral, tint: 0.8, corners: Corners::Soft, mark: Mark::Windows, running: Running::Line, gap: Room::Tight, ..d() },
            ),
            ("Pier", Look { shell: Shell::Joined, corners: Corners::Soft, icons: IconSize::Large, zoom: Zoom::Medium, running: Running::Dot, mark: Mark::Dots, gap: Room::Tight, tint: 0.5, ..d() }),
            ("Neon", Look { theme: Theme::Dark, tone: Tone::Vivid, tint: 0.8, accent: "#f472b6".into(), rim: Rim::Accent, shadow: Shadow::Strong, mark: Mark::Ring, running: Running::Line, ..d() }),
            (
                "Minimal",
                Look {
                    shell: Shell::Bare,
                    theme: Theme::Dark,
                    tone: Tone::Black,
                    tint: 0.7,
                    icons: IconSize::Small,
                    mark: Mark::Ring,
                    running: Running::Dot,
                    away: Away::Near,
                    shadow: Shadow::Soft,
                    ..d()
                },
            ),
        ]
    }
    /// One line of text that carries the appearance to somebody else.
    pub fn code(&self) -> String {
        let (mut clean, plain) = (Look::default(), Look::default());
        clean.wear(self);
        let fields = |l: &Look| match serde_json::to_value(l) {
            Ok(serde_json::Value::Object(m)) => m,
            _ => Default::default(),
        };
        let plain = fields(&plain);
        let mut own = fields(&clean);
        own.retain(|k, v| plain.get(k) != Some(v));
        format!("isla:{}", serde_json::Value::Object(own))
    }
    pub fn from_code(s: &str) -> Option<Look> {
        let mut l: Look = serde_json::from_str(s.trim().strip_prefix("isla:")?).ok()?;
        l.repair();
        Some(l)
    }
    fn repair(&mut self) {
        self.tint = if self.tint.is_finite() { self.tint.clamp(0.3, 0.95) } else { 0.62 };
        if !self.accent.is_empty() && Color::parse(&self.accent).is_none() {
            self.accent.clear();
        }
        if self.words.chars().count() > 40 {
            self.words = self.words.chars().take(40).collect();
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub magnify: bool,
    pub labels: bool,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Programs whose icons stay in quick settings while the others are on the bar. See `tray_key`.
    pub tray_off: Vec<String>,
    /// The order given to the background icons by dragging them, by `tray_key`.
    pub tray_order: Vec<String>,
    /// How many background icons the bar shows before the rest goes to quick settings.
    pub tray_most: usize,
    /// How many apps the screen time island shows.
    pub screen_apps: usize,
    /// Show the start of the last note on the bar.
    pub note_preview: bool,
}

/// What a program with an icon in the notification area goes by: the name of its file. The folder of some changes with
/// every update.
pub fn tray_key(program: &str) -> String {
    program.rsplit('\\').next().unwrap_or(program).to_lowercase()
}
impl Bar {
    /// Swap an island with its neighbour.
    pub fn shift(&mut self, i: Island, right: bool) {
        let Some(at) = self.order.iter().position(|o| *o == i) else { return };
        let to = if right { at + 1 } else { at.wrapping_sub(1) };
        if to < self.order.len() {
            self.order.swap(at, to);
        }
    }
    /// Put the icons of programs in the background on the bar, next to the clock, or take them off.
    pub fn switch_tray(&mut self) {
        if self.order.contains(&Island::Tray) {
            self.order.retain(|i| *i != Island::Tray);
        } else {
            let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            self.order.insert(at, Island::Tray);
        }
    }
    /// The same for the icons of one program.
    pub fn switch_tray_of(&mut self, program: &str) {
        let key = tray_key(program);
        if self.tray_has(program) {
            self.tray_off.push(key);
        } else {
            self.tray_off.retain(|k| *k != key);
        }
    }
    /// Where a program's icon goes; one that was never moved comes after those that were.
    pub fn tray_place(&self, program: &str) -> usize {
        let key = tray_key(program);
        self.tray_order.iter().position(|k| *k == key).unwrap_or(usize::MAX)
    }
    /// Move the icon `from` to where `to` is. `seen` are those on the bar, in their order.
    pub fn move_tray(&mut self, seen: &[String], from: &str, to: &str) {
        let mut order: Vec<String> = vec![];
        for k in seen {
            if !order.contains(k) {
                order.push(k.clone());
            }
        }
        let (Some(a), Some(b)) = (order.iter().position(|k| k == from), order.iter().position(|k| k == to)) else { return };
        let moved = order.remove(a);
        order.insert(b, moved);
        // Programs that are not running now keep a place, after these.
        order.extend(self.tray_order.iter().filter(|k| !seen.contains(k)).cloned());
        self.tray_order = order;
    }
    pub fn tray_has(&self, program: &str) -> bool {
        !self.tray_off.contains(&tray_key(program))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
            tone: Tone::Tinted,
            corners: Corners::Round,
            rim: Rim::Subtle,
            shadow: Shadow::Normal,
            clear_text: false,
            shell: Shell::Islands,
            align: Align::Center,
            gap: Room::Normal,
            away: Away::Normal,
            icons: IconSize::Normal,
            spacing: Room::Normal,
            zoom: Zoom::Soft,
            mark: Mark::Drops,
            running: Running::Dash,
            lift: true,
            hop: true,
            date: DateStyle::Short,
            seconds: false,
            weather: true,
            network: true,
            volume: true,
            percent: true,
            rest: Rest::Greeting,
            words: String::new(),
            music: true,
            details: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            hide: Hide::Never,
            reserve_space: true,
            magnify: true,
            labels: true,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_off: vec![],
            tray_order: vec![],
            tray_most: 24,
            screen_apps: 3,
            note_preview: true,
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// Try on another appearance. One the user has put together would be lost, so it is kept.
    pub fn wear(&mut self, s: &Look) {
        if !Look::ready().iter().any(|r| self.look.wears(&r.1)) {
            self.mine = Some(self.look.clone());
        }
        self.look.wear(s);
    }
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            mine: t.contains_key("mine").then(|| section(&t, "mine")),
        };
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        self.bar.tray_most = self.bar.tray_most.clamp(3, 40);
        self.bar.screen_apps = self.bar.screen_apps.min(8);
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.repair();
        if let Some(l) = &mut self.mine {
            l.repair();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn islands_change_places() {
        let mut b = Bar { order: vec![Island::Status, Island::Pill, Island::Apps], ..Default::default() };
        b.shift(Island::Status, false);
        b.shift(Island::Apps, true);
        assert_eq!(b.order, [Island::Status, Island::Pill, Island::Apps], "nowhere to go");
        b.shift(Island::Status, true);
        assert_eq!(b.order, [Island::Pill, Island::Status, Island::Apps]);
        b.shift(Island::Apps, false);
        assert_eq!(b.order, [Island::Pill, Island::Apps, Island::Status]);
    }
    #[test]
    fn looks_can_be_tried_on_and_given_away() {
        let mut c = Config::default();
        c.look.words = "hi".into();
        let ready = Look::ready();
        for (name, l) in &ready {
            c.wear(l);
            assert!(c.look.wears(l) && c.look.words == "hi", "{name}");
            assert_eq!(ready.iter().filter(|r| c.look.wears(&r.1)).count(), 1, "{name} is one of a kind");
            assert!(Look::from_code(&c.look.code()).unwrap().wears(l), "{name}");
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        }
        assert_eq!(c.mine, None, "nothing of the user's own to keep");
        c.look.rim = Rim::Strong;
        let own = c.look.clone();
        c.wear(&ready[0].1);
        assert_eq!(c.mine.as_ref(), Some(&own));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        assert!(Look::from_code("isla:nonsense").is_none() && Look::from_code("hello").is_none());
    }
    #[test]
    fn every_tone_can_be_read() {
        for tone in Tone::ALL {
            for h in (0..360).step_by(30) {
                for dark in [true, false] {
                    let p = Look { tone: *tone, ..Default::default() }.palette(dark, crate::color::vivid(Color::from_hsl(h as f32, 0.9, 0.4)));
                    assert!(p.text.contrast(p.solid) > 7.0, "{tone:?} {h} {dark}");
                }
            }
        }
    }
    #[test]
    fn icons_in_the_background_come_to_the_clock_when_asked() {
        let mut c = Config::default();
        assert!(!c.bar.order.contains(&Island::Tray));
        c.bar.switch_tray();
        assert!(c.bar.order.windows(2).any(|w| w == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.switch_tray();
        assert_eq!(c, Config::default());
    }
    #[test]
    fn icons_in_the_background_go_where_they_are_dragged() {
        let mut c = Config::default();
        let seen: Vec<String> = ["a.exe", "b.exe", "c.exe"].map(String::from).to_vec();
        c.bar.move_tray(&seen, "c.exe", "a.exe");
        assert_eq!(c.bar.tray_order, ["c.exe", "a.exe", "b.exe"]);
        assert!(c.bar.tray_place(r"C:\x\C.exe") < c.bar.tray_place("a.exe") && c.bar.tray_place("new.exe") == usize::MAX);
        // One that is closed keeps its entry.
        c.bar.move_tray(&["a.exe".into(), "b.exe".into()], "b.exe", "a.exe");
        assert_eq!(c.bar.tray_order, ["b.exe", "a.exe", "c.exe"]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn a_program_stays_off_the_bar_after_its_update() {
        let mut c = Config::default();
        c.bar.switch_tray_of(r"C:\Apps\Chat\app-1.0.1\Chat.exe");
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(!c.bar.tray_has(r"C:\Apps\Chat\app-1.0.2\chat.exe") && c.bar.tray_has(r"C:\Apps\Mail\mail.exe"));
        c.bar.switch_tray_of(r"C:\Apps\Chat\app-1.0.2\chat.exe");
        assert!(c.bar.tray_off.is_empty());
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
    }
}
