//! The user's own programs the bar knows how to talk to: Rastro, Capto and Lightning Note.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Rastro,
    Capto,
    Notes,
}
impl Tool {
    pub const ALL: [Tool; 3] = [Tool::Rastro, Tool::Capto, Tool::Notes];
    pub fn name(self) -> &'static str {
        match self {
            Tool::Rastro => "Rastro",
            Tool::Capto => "Capto",
            Tool::Notes => "Lightning Note",
        }
    }
}

/// The programs that are installed, with the file that starts each.
#[derive(Clone, Default)]
pub struct Found(Vec<(Tool, String)>);
impl Found {
    pub fn look() -> Found {
        let var = |v: &str| std::env::var_os(v).map(PathBuf::from).unwrap_or_default();
        let (local, roaming) = (var("LOCALAPPDATA"), var("APPDATA"));
        let places = |t: Tool| match t {
            Tool::Rastro => vec![roaming.join(r"Microsoft\Windows\Start Menu\Programs\Rastro.lnk"), PathBuf::from(r"F:\apps\Rastro\Rastro.exe")],
            Tool::Capto => vec![local.join(r"Programs\Capto\Capto.exe")],
            Tool::Notes => vec![local.join(r"Programs\Lightning Note\Lightning Note.exe")],
        };
        Found(Tool::ALL.into_iter().filter_map(|t| Some((t, places(t).into_iter().find(|p| p.is_file())?.to_string_lossy().into_owned()))).collect())
    }
    /// For pictures of the panels, with nothing of the user in them.
    pub fn demo() -> Found {
        Found(Tool::ALL.into_iter().map(|t| (t, format!("{}.exe", t.name()))).collect())
    }
    pub fn all(&self) -> &[(Tool, String)] {
        &self.0
    }
    pub fn path(&self, tool: Tool) -> Option<&str> {
        self.0.iter().find(|t| t.0 == tool).map(|t| t.1.as_str())
    }
}

/// The ways of capturing that Capto has switched on: id and name.
pub fn capto_flows() -> Vec<(String, String)> {
    let Some(base) = std::env::var_os("APPDATA") else { return vec![] };
    let text = std::fs::read_to_string(Path::new(&base).join(r"Capto\settings.json")).unwrap_or_default();
    flows(&text)
}
fn flows(text: &str) -> Vec<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    let field = |f: &serde_json::Value, k: &str| f[k].as_str().map(str::to_owned);
    v["flows"].as_array().into_iter().flatten().filter(|f| f["on"].as_bool() != Some(false)).filter_map(|f| Some((field(f, "id")?, field(f, "name")?))).take(9).collect()
}

/// The shortcuts set in Lightning Note for a quick note and for a floating one.
pub fn note_keys() -> (String, String) {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    let text = std::fs::read_to_string(base.join(r"Lightning Note\data\lightning-note.json")).unwrap_or_default();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let key = |k: &str, or: &str| v["settings"][k].as_str().or_else(|| v[k].as_str()).unwrap_or(or).to_owned();
    (key("quickHotkey", "Ctrl+Alt+N"), key("floatHotkey", "Ctrl+Alt+F"))
}

/// One page of Lightning Note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub title: String,
    pub text: String,
    /// When it was last written in, in milliseconds.
    pub at: i64,
}
/// One capture or recording of Capto.
#[derive(Clone, Debug, PartialEq)]
pub struct Capture {
    pub file: String,
    pub thumb: String,
    pub video: bool,
    pub at: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub notes: Vec<Note>,
    pub captures: Vec<Capture>,
}

