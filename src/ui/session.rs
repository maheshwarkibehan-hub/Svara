use super::*;
use windows_sys::Win32::System::{
    DataExchange::GetClipboardSequenceNumber, SystemInformation::GetLocalTime,
};
pub const MODES: [&str; 5] = [
    "Keep spoken languages",
    "Roman Hinglish",
    "Mixed script",
    "English",
    "Hindi",
];
pub const INPUTS: [&str; 3] = ["Auto detect", "Hindi + English", "English"];
pub const EXAMPLES: [&str; 5] = [
    "Keep the recogniser’s spelling and script.",
    "Kal 5 baje Anaya ko project file bhej dena.",
    "कल 5 बजे Anaya को project file भेज देना।",
    "Send Anaya the project file tomorrow at 5.",
    "कल 5 बजे Anaya को परियोजना की फ़ाइल भेज देना।",
];
#[derive(Default, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct Doc {
    pub draft: String,
    pub original: String,
    pub title: String,
    pub date: String,
    pub duration: f64,
    pub source: String,
    pub scroll: isize,
    pub mode: usize,
}
pub fn today() -> String {
    let t = unsafe {
        let mut t = SYSTEMTIME::default();
        GetLocalTime(&mut t);
        t
    };
    format!("{}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
}
impl Doc {
    pub fn new(source: &str, mode: usize) -> Self {
        let t = unsafe {
            let mut t = SYSTEMTIME::default();
            GetLocalTime(&mut t);
            t
        };
        Self {
            title: format!("{:02}:{:02}", t.wHour, t.wMinute),
            date: today(),
            source: source.into(),
            mode,
            ..Default::default()
        }
    }
    pub fn name(&self) -> String {
        if self.source == "File" || self.source == "Svara 0.5" {
            return self.title.clone();
        }
        format!(
            "{}, {}",
            if self.date == today() {
                "Today"
            } else {
                &self.date
            },
            self.title
        )
    }
}
#[derive(Default)]
pub struct Session {
    pub doc: Doc,
    pub stack: Vec<Doc>,
    pub original: bool,
    pub old: String,
    pub proposed: String,
    pub range: (usize, usize),
    pub action: usize,
    pub base: String,
    pub raw: String,
    pub seconds: f64,
    pub correction: Option<(String, String)>,
    pub last_sel: String,
    pub last_text: String,
    pub last_start: usize,
    pub input: usize,
    pub mode: usize,
    pub testing: bool,
    pub meter: [f32; 32],
    pub silent: Option<Instant>,
    pub partial: String,
    pub stable: String,
    pub destination: String,
    pub filter: Vec<usize>,
    pub offset: usize,
    pub selected: Option<usize>,
    pub tab: usize,
    pub collapsed: bool,
    pub expanded: bool,
    pub focus: usize,
    pub actions: Vec<usize>,
    pub motion: bool,
    pub high: bool,
    pub default_mic: String,
    pub import_path: Option<PathBuf>,
    pub retry: bool,
    pub partial_recovery: bool,
    pub failed: bool,
    pub restore: usize,
}
pub unsafe fn range(h: HWND) -> (usize, usize) {
    let (mut a, mut b) = (0u32, 0u32);
    SendMessageW(
        h,
        EM_GETSEL,
        &mut a as *mut _ as usize,
        &mut b as *mut _ as isize,
    );
    (a as usize, b as usize)
}
pub fn slice(s: &str, r: (usize, usize)) -> String {
    let u: Vec<_> = s.encode_utf16().collect();
    String::from_utf16_lossy(&u[r.0.min(u.len())..r.1.min(u.len())]).replace("\r\n", "\n")
}
pub fn size(s: &str) -> usize {
    s.encode_utf16().count()
}
pub unsafe fn replace(h: HWND, r: (usize, usize), s: &str) {
    SendMessageW(h, EM_SETSEL, r.0, r.1 as isize);
    SendMessageW(
        h,
        EM_REPLACESEL,
        1,
        wide(&s.replace('\n', "\r\n")).as_ptr() as isize,
    );
}
pub fn pairs(s: &str) -> Vec<(&str, &str)> {
    s.lines().filter_map(|l| l.split_once('=')).collect()
}
pub fn changed(a: &str, b: &str) -> Option<(String, String)> {
    let first = a
        .split_whitespace()
        .zip(b.split_whitespace())
        .position(|(x, y)| x != y)?;
    let (x, y) = (
        a.split_whitespace().nth(first)?,
        b.split_whitespace().nth(first)?,
    );
    let name = y.trim_matches(|c: char| !c.is_alphabetic());
    if name.chars().count() < 2
        || name.len() > 65
        || x.len() > 65
        || !name.chars().next()?.is_uppercase()
    {
        return None;
    }
    Some((
        x.trim_matches(|c: char| !c.is_alphabetic()).to_owned(),
        name.into(),
    ))
}
impl App {
    pub unsafe fn change(&mut self) {
        let text = get(self.editor);
        if self.s.original {
            return;
        }
        if self.s.doc.date.is_empty() && self.s.doc.title.is_empty() && !text.is_empty() {
            self.s.doc = Doc::new("Typed", self.p.mode)
        }
        if !self.s.last_sel.is_empty() && text != self.s.last_text {
            let a = self.s.last_start;
            let rest = size(&self.s.last_text).saturating_sub(a + size(&self.s.last_sel));
            let v = slice(&text, (a, size(&text).saturating_sub(rest).max(a)));
            if v.len() < 68
                && v.chars().count() > 1
                && v.chars().all(|c| c.is_alphabetic() || c == '-')
                && v != self.s.last_sel
            {
                self.s.correction = Some((self.s.last_sel.clone(), v))
            }
        }
        if self.s.doc.draft != text && self.status == "Copied" {
            self.status.clear()
        }
        self.s.doc.draft = text;
    }
    pub unsafe fn sync_sel(&mut self) {
        let r = range(self.editor);
        let t = get(self.editor);
        if r.0 != r.1 {
            let word = slice(&t, r);
            if word.len() < 70 && !word.contains(char::is_whitespace) {
                self.s.last_start = r.0;
                self.s.last_text = t;
                self.s.last_sel = word
            } else {
                self.s.last_sel.clear()
            }
        }
    }
    pub unsafe fn switch(&mut self, original: bool) {
        self.s.original = original;
        self.s.last_sel.clear();
        self.s.correction = None;
        SendMessageW(self.editor, EM_SETREADONLY, original as usize, 0);
        set(
            self.editor,
            if original {
                &self.s.doc.original
            } else {
                &self.s.doc.draft
            },
        );
        SendMessageW(self.editor, EM_LINESCROLL, 0, self.s.doc.scroll);
    }
    pub unsafe fn stash(&mut self) {
        self.change();
        if !self.s.doc.draft.is_empty() || !self.s.doc.original.is_empty() {
            self.s.doc.scroll = SendMessageW(self.editor, EM_GETFIRSTVISIBLELINE, 0, 0);
            self.s
                .stack
                .retain(|old| old.draft != self.s.doc.draft || old.original != self.s.doc.original);
            self.s.stack.push(std::mem::take(&mut self.s.doc))
        }
    }
    pub unsafe fn load_doc(&mut self, d: Doc) {
        self.s.retry = false;
        self.s.raw.clear();
        self.s.doc = d;
        self.switch(false);
        self.page(0);
        SetFocus(self.editor);
    }
    pub unsafe fn navigate(&mut self, n: i32) {
        if self.page == 0 {
            self.change()
        }
        self.s.focus = GetFocus() as usize;
        self.s.expanded = false;
        self.s.offset = 0;
        if n == 5 {
            self.s.input = self.p.lang;
            self.s.mode = self.p.mode;
        }
        if n == 1 || n == 2 {
            set(self.search, "");
            self.s.selected = None;
            set(self.dict, "");
            set(self.variant, "")
        }
        self.page(n);
    }
    pub unsafe fn close_panel(&mut self) {
        self.page(if self.page == 6 {
            0
        } else {
            self.s.restore as i32
        });
        let h = self.s.focus as HWND;
        if !h.is_null() && IsWindowVisible(h) != 0 {
            SetFocus(h);
        } else if self.page == 0 {
            SetFocus(self.editor);
        }
    }
    pub unsafe fn choose(&mut self, mode: usize, act: usize) {
        self.s.partial_recovery = false;
        if self.s.original || self.busy() {
            return;
        }
        let t = get(self.editor);
        if t.trim().is_empty() {
            self.status = "Write or dictate something first.".into();
            return;
        }
        let r = range(self.editor);
        self.s.range = if r.0 == r.1 { (0, size(&t)) } else { r };
        self.s.old = slice(&t, self.s.range);
        self.s.base = t;
        self.s.mode = mode;
        self.s.action = act;
        self.s.partial_recovery = false;
        self.s.raw = self.s.old.clone();
        self.page(0);
        self.polish(self.s.old.clone());
    }
    pub unsafe fn accept(&mut self) {
        let before = get(self.editor);
        if before != self.s.base || self.s.original {
            self.fail("The draft changed. Select the text and try again.".into());
            self.page(0);
            return;
        }
        let t = self.s.proposed.clone();
        replace(self.editor, self.s.range, &t);
        self.s.correction = changed(&self.s.old, &t);
        self.s.doc.draft = get(self.editor);
        if self.s.action == 3 && self.s.range == (0, size(&before)) {
            self.s.doc.mode = self.s.mode
        }
        self.page(0);
        self.status = "Change applied. Ctrl + Z to undo.".into();
        SetFocus(self.editor);
    }
    pub unsafe fn capture(&mut self, raw: String, secs: f64) {
        self.s.seconds = secs;
        self.s.raw = raw.clone();
        self.s.action = 0;
        self.s.mode = self.p.mode;
        if self.p.mode == 0 {
            emit(Polished(Ok(self.p.replace(raw))))
        } else {
            self.polish(raw)
        }
    }
    pub unsafe fn commit(&mut self, s: String) {
        if self.s.action != 0 {
            self.s.proposed = s;
            let before = &self.s.old;
            let after = &self.s.proposed;
            for (i, (v, other)) in [(before, after), (after, before)].into_iter().enumerate() {
                let hwnd = self.comparison[i];
                set(hwnd, v);
                let mut plain = [0u32; 23];
                plain[0] = 92;
                plain[1] = 12;
                SendMessageW(hwnd, WM_USER + 68, 4, plain.as_ptr() as isize);
                let (start, end) = diff_range(v, other);
                SendMessageW(hwnd, EM_SETSEL, start, end as _);
                // CHARFORMATW. Only the part between the common boundaries changes.
                let mut fmt = [0u32; 23];
                fmt[0] = 92;
                fmt[1] = 12;
                fmt[2] = if i == 0 { 8 } else { 4 };
                if start < end {
                    SendMessageW(hwnd, WM_USER + 68, 1, fmt.as_ptr() as isize);
                }
                SendMessageW(hwnd, EM_SETSEL, 0, 0);
            }
            self.stage = Idle;
            self.page(6);
            self.status = "Review before applying".into();
            return;
        }
        if self.s.import_path.is_some() || self.preview {
            self.stash();
            let mut d = Doc::new(if self.preview { "Shortcut" } else { "File" }, self.s.mode);
            if let Some(path) = self.s.import_path.take() {
                d.title = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            }
            self.s.doc = d;
            self.switch(false)
        }
        self.change();
        if self.s.doc.date.is_empty() {
            self.s.doc = Doc::new("Microphone", self.s.mode)
        }
        let d = &mut self.s.doc;
        if !d.original.is_empty() {
            d.original.push_str("\n\n")
        }
        d.original.push_str(&self.s.raw);
        d.duration += self.s.seconds;
        d.mode = self.s.mode;
        let mut scroll = POINT::default();
        SendMessageW(
            self.editor,
            WM_USER + 221,
            0,
            &mut scroll as *mut _ as isize,
        );
        let r = range(self.editor);
        let len = size(&d.draft);
        let add = if len > 0 {
            format!("\n\n{s}")
        } else {
            s.clone()
        };
        replace(self.editor, (len, len), &add);
        if r.0 != r.1 || r.1 < len {
            SendMessageW(self.editor, EM_SETSEL, r.0, r.1 as isize);
            SendMessageW(self.editor, WM_USER + 222, 0, &scroll as *const _ as isize);
        }
        d.draft = get(self.editor);
        d.scroll = SendMessageW(self.editor, EM_GETFIRSTVISIBLELINE, 0, 0);
        self.result = s;
        self.s.raw.clear();
        self.s.retry = false;
        if self.p.remember {
            self.p.docs.insert(0, d.clone());
            self.p.docs.truncate(50);
            if !self.p.save() {
                self.status = "Could not save history.".into()
            }
        }
        self.page(0);
    }
    pub unsafe fn copy_visible(&mut self) {
        let mut scroll = POINT::default();
        SendMessageW(
            self.editor,
            WM_USER + 221,
            0,
            &mut scroll as *mut _ as isize,
        );
        let r = range(self.editor);
        let seq = GetClipboardSequenceNumber();
        SendMessageW(self.editor, EM_SETSEL, 0, -1);
        SendMessageW(self.editor, WM_COPY, 0, 0);
        SendMessageW(self.editor, EM_SETSEL, r.0, r.1 as isize);
        SendMessageW(self.editor, WM_USER + 222, 0, &scroll as *const _ as isize);
        self.status = if GetClipboardSequenceNumber() != seq {
            "Copied"
        } else {
            "Clipboard unavailable. Select text and press Ctrl + C."
        }
        .into()
    }
    pub unsafe fn entry(&mut self, n: usize, delete: bool) {
        let mut list = pairs(&self.p.pairs)
            .into_iter()
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect::<Vec<_>>();
        if delete {
            if n < list.len() {
                list.remove(n);
            }
        } else {
            let a = get(self.variant);
            let b = get(self.dict);
            let b = b.trim();
            let a = if a.trim().is_empty() { b } else { a.trim() };
            if b.is_empty() || a.contains('=') || a.len() > 119 || b.len() > 119 {
                self.status = "Enter a short spelling without an equals sign.".into();
                return;
            }
            if n < list.len() {
                list.remove(n);
            }
            list.retain(|(x, _)| x.to_lowercase() != a.to_lowercase());
            list.insert(0, (a.into(), b.into()));
            if list.len() > 100 {
                self.status = "Dictionary limit is 100 entries.".into();
                return;
            }
        }
        self.p.pairs = list
            .into_iter()
            .map(|(a, b)| format!("{a}={b}\n"))
            .collect();
        self.status = if self.p.save() {
            "Dictionary updated"
        } else {
            "Could not save changes"
        }
        .into();
        self.s.selected = None;
        set(self.dict, "");
        set(self.variant, "");
        self.s.correction = None;
    }
    pub unsafe fn remember(&mut self) {
        let Some((a, b)) = self.s.correction.take() else {
            return;
        };
        set(self.variant, &a);
        set(self.dict, &b);
        self.entry(usize::MAX, false);
        self.s.last_sel.clear()
    }
    pub unsafe fn check_devices(&mut self) {
        self.devices = crate::devices();
        use cpal::traits::{DeviceTrait, HostTrait};
        self.s.default_mic = cpal::default_host()
            .default_input_device()
            .and_then(|d| d.description().ok())
            .map(|d| d.name().to_owned())
            .unwrap_or_else(|| "No microphone".into())
    }
    pub fn device(&self) -> &str {
        if self.p.device.is_empty() {
            &self.s.default_mic
        } else {
            self.devices
                .iter()
                .find(|v| v.0 == self.p.device)
                .map(|x| x.1.as_str())
                .unwrap_or("Input unavailable")
        }
    }
}

pub(super) fn diff_range(a: &str, b: &str) -> (usize, usize) {
    let start = a
        .chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .map(|(c, _)| c.len_utf16())
        .sum::<usize>();
    let end = a
        .chars()
        .rev()
        .zip(b.chars().rev())
        .take_while(|(x, y)| x == y)
        .map(|(c, _)| c.len_utf16())
        .sum::<usize>();
    (start, size(a) - end.min(size(a).min(size(b)) - start))
}
