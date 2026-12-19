use super::App;
use serde_json::{Value, json};
use shock_convert_core::pdf;
use std::{
    cmp::Ordering,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub fn open(mut files: Vec<PathBuf>, print_url: bool) -> Result<(), String> {
    sort_files(&mut files);
    let dir = files[0].parent().unwrap_or(Path::new(".")).to_owned();
    super::serve(
        Arc::new(Combine {
            files: Mutex::new(files),
            dir,
            state: Mutex::default(),
        }),
        print_url,
    )
}

fn sort_files(files: &mut [PathBuf]) {
    files.sort_by(|a, b| {
        natural_cmp(
            &a.file_name().unwrap_or_default().to_string_lossy(),
            &b.file_name().unwrap_or_default().to_string_lossy(),
        )
    });
}

/// "sayfa2" < "sayfa10": sayılar sayı olarak, geri kalan büyük/küçük harf duyarsız karşılaştırılır.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut s = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        s.push(c);
                        it.next();
                    }
                    s
                };
                let (n, m) = (take(&mut x), take(&mut y));
                let (n, m) = (n.trim_start_matches('0'), m.trim_start_matches('0'));
                match n.len().cmp(&m.len()).then_with(|| n.cmp(m)) {
                    Ordering::Equal => {}
                    o => return o,
                }
            }
            (Some(c), Some(d)) => {
                match c.to_lowercase().cmp(d.to_lowercase()) {
                    Ordering::Equal => {}
                    o => return o,
                }
                x.next();
                y.next();
            }
        }
    }
}

#[derive(Default)]
struct State {
    running: bool,
    done: usize,
    output: Option<PathBuf>,
}
struct Combine {
    files: Mutex<Vec<PathBuf>>,
    dir: PathBuf,
    state: Mutex<State>,
}

fn enabled() -> bool {
    true
}

#[derive(serde::Deserialize)]
struct Request {
    ids: Vec<usize>,
    name: String,
    #[serde(default = "enabled")]
    bookmarks: bool,
    #[serde(default = "enabled")]
    forms: bool,
    #[serde(default)]
    attach_signed: bool,
}

impl Combine {
    fn start(&self, req: Request) -> Result<Value, String> {
        let name = req.name.trim();
        if name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
            || name.chars().any(char::is_control)
            || !name.to_ascii_lowercase().ends_with(".pdf")
            || name.len() <= 4
        {
            return Err("Enter a valid PDF filename.".into());
        }
        let selected = {
            let files = self.files.lock().unwrap();
            let mut seen = std::collections::HashSet::new();
            req.ids
                .into_iter()
                .map(|i| {
                    files
                        .get(i)
                        .filter(|_| seen.insert(i))
                        .cloned()
                        .ok_or("Invalid selection.")
                })
                .collect::<Result<Vec<_>, _>>()?
        };
        {
            let mut state = self.state.lock().unwrap();
            if state.running {
                return Err("Already combining.".into());
            }
            crate::job::start();
            *state = State {
                running: true,
                ..State::default()
            };
        }
        // Each HTTP request has its own thread. Progress and cancel remain available.
        let options = pdf::CombineOptions {
            bookmarks: req.bookmarks,
            forms: req.forms,
            attach_signed: req.attach_signed,
        };
        let result = pdf::combine_with(&selected, &self.dir.join(name), options, |done| {
            self.state.lock().unwrap().done = done;
            !crate::job::cancelled()
        });
        let mut state = self.state.lock().unwrap();
        state.running = false;
        state.output = result.as_ref().ok().cloned();
        result.map(|path| json!({"output":path}))
    }

    fn list(&self, add: bool) -> Result<Value, String> {
        let mut added = if add { pick()? } else { vec![] };
        sort_files(&mut added);
        let mut files = self.files.lock().unwrap();
        let first = if add { files.len() } else { 0 };
        files.extend(added);
        let rows = files
            .iter()
            .enumerate()
            .skip(first)
            .map(|(id, path)| {
                let info = pdf::inspect(path);
                json!({
                    "id": id, "name": path.file_name().unwrap_or_default().to_string_lossy(),
                    "path": path, "pages": info.as_ref().ok().map(|i| i.pages),
                    "signed": info.as_ref().is_ok_and(|i| i.signed), "error": info.err()
                })
            })
            .collect::<Vec<_>>();
        Ok(json!({"files":rows,"dir":self.dir}))
    }
}

impl App for Combine {
    fn page(&self) -> &'static str {
        include_str!("combine.html")
    }
    fn window_size(&self) -> (u32, u32) {
        (690, 735)
    }
    fn busy(&self) -> bool {
        self.state.lock().unwrap().running
    }
    fn api(&self, method: &str, path: &str, body: &[u8]) -> Option<(&'static str, Value)> {
        let result = match (method, path) {
            ("GET", "/api/state") => self.list(false),
            ("POST", "/api/add") => self.list(true),
            ("POST", "/api/start") => serde_json::from_slice(body)
                .map_err(|e| e.to_string())
                .and_then(|req| self.start(req)),
            ("GET", "/api/progress") => Ok(json!({"done":self.state.lock().unwrap().done})),
            ("POST", "/api/cancel") => {
                crate::job::cancel();
                Ok(json!({}))
            }
            ("POST", "/api/reveal") => {
                if let Some(p) = &self.state.lock().unwrap().output {
                    super::reveal(p);
                }
                Ok(json!({}))
            }
            _ => return None,
        };
        Some(("200 OK", result.unwrap_or_else(|e| json!({"error":e}))))
    }
}

#[cfg(not(windows))]
fn pick() -> Result<Vec<PathBuf>, String> {
    Err("File picker requires Windows.".into())
}

#[cfg(windows)]
fn pick() -> Result<Vec<PathBuf>, String> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut buffer = vec![0u16; 65536];
    let filter: Vec<_> = "PDF files\0*.pdf\0\0".encode_utf16().collect();
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        Flags: OFN_ALLOWMULTISELECT | OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    // Both UTF-16 buffers live until the modal dialog returns.
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        let error = unsafe { CommDlgExtendedError() };
        return if error == 0 {
            Ok(vec![])
        } else {
            Err(format!("File picker error {error}"))
        };
    }
    let mut parts = buffer
        .split(|&c| c == 0)
        .take_while(|s| !s.is_empty())
        .map(OsString::from_wide);
    let base = PathBuf::from(parts.next().ok_or("Empty selection.")?);
    let names: Vec<_> = parts.map(|p| base.join(p)).collect();
    Ok(if names.is_empty() { vec![base] } else { names })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn natural_order_and_invalid_requests() {
        let mut files = ["10.pdf", "2.pdf", "1.pdf"].map(PathBuf::from);
        sort_files(&mut files);
        assert_eq!(files, ["1.pdf", "2.pdf", "10.pdf"].map(PathBuf::from));
        let app = Combine {
            files: Mutex::new(files.to_vec()),
            dir: ".".into(),
            state: Mutex::default(),
        };
        for (name, ids) in [
            ("../out.pdf", vec![0, 1]),
            ("a.pdf", vec![0, 3]),
            ("a.pdf", vec![1, 1]),
        ] {
            assert!(
                app.start(Request {
                    name: name.into(),
                    ids,
                    bookmarks: true,
                    forms: true,
                    attach_signed: false
                })
                .is_err()
            );
        }
    }
}