/// Follow what the programs write, and tell whenever it has changed. Their files are only read, and only when touched.
pub fn watch(tell: impl Fn(Data) + Send + 'static) {
    let Some(roaming) = std::env::var_os("APPDATA").map(PathBuf::from) else { return };
    let notes = roaming.join(r"Lightning Note\data\lightning-note.json");
    let history = roaming.join(r"Capto\history.json");
    let thumbs = roaming.join(r"Capto\thumbs");
    let _ = std::thread::Builder::new().name("tools".into()).spawn(move || {
        let mut seen = None;
        let mut data = Data::default();
        loop {
            let touched = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            let now = (touched(&notes), touched(&history));
            if seen != Some(now) {
                seen = Some(now);
                let next = Data { notes: read_notes(&std::fs::read_to_string(&notes).unwrap_or_default()), captures: read_captures(&std::fs::read_to_string(&history).unwrap_or_default(), &thumbs) };
                if next != data {
                    data = next;
                    tell(data.clone());
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
}

/// The words of a bit of HTML.
fn plain(html: &str) -> String {
    let (mut out, mut tag) = (String::new(), String::new());
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => (inside, tag) = (true, String::new()),
            '>' if inside => {
                inside = false;
                if ["br", "br/", "/div", "/p", "/li", "/h1", "/h2", "/h3"].contains(&tag.trim().to_lowercase().as_str()) {
                    out.push('\n');
                }
            }
            _ if inside => tag.push(c),
            _ => out.push(c),
        }
    }
    let out = out.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&");
    out.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

fn read_notes(json: &str) -> Vec<Note> {
    fn titles(v: &serde_json::Value, into: &mut std::collections::HashMap<String, String>) {
        for n in v.as_array().into_iter().flatten() {
            if let (Some(id), Some(title)) = (n["id"].as_str(), n["title"].as_str()) {
                into.insert(id.into(), title.into());
            }
            titles(&n["children"], into);
        }
    }
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let mut names = Default::default();
    titles(&v["tree"], &mut names);
    let mut notes: Vec<Note> = v["pages"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(id, p)| {
            // A page in the bin is in no tree.
            let title = names.get(id)?.clone();
            let items = p["items"].as_array().into_iter().flatten().filter_map(|i| i["html"].as_str());
            let todos = p["todos"].as_array().into_iter().flatten().filter_map(|t| t["text"].as_str().or_else(|| t["html"].as_str()));
            let text = p["doc"].as_str().into_iter().chain(items).chain(todos).map(plain).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
            (!text.is_empty()).then(|| Note { title, text, at: p["updated"].as_f64().unwrap_or(0.0) as i64 })
        })
        .collect();
    notes.sort_by_key(|n| -n.at);
    notes.truncate(4);
    notes
}

fn read_captures(json: &str, thumbs: &Path) -> Vec<Capture> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let mut all: Vec<Capture> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let file = c["file"].as_str()?.to_owned();
            let thumb = thumbs.join(format!("{}.jpg", c["id"].as_str()?)).to_string_lossy().into_owned();
            let video = c["kind"].as_str().is_some_and(|k| k != "image");
            Some(Capture { file, thumb, video, at: c["at"].as_f64().unwrap_or(0.0) as i64 })
        })
        .collect();
    all.sort_by_key(|c| -c.at);
    // Those deleted since are left out.
    all.into_iter().filter(|c| Path::new(&c.file).is_file()).take(6).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn notes_come_newest_first_as_plain_words() {
        let json = r#"{"tree":[{"id":"f","title":"Folder","children":[{"id":"a","title":"Old"},{"id":"b","title":"New"},{"id":"e","title":"Empty"}]}],
            "pages":{"a":{"updated":1,"items":[{"html":"one &amp; two"}]},"b":{"updated":2,"doc":"<p>first</p><div><b>second</b></div>","items":[]},
            "e":{"updated":9,"items":[]},"gone":{"updated":9,"doc":"binned"}}}"#;
        let notes = super::read_notes(json);
        assert_eq!(notes.iter().map(|n| (n.title.as_str(), n.text.as_str())).collect::<Vec<_>>(), [("New", "first\nsecond"), ("Old", "one & two")]);
        assert!(super::read_notes("broken").is_empty());
    }
    #[test]
    fn only_the_captures_that_are_on_are_offered() {
        let text = r#"{"flows":[{"id":"a","name":"Area","on":true},{"id":"b","name":"Off","on":false},{"name":"No id"}]}"#;
        assert_eq!(super::flows(text), [("a".to_owned(), "Area".to_owned())]);
        assert!(super::flows("broken").is_empty());
    }
}
