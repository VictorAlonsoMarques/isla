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

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_captures_that_are_on_are_offered() {
        let text = r#"{"flows":[{"id":"a","name":"Area","on":true},{"id":"b","name":"Off","on":false},{"name":"No id"}]}"#;
        assert_eq!(super::flows(text), [("a".to_owned(), "Area".to_owned())]);
        assert!(super::flows("broken").is_empty());
    }
}
