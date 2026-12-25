//! Asking the index Rastro keeps: it runs a hidden copy of Everything, which answers over `WM_COPYDATA`.
use crate::files::Hit;
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::UI::WindowsAndMessaging::*;

const ENGINE: PCWSTR = w!("EVERYTHING_TASKBAR_NOTIFICATION_(Rastro)");
const QUERY2W: usize = 18;
const NAME_AND_FOLDER: u32 = 1 | 2;
const NEWEST_FIRST: u32 = 14;
/// Enough to find the good ones among, few enough to read at once.
const ASKED: u32 = 200;
/// What programs keep for themselves and Windows' own files are of no use here.
const WITHOUT: &str = r#"!"\AppData\" !"\$Recycle.Bin\" !"\Start Menu\" !"C:\Windows\" !"\node_modules\""#;

thread_local! {
    static ANSWER: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// `None` when Rastro is not running or does not answer, so that another index can be asked.
pub fn search(query: &str, max: usize) -> Option<Vec<Hit>> {
    if query.trim().is_empty() {
        return Some(vec![]);
    }
    unsafe {
        let engine = FindWindowW(ENGINE, PCWSTR::null()).ok()?;
        // A window of our own for the answer, which only gets messages.
        let ours = CreateWindowExW(Default::default(), w!("STATIC"), None, Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).ok()?;
        SetWindowLongPtrW(ours, GWLP_WNDPROC, answer as *const () as isize);
        ANSWER.with(|a| *a.borrow_mut() = None);
        let found = ask(engine, ours, &format!("{query} {WITHOUT}"));
        let _ = DestroyWindow(ours);
        let home = std::env::var("USERPROFILE").unwrap_or_default();
        found.map(|data| best(read(&data), query, &home, max))
    }
}

unsafe fn ask(engine: HWND, ours: HWND, query: &str) -> Option<Vec<u8>> {
    let head = [ours.0 as usize as u32, 1, 0, 0, ASKED, NAME_AND_FOLDER, NEWEST_FIRST];
    let mut data: Vec<u8> = head.iter().flat_map(|n| n.to_le_bytes()).collect();
    data.extend(query.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()));
    let message = COPYDATASTRUCT { dwData: QUERY2W, cbData: data.len() as u32, lpData: data.as_mut_ptr().cast() };
    unsafe {
        SendMessageTimeoutW(engine, WM_COPYDATA, WPARAM(ours.0 as usize), LPARAM(&message as *const _ as isize), SMTO_ABORTIFHUNG, 500, None);
        let start = Instant::now();
        let mut msg = MSG::default();
        while start.elapsed() < Duration::from_millis(700) {
            // Looking for messages is what lets the answer in.
            let _ = PeekMessageW(&mut msg, Some(ours), 0, 0, PM_REMOVE);
            if let Some(found) = ANSWER.with(|a| a.borrow_mut().take()) {
                return Some(found);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    None
}

unsafe extern "system" fn answer(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_COPYDATA {
            let c = &*(l.0 as *const COPYDATASTRUCT);
            if c.dwData == 1 && !c.lpData.is_null() {
                ANSWER.with(|a| *a.borrow_mut() = Some(std::slice::from_raw_parts(c.lpData.cast::<u8>(), c.cbData as usize).to_vec()));
            }
            return LRESULT(1);
        }
        DefWindowProcW(h, msg, w, l)
    }
}

/// Five numbers, then for each item its flags and where its name and folder are.
fn read(data: &[u8]) -> Vec<Hit> {
    let number = |at: usize| data.get(at..at.checked_add(4)?).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let text = |at: &mut usize| {
        let len = number(*at)?;
        let from = *at + 4;
        let bytes = data.get(from..from.checked_add(len.checked_mul(2)?)?)?;
        *at = from + len * 2 + 2;
        Some(String::from_utf16_lossy(&bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()))
    };
    let count = number(4).unwrap_or(0).min(ASKED as usize);
    (0..count)
        .filter_map(|i| {
            let flags = number(20 + i * 8)?;
            let mut at = number(24 + i * 8)?;
            let name = text(&mut at)?;
            let folder = text(&mut at)?;
            let path = if folder.is_empty() { name.clone() } else { format!("{}\\{name}", folder.trim_end_matches('\\')) };
            Some(Hit { name, path, folder: flags & 3 != 0 })
        })
        .collect()
}

/// Names that are, or begin with, what was typed come first, then those of the user's own folders; among equals the
/// newest, which is the order they arrive in.
fn best(mut hits: Vec<Hit>, query: &str, home: &str, max: usize) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    hits.sort_by_key(|h| {
        let name = h.name.to_lowercase();
        let stem = name.rsplit_once('.').map_or(name.as_str(), |s| s.0);
        let how = if name == q || stem == q {
            0
        } else if name.starts_with(&q) {
            1
        } else {
            2
        };
        (how, home.is_empty() || !h.path.starts_with(home))
    });
    hits.truncate(max);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &str) -> Vec<u8> {
        let mut v = (t.encode_utf16().count() as u32).to_le_bytes().to_vec();
        v.extend(t.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()));
        v
    }
    #[test]
    fn an_answer_is_read_and_a_cut_one_does_no_harm() {
        let mut data: Vec<u8> = [1u32, 1, 0, 0, 14, 0, 28].iter().flat_map(|n| n.to_le_bytes()).collect();
        data.extend(text("notas.txt"));
        data.extend(text(r"C:\Docs"));
        assert_eq!(read(&data), [Hit { name: "notas.txt".into(), path: r"C:\Docs\notas.txt".into(), folder: false }]);
        for end in 0..data.len() - 2 {
            let _ = read(&data[..end]);
        }
    }
    #[test]
    fn what_was_typed_comes_first() {
        let hit = |p: &str| Hit { name: p.rsplit('\\').next().unwrap().into(), path: p.into(), folder: false };
        let found = best(vec![hit(r"D:\old notas.txt"), hit(r"D:\notas 2.txt"), hit(r"C:\Users\v\mis notas.txt"), hit(r"D:\Notas.md")], "notas", r"C:\Users\v", 3);
        assert_eq!(found.iter().map(|h| h.name.as_str()).collect::<Vec<_>>(), ["Notas.md", "notas 2.txt", "mis notas.txt"]);
    }
    /// Needs Rastro running: `cargo test -p smooth-platform rastro -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_running_rastro_answers() {
        let start = Instant::now();
        let found = search("notas", 8).expect("Rastro did not answer");
        println!("{} in {:?}", found.len(), start.elapsed());
        assert!(!found.is_empty());
    }
}
