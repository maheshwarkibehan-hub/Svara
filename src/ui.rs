use crate::{cloud, hotkey, runtime, stop};
use std::{
    cell::RefCell,
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::{Dialogs::*, EM_SETLIMITTEXT, EM_SETREADONLY, EM_SETSEL},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
mod draw;
mod session;
use session::*;
use windows_sys::Win32::UI::{
    Controls::{EM_GETFIRSTVISIBLELINE, EM_GETSEL, EM_LINESCROLL, EM_REPLACESEL},
    Input::KeyboardAndMouse::{GetFocus, GetKeyState, SetFocus},
};

pub enum Event {
    Ready,
    Bound(Option<u8>),
    InApp,
    Destination(String),
    Phrase(String, bool),
    Changed,
    Focus,
    Escape,
    Imported(f64),
    Armed(bool),
    Shortcut(bool, bool),
    StopRecording,
    Cancel,
    Listening,
    Meter(f32),
    Pause(usize),
    Thinking,
    Finished(Result<(String, f64), String>),
    Inserted(bool, bool),
    Connected(Result<(), String>),
    Polished(Result<String, String>),
    Click(i32),
    Open,
    Close,
    Tick,
}
use Event::*;
static HANDLE: AtomicUsize = AtomicUsize::new(0);
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
const SIGNAL: u32 = WM_APP + 2;
const TRAY: u32 = WM_APP + 3;
pub fn emit(e: Event) {
    EVENTS.lock().unwrap().push(e);
    unsafe {
        PostMessageW(HANDLE.load(Ordering::Acquire) as HWND, SIGNAL, 0, 0);
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
unsafe fn get(h: HWND) -> String {
    let n = GetWindowTextLengthW(h);
    let mut buf = vec![0; n as usize * 2 + 2];
    let count = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as _);
    String::from_utf16_lossy(&buf[..count as usize])
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}
unsafe fn set(h: HWND, s: &str) {
    SetWindowTextW(
        h,
        wide(&s.replace("\r\n", "\n").replace('\n', "\r\n")).as_ptr(),
    );
}
#[derive(serde::Deserialize, serde::Serialize, Default)]
#[serde(default)]
struct Prefs {
    remote: bool,
    preview_only: bool,
    pause: usize,
    binding: u8,
    shortcut_review: bool,
    headset_type_only: bool,
    remember: bool,
    history: Vec<String>,
    resume: Option<Doc>,
    docs: Vec<Doc>,
    mode: usize,
    dark: bool,
    reduce: bool,
    private: bool,
    pairs: String,
    device: String,
    lang: usize,
}
fn file() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("Svara")
        .join("native.json")
}
impl Prefs {
    fn shortcut(&self) -> String {
        format!(
            "Ctrl + Alt + {}",
            if self.binding == 32 {
                "Space".to_owned()
            } else {
                (self.binding as char).to_string()
            }
        )
    }
    fn load() -> Self {
        let mut p: Self = std::fs::read(file())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| Self {
                pause: 1,
                ..Default::default()
            });
        for d in p.docs.iter_mut().chain(p.resume.iter_mut()) {
            if d.date.is_empty() && d.source == "File" {
                d.source = "Svara 0.5".into()
            }
        }
        if !matches!(p.binding,48..=57|65..=90) {
            p.binding = 32;
        }
        p.lang %= 3;
        p.mode %= 5;
        for draft in p.history.drain(..) {
            p.docs.push(Doc {
                draft,
                title: "Previous draft".into(),
                source: "Legacy".into(),
                ..Default::default()
            })
        }
        p.pause %= PAUSES.len();
        p
    }
    fn save(&self) -> bool {
        let f = file();
        let tmp = f.with_extension("tmp");
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        serde_json::to_vec(self)
            .ok()
            .is_some_and(|b| std::fs::write(&tmp, b).is_ok() && std::fs::rename(tmp, f).is_ok())
    }
    fn language(&self) -> String {
        ["auto", "hi", "en"][self.lang].into()
    }
    fn replace(&self, mut text: String) -> String {
        for line in self.pairs.lines().take(100) {
            if let Some((a, b)) = line.split_once('=') {
                let a = a.trim();
                if !a.is_empty() && a.len() < 120 && b.len() < 120 {
                    if let Ok(re) = regex::Regex::new(&format!(r"(?i)\b{}\b", regex::escape(a))) {
                        if text.len() < 120000 {
                            text = re
                                .replace_all(&text, regex::NoExpand(b.trim()))
                                .into_owned()
                        }
                    }
                }
            }
        }
        text
    }
}
const PAUSES: [usize; 5] = [1800, 650, 3200, 5200, 0];
#[derive(Debug, PartialEq, Eq)]
enum Delivery {
    Review,
    Type,
    TypeAndEnter,
}
impl Prefs {
    fn delivery(&self, headset: bool, target: bool, seconds: f64) -> Delivery {
        if !target
            || !(0.0..1799.0).contains(&seconds)
            || seconds == 0.0
            || (if headset {
                self.preview_only
            } else {
                self.shortcut_review
            })
        {
            Delivery::Review
        } else if headset && !self.headset_type_only {
            Delivery::TypeAndEnter
        } else {
            Delivery::Type
        }
    }
}
#[derive(PartialEq, Clone, Copy)]
enum Stage {
    Idle,
    Starting,
    Live,
    Finishing,
    Writing,
    Review,
    Error,
    Sent,
    Demo,
    Sending,
    Verify,
    Import,
}
use Stage::*;
const PILL_WIDTH: i32 = 96;
const PILL_HEIGHT: i32 = 30;
struct App {
    main: HWND,
    hud: HWND,
    editor: HWND,
    comparison: [HWND; 2],
    capturing: bool,
    key: HWND,
    dict: HWND,
    variant: HWND,
    search: HWND,
    s: Session,
    announcement: HWND,
    icon: HICON,
    p: Prefs,
    page: i32,
    stage: Stage,
    status: String,
    connected: bool,
    hits: Vec<(bool, RECT, i32)>,
    hover: i32,
    preview: bool,
    target: bool,
    remote: bool,
    cancelled: bool,
    started: Instant,
    level: f32,
    remaining: usize,
    result: String,
    deadline: Option<Instant>,
    slide: Instant,
    leaving: bool,
    devices: Vec<(String, String)>,
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
unsafe fn show(w: HWND, on: bool) {
    ShowWindow(w, if on { SW_SHOWNA } else { SW_HIDE });
}
unsafe fn refresh(w: HWND) {
    InvalidateRect(w, null(), 0);
}
impl App {
    fn busy(&self) -> bool {
        matches!(
            self.stage,
            Starting | Live | Finishing | Writing | Sending | Verify | Import
        )
    }
    unsafe fn open(&self) {
        ShowWindow(self.main, SW_RESTORE);
        SetForegroundWindow(self.main);
    }
    unsafe fn page(&mut self, n: i32) {
        self.page = n;
        if n == 3 {
            self.check_devices()
        } else {
            set(self.key, "")
        }
        self.s.expanded = false;
        self.hover = 0;
        refresh(self.main);
    }
    unsafe fn overlay(&mut self) {
        self.preview = true;
        self.leaving = false;
        self.slide = Instant::now();
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi);
        let a = mi.rcWork;
        SetLayeredWindowAttributes(self.hud, 0, 0, LWA_ALPHA);
        self.size_preview((a.left + a.right) / 2, a.bottom - 27);
        SetTimer(self.main, 1, 16, None);
    }
    unsafe fn size_preview(&self, center: i32, bottom: i32) {
        let (width, height, curve) = if matches!(self.stage, Review | Error) {
            (450, 160, 46)
        } else {
            (PILL_WIDTH, PILL_HEIGHT, PILL_HEIGHT)
        };
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, curve, curve);
        if SetWindowRgn(self.hud, region, 0) == 0 {
            DeleteObject(region);
        }
        SetWindowPos(
            self.hud,
            HWND_TOPMOST,
            center - width / 2,
            bottom - height,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
    unsafe fn dismiss(&mut self) {
        self.deadline = None;
        self.target = false;
        self.remote = false;
        if self.preview {
            self.slide = Instant::now();
            self.leaving = true;
            SetTimer(self.main, 1, 16, None);
        }
        hotkey::release();
    }
    fn transition_time(&self) -> f32 {
        if !self.s.motion {
            return 1.;
        }
        (self.slide.elapsed().as_secs_f32() / if self.leaving { 0.16 } else { 0.28 }).min(1.)
    }
    unsafe fn tick(&mut self) {
        if self.preview {
            let t = self.transition_time();
            let a = if self.leaving {
                1. - t * t
            } else {
                1. - (1. - t).powi(3)
            };
            SetLayeredWindowAttributes(self.hud, 0, (255. * a) as u8, LWA_ALPHA);
            if t >= 1. && self.leaving {
                show(self.hud, false);
                self.preview = false;
                self.leaving = false;
                if !self.busy() {
                    self.stage = Idle;
                }
                self.hits.retain(|h| !h.0);
            }
            if let Some(d) = self.deadline {
                if Instant::now() >= d {
                    self.deadline = None;
                    self.dismiss()
                }
            }
            if self.preview {
                refresh(self.hud);
            }
            if t >= 1. && !self.leaving {
                if self.deadline.is_some() || self.stage == Demo {
                    SetTimer(self.main, 1, 65, None);
                } else {
                    KillTimer(self.main, 1);
                }
            }
        } else {
            KillTimer(self.main, 1);
        }
    }
    unsafe fn fail(&mut self, e: String) {
        self.s.failed = true;
        self.status = e;
        self.stage = if self.preview { Error } else { Idle };
        self.deadline = None;
    }
    unsafe fn start(&mut self, target: bool, remote: bool, hud: bool) {
        if self.busy() || self.preview || self.page == 6 {
            if hud {
                hotkey::release()
            }
            return;
        }
        if !self.connected && !self.s.testing {
            hotkey::release();
            self.s.tab = 1;
            self.s.testing = false;
            self.page(3);
            self.open();
            self.status = "Connect your Sarvam key to start dictating.".into();
            return;
        }
        self.s.failed = false;

        self.s.partial_recovery = false;
        self.s.partial.clear();
        self.s.stable.clear();
        self.s.meter.fill(0.);
        self.s.silent = None;
        self.s.retry = false;
        self.s.raw.clear();
        self.s.import_path = None;
        if self.s.original && !hud && !self.s.testing {
            self.switch(false)
        }
        self.target = target;
        self.remote = remote;
        self.cancelled = false;
        self.remaining = 0;
        self.level = 0.;
        self.stage = Starting;
        self.status = "Starting microphone…".into();
        if hud {
            self.overlay()
        }
        if let Err(e) = crate::record(
            self.p.device.clone(),
            self.p.language(),
            if self.s.testing {
                0
            } else {
                PAUSES[self.p.pause]
            },
            self.s.testing,
        ) {
            self.s.testing = false;
            self.fail(e)
        }
    }
    unsafe fn polish(&mut self, text: String) {
        if !self.connected {
            self.s.tab = 1;
            self.page(3);
            self.status = "Connect a key to polish text.".into();
            return;
        }
        self.stage = Writing;
        self.status = match self.s.action {
            1 => "Cleaning up…",
            2 => "Rewriting…",
            _ if self.s.mode >= 3 => "Translating…",
            _ => "Formatting…",
        }
        .into();
        self.cancelled = false;
        let text = self.p.replace(text);
        let mode = self.s.mode;
        let action = self.s.action;
        runtime().spawn(async move { emit(Polished(cloud::rewrite(text, mode, action).await)) });
    }
    unsafe fn send(&mut self, enter: bool) {
        self.deadline = None;
        if self.stage != Review || !self.target || self.leaving {
            return;
        }
        self.stage = Sending;
        self.status = "Checking destination…".into();
        if let Err(e) = hotkey::insert(
            self.result.clone(),
            enter && self.remote && !self.p.preview_only && !self.p.headset_type_only,
        ) {
            self.fail(e)
        }
    }
    unsafe fn handle(&mut self, e: Event) {
        let old_stage = self.stage;
        match e {
            Focus => self.sync_sel(),
            Changed => {
                self.change();
                self.s.offset = 0;
            }
            Destination(s) => self.s.destination = s,
            Imported(sec) => self.s.seconds = sec,
            Escape => {
                if self.s.expanded {
                    self.s.expanded = false
                } else if self.page >= 5 {
                    self.close_panel()
                } else if self.busy() || self.preview {
                    emit(Cancel)
                } else if self.page != 0 {
                    self.navigate(0)
                } else {
                    self.s.correction = None;
                    self.status.clear()
                }
            }
            InApp => {
                if self.stage == Live {
                    stop(false)
                } else if !self.busy() && !self.preview && self.page != 6 {
                    self.page(0);
                    self.start(false, false, false)
                }
            }
            Phrase(s, done) => {
                if self.cancelled {
                    return;
                }
                if done {
                    self.s.stable.push_str(&s);
                    self.s.stable.push(' ');
                    self.s.partial.clear()
                } else {
                    self.s.partial = s
                }
            }
            Bound(result) => {
                self.status = match result {
                    Some(k) => {
                        self.p.binding = k;
                        if self.p.save() {
                            format!("{} saved.", self.p.shortcut())
                        } else {
                            "Shortcut changed for this session only.".into()
                        }
                    }
                    None => "Shortcut unavailable. Choose another key.".into(),
                };
            }
            Ready => {
                if self.p.remote && self.connected {
                    hotkey::media(true);
                }
            }
            Armed(a) => {
                self.p.remote = a;
                self.p.save();
                self.status = if a {
                    "Headset button enabled."
                } else {
                    "Headset button off or unavailable."
                }
                .into()
            }
            Open => self.open(),
            Close => {
                set(self.key, "");
                if !self.preview && matches!(self.stage, Starting | Live | Finishing) {
                    stop(true);
                    self.cancelled = true;
                }
                show(self.main, false);
            }
            Shortcut(t, r) => self.start(t, r, true),
            StopRecording => {
                if matches!(self.stage, Starting | Live) && !self.cancelled {
                    stop(false);
                    self.stage = Finishing;
                    self.status = "Finishing transcription…".into();
                }
            }
            Listening => {
                if !self.cancelled && self.stage == Starting {
                    self.stage = Live;
                    self.status = "Listening".into();
                    self.started = Instant::now();
                }
            }
            Pause(v) => self.remaining = v,
            Meter(v) => {
                self.level = (v * 6.).min(1.);
                self.s.meter.rotate_left(1);
                self.s.meter[31] = self.level;
                if v < 0.003 {
                    self.s.silent.get_or_insert_with(Instant::now);
                } else {
                    self.s.silent = None;
                }
                if self.stage != Live {
                    return;
                }
            }
            Thinking => {
                if !self.cancelled {
                    self.stage = Finishing;
                    self.status = "Finishing transcription…".into()
                }
            }
            Cancel => {
                if !matches!(self.stage, Sending | Verify) {
                    self.cancelled = true;
                    stop(true);
                    self.status = "Cancelled".into();
                    self.s.retry = false;
                    crate::import::cancel();
                    if self.preview {
                        self.dismiss()
                    } else if !self.busy() {
                        self.stage = Idle
                    }
                }
            }
            Connected(r) => {
                self.stage = Idle;
                self.connected = cloud::connected();
                match r {
                    Ok(()) => {
                        if self.p.remote {
                            hotkey::media(true);
                        }
                        self.s.tab = 0;
                        self.page(3);
                        self.status="Key verified. Choose a shortcut and test your microphone, then open Dictation.".into()
                    }
                    Err(e) => self.fail(e),
                }
            }
            Finished(r) => {
                if self.s.testing {
                    self.s.testing = false;
                    self.stage = Idle;
                    match r {
                        Ok(_) => self.status = "Microphone test stopped. No audio uploaded.".into(),
                        Err(e) => self.fail(e),
                    }
                } else if self.cancelled {
                    self.stage = Idle
                } else {
                    match r {
                        Ok((s, secs)) if !s.is_empty() => self.capture(s, secs),
                        Ok(_) => {
                            self.stage = Idle;
                            self.dismiss()
                        }
                        Err(e) => {
                            if !self.s.stable.trim().is_empty() {
                                self.s.raw = self.s.stable.trim().to_owned();
                                self.s.partial_recovery = true;
                                self.s.action = 0;
                                self.s.retry = true;
                                self.s.seconds = 0.;
                            }
                            self.fail(e)
                        }
                    }
                }
            }
            Polished(r) => {
                if self.cancelled {
                    self.stage = Idle;
                } else {
                    match r {
                        Err(e) => {
                            self.s.retry = true;
                            self.fail(e)
                        }
                        Ok(s) => {
                            self.status = "Draft ready".into();
                            self.s.retry = false;
                            self.commit(s.replace("\r\n", "\n"));
                            if self.preview {
                                self.stage = Review;
                                match self.p.delivery(self.remote, self.target, self.s.seconds) {
                                    Delivery::TypeAndEnter => self.send(true),
                                    Delivery::Type => self.send(false),
                                    Delivery::Review => {}
                                }
                            } else {
                                self.stage = Idle;
                            }
                        }
                    }
                }
            }
            Inserted(ok, sent) => {
                if ok {
                    self.stage = Sent;
                    self.status = if sent {
                        "Inserted · Enter pressed"
                    } else {
                        "Text inserted"
                    }
                    .into();
                    self.dismiss();
                } else {
                    self.fail("Could not verify insertion. Check the field before copying.".into())
                }
            }
            Tick => {
                self.tick();
                return;
            }
            Click(n) => self.click(n),
        }
        if self.preview
            && !self.leaving
            && matches!(old_stage, Review | Error) != matches!(self.stage, Review | Error)
        {
            let mut bounds = RECT::default();
            GetWindowRect(self.hud, &mut bounds);
            self.size_preview((bounds.left + bounds.right) / 2, bounds.bottom);
        }
        if old_stage != self.stage || self.s.failed {
            set(self.announcement, &self.status);
            windows_sys::Win32::UI::Accessibility::NotifyWinEvent(0x8019, self.announcement, -4, 0);
        }

        if IsWindowVisible(self.main) != 0 {
            refresh(self.main)
        }
        if self.preview {
            refresh(self.hud)
        }
    }

    unsafe fn click(&mut self, n: i32) {
        self.capturing = false;
        if n == 88 && !self.busy() {
            self.capturing = true;
            self.status = "Press A–Z, 0–9 or Space. Esc cancels.".into();
            return;
        }
        if n == 121 {
            self.status.clear();
            self.s.failed = false;
            return;
        }
        if n == 99 || (n == 20 && self.stage == Demo) {
            emit(Cancel);
            return;
        }
        if n == 20 && self.stage == Live {
            emit(StopRecording);
            return;
        }
        if n == 122 && self.stage == Live {
            self.cancelled = true;
            stop(true);
            self.s.tab = 0;
            self.navigate(3);
            self.status = "Recording cancelled. Check the selected microphone.".into();
            return;
        }
        if self.busy() || self.leaving {
            return;
        }
        if self.preview {
            match n {
                90 => {
                    self.dismiss();
                    self.page(if self.connected { 0 } else { 3 });
                    self.open()
                }
                91 => self.send(false),
                _ => {}
            }
            return;
        }
        self.s.failed = false;
        if !matches!(n, 75 | 76) {
            self.status.clear();
        }
        match n {
            110..=112 => {
                if let Some(d) = self.p.docs.get((n - 110) as usize).cloned() {
                    self.stash();
                    self.load_doc(d)
                }
            }
            120 => self.s.expanded = false,
            10..=14 => self.navigate(n - 10),
            20 => self.start(false, false, false),
            21 => self.copy_visible(),
            22 => self.choose(self.p.mode, 1),
            26 => self.choose(self.p.mode, 2),
            23 => {
                self.stash();
                self.load_doc(Doc::default())
            }
            27 => {
                if let Some(d) = self.s.stack.pop() {
                    self.stash();
                    self.load_doc(d)
                }
            }
            28 => {
                self.change();
                self.switch(!self.s.original)
            }
            29 => {
                self.page(0);
                SendMessageW(self.editor, WM_UNDO, 0, 0);
                self.s.correction = None;
                self.s.last_sel.clear();
                self.change();
                SetFocus(self.editor);
            }
            24 => {
                if !self.connected {
                    self.s.tab = 1;
                    self.page(3);
                    return;
                }
                let mut name = [0u16; 1024];
                let filter = wide("Audio files\0*.wav;*.mp3;*.flac;*.ogg;*.m4a;*.aac\0");
                let mut file = OPENFILENAMEW::default();
                file.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
                file.hwndOwner = self.main;
                file.lpstrFilter = filter.as_ptr();
                file.lpstrFile = name.as_mut_ptr();
                file.nMaxFile = 1024;
                file.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR;
                #[cfg(test)]
                let fixture = if crate::fixtures::active() {
                    std::env::var("SVARA_WAV").ok()
                } else {
                    None
                };
                #[cfg(not(test))]
                let fixture: Option<String> = None;
                if let Some(v) = &fixture {
                    let z = wide(v);
                    name[..z.len()].copy_from_slice(&z);
                }
                if fixture.is_some() || GetOpenFileNameW(&mut file) != 0 {
                    let path = PathBuf::from(String::from_utf16_lossy(
                        &name[..name.iter().position(|&x| x == 0).unwrap_or(1024)],
                    ));
                    self.s.partial_recovery = false;
                    self.s.import_path = Some(path.clone());
                    self.s.seconds = 0.;
                    self.s.stable.clear();
                    self.s.partial.clear();
                    self.s.raw.clear();
                    self.s.retry = false;
                    crate::import::reset();
                    self.stage = Import;
                    self.cancelled = false;
                    self.status = "Streaming clip to Sarvam…".into();
                    let lang = self.p.language();
                    std::thread::spawn(move || emit(Finished(crate::import::clip(&path, lang))));
                }
            }
            25 => {
                self.s.restore = if self.page == 8 {
                    0
                } else {
                    self.page as usize
                };
                self.navigate(5)
            }
            30 => {
                let k = get(self.key);
                set(self.key, "");
                self.stage = Verify;
                self.status = "Verifying with Sarvam…".into();
                runtime().spawn(async move { emit(Connected(cloud::connect_key(k).await)) });
            }
            31 => {
                if MessageBoxW(
                    self.main,
                    w!("Remove the Sarvam key from this PC?"),
                    w!("Remove key"),
                    MB_YESNO | MB_ICONQUESTION,
                ) != IDYES
                {
                    return;
                }
                if let Err(e) = cloud::disconnect() {
                    self.fail(e)
                } else {
                    self.connected = false;
                    self.p.remote = false;
                    hotkey::media(false);
                    self.status = "Key removed".into()
                }
            }
            32 => {
                if self.connected {
                    hotkey::media(!self.p.remote);
                } else {
                    self.status = "Connect a key first.".into()
                }
            }
            33 => {
                (self.p.preview_only, self.p.headset_type_only) =
                    match (self.p.preview_only, self.p.headset_type_only) {
                        (true, _) => (false, false),
                        (false, false) => (false, true),
                        (false, true) => (true, false),
                    };
            }
            34 => self.p.pause = [2, 0, 3, 4, 1][self.p.pause],
            35 => self.p.shortcut_review = !self.p.shortcut_review,
            36 => {
                self.p.device = self
                    .devices
                    .get(
                        self.devices
                            .iter()
                            .position(|v| v.0 == self.p.device)
                            .map_or(0, |i| i + 1),
                    )
                    .map(|x| x.0.clone())
                    .unwrap_or_default()
            }
            37 => {
                self.stage = Demo;
                self.overlay();
                self.deadline = Some(Instant::now() + Duration::from_secs(5))
            }
            38 => self.entry(self.s.selected.unwrap_or(usize::MAX), false),
            39 => {
                if let Some(i) = self.s.selected {
                    self.entry(i, true)
                }
            }
            40 => self.p.remember = !self.p.remember,
            41 => {
                if MessageBoxW(
                    self.main,
                    w!("Delete saved drafts from this PC?"),
                    w!("Clear history"),
                    MB_YESNO | MB_ICONQUESTION,
                ) == IDYES
                {
                    self.p.docs.clear();
                    self.s.offset = 0;
                }
            }
            42 => self.s.offset = self.s.offset.saturating_sub(1),
            43 => self.s.offset += 1,
            44 => self.p.private = !self.p.private,
            45 => self.p.dark = !self.p.dark,
            46 => self.p.reduce = !self.p.reduce,
            47 => {
                self.s.testing = true;
                self.start(false, false, false)
            }
            48 => self.remember(),
            49 => {
                self.s.correction = None;
                self.s.last_sel.clear()
            }
            50..=59 => {
                if let Some(&idx) = self.s.filter.get((n - 50) as usize) {
                    if self.page == 1 {
                        let d = self.p.docs[idx].clone();
                        self.stash();
                        self.load_doc(d)
                    } else if let Some((a, b)) = pairs(&self.p.pairs).get(idx) {
                        self.s.selected = Some(idx);
                        set(self.variant, a);
                        set(self.dict, b);
                        SetFocus(self.dict);
                    }
                }
            }
            60..=64 => self.s.mode = (n - 60) as usize,
            65 => self.s.input = (self.s.input + 1) % 3,
            66 => {
                self.p.lang = self.s.input;
                self.p.mode = self.s.mode;
                self.close_panel();
            }
            67 => self.choose(self.s.mode, 3),
            68 => self.close_panel(),
            69 => self.accept(),
            70..=72 => self.s.tab = (n - 70) as usize,
            73 => {
                self.s.restore = if self.page == 8 {
                    0
                } else {
                    self.page as usize
                };
                self.navigate(7)
            }
            74 | 123 => {
                self.s.tab = 0;
                self.navigate(3)
            }
            75 => {
                if self.s.action == 0 && self.s.original {
                    self.switch(false)
                }
                self.polish(self.s.raw.clone())
            }
            76 => {
                if self.s.original {
                    self.switch(false)
                }
                self.s.retry = false;
                self.s.action = 0;
                self.s.mode = 0;
                self.commit(self.s.raw.clone());
                self.stage = Idle
            }
            77 => {
                self.s.tab = 1;
                self.navigate(3)
            }
            78 => {
                self.s.restore = 0;
                self.navigate(8)
            }
            79 => {
                self.page(0);
                self.click(24)
            }
            80 => {
                let mut r = RECT::default();
                GetClientRect(self.main, &mut r);
                if r.right >= 1200 {
                    self.s.collapsed = !self.s.collapsed
                } else {
                    self.s.expanded = !self.s.expanded
                }
            }
            81 => {
                let word = slice(&get(self.editor), range(self.editor));
                self.navigate(2);
                set(self.dict, &word);
                SetFocus(self.variant);
            }
            82 => {
                self.s.selected = None;
                set(self.variant, "");
                set(self.dict, "");
                SetFocus(self.dict);
            }
            83 => {
                self.page(0);
                self.click(23)
            }
            84 => {
                self.page(0);
                self.click(27)
            }
            85 => {
                self.s.restore = 0;
                self.navigate(5)
            }
            86 => {
                self.s.tab = 2;
                self.navigate(3)
            }

            87 => {
                let opened = ShellExecuteW(
                    self.main,
                    w!("open"),
                    w!("https://indus.sarvam.ai/key-management"),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                );
                if opened as isize <= 32 {
                    self.status = "Open indus.sarvam.ai/key-management in your browser.".into();
                }
            }
            89 => {
                self.s.retry = false;
                self.s.raw.clear();
                self.status.clear()
            }
            _ => {}
        }
        if matches!(n,33..=36|40|41|44..=46|66) && !self.p.save() {
            self.status = "Unable to save settings.".into()
        }
    }
}
unsafe fn tray(h: HWND, icon: HICON, action: u32) {
    let mut data = NOTIFYICONDATAW::default();
    data.cbSize = std::mem::size_of_val(&data) as u32;
    data.hWnd = h;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY;
    data.hIcon = icon;
    let tip = wide("Svara • Voice typing");
    data.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(action, &data);
}
// Keep IME and ordinary editing in Rich Edit. Extend only its context menu.
unsafe extern "system" fn editor_menu(
    h: HWND,
    m: u32,
    w: usize,
    l: isize,
    _id: usize,
    _data: usize,
) -> isize {
    if m != WM_CONTEXTMENU {
        return DefSubclassProc(h, m, w, l);
    }
    let mut p = POINT {
        x: l as i16 as i32,
        y: (l >> 16) as i16 as i32,
    };
    if l == -1 {
        GetCaretPos(&mut p);
        p.y += 24;
        ClientToScreen(h, &mut p);
    }
    let menu = CreatePopupMenu();
    let (a, b) = range(h);
    let ro = GetWindowLongW(h, GWL_STYLE) & ES_READONLY != 0;
    let selected = a != b;
    for (cmd, name, on) in [
        (1, "Undo    Ctrl+Z", !ro && SendMessageW(h, 198, 0, 0) != 0),
        (2, "Cut    Ctrl+X", selected && !ro),
        (3, "Copy    Ctrl+C", selected),
        (4, "Paste    Ctrl+V", !ro),
        (5, "Select all    Ctrl+A", true),
        (22, "Clean up selection", selected && !ro),
        (26, "Rewrite selection", selected && !ro),
        (25, "Translate or change script…", selected && !ro),
        (81, "Add to dictionary…", selected && b - a < 100),
    ] {
        if cmd == 22 {
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        AppendMenuW(
            menu,
            if on { MF_STRING } else { MF_GRAYED },
            cmd,
            wide(name).as_ptr(),
        );
    }
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        p.x,
        p.y,
        0,
        h,
        null(),
    );
    DestroyMenu(menu);
    match cmd {
        1..=4 => {
            SendMessageW(
                h,
                [0, WM_UNDO, WM_CUT, WM_COPY, WM_PASTE][cmd as usize],
                0,
                0,
            );
        }
        5 => {
            SendMessageW(h, EM_SETSEL, 0, -1);
        }
        v if v > 5 => emit(Click(v)),
        _ => {}
    }
    0
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        #[cfg(test)]
        0x8151 => hotkey::fixture_press(w),
        WM_CLOSE => emit(Close),
        WM_ERASEBKGND => return 1,
        WM_GETMINMAXINFO => {
            let info = &mut *(l as *mut MINMAXINFO);
            info.ptMinTrackSize = POINT { x: 720, y: 630 };
        }
        WM_SIZE | WM_SETTINGCHANGE => {
            refresh(h);
            if h as usize == HANDLE.load(Ordering::Acquire) {
                PostMessageW(h, WM_APP + 9, 0, 0);
            }
        }
        m if m == WM_APP + 9 => {
            RedrawWindow(h, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
        }
        WM_DRAWITEM => {
            draw::button(&*(l as *const windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT));
            return 1;
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => return draw::field(w as HDC, l as HWND),
        WM_NOTIFY if w == 201 => {
            let n = &*(l as *const windows_sys::Win32::UI::Controls::NMHDR);
            if n.code == 0x702 {
                emit(Focus)
            }
        }
        WM_COMMAND => {
            let id = (w & 65535) as i32;
            if (w >> 16) == EN_CHANGE as usize && matches!(id, 201 | 205) {
                emit(Changed)
            } else if (w >> 16) == 0 && id > 0 && id < 200 {
                emit(Click(id))
            } else if id == 201 {
                refresh(h)
            }
        }
        WM_ACTIVATE => refresh(h),

        WM_TIMER if w == 3 => {
            KillTimer(h, 3);
            refresh(h);
        }
        WM_TIMER if w == 2 => draw::animate_hover(h),
        WM_TIMER => emit(Tick),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            APP.with(|c| {
                if let Ok(mut g) = c.try_borrow_mut() {
                    if let Some(a) = g.as_mut() {
                        a.paint(h, dc)
                    }
                }
            });
            EndPaint(h, &ps);
        }
        WM_MOUSEACTIVATE if h as usize != HANDLE.load(Ordering::Acquire) => {
            return MA_NOACTIVATE as isize
        }
        WM_MOUSEMOVE | WM_LBUTTONUP => {
            let x = l as i16 as i32;
            let y = (l >> 16) as i16 as i32;
            APP.with(|c| {
                if let Ok(mut g) = c.try_borrow_mut() {
                    if let Some(a) = g.as_mut() {
                        let id = a
                            .hits
                            .iter()
                            .rev()
                            .find(|(hud, r, _)| {
                                *hud == (h == a.hud)
                                    && x >= r.left
                                    && x < r.right
                                    && y >= r.top
                                    && y < r.bottom
                            })
                            .map_or(0, |v| v.2);
                        if id != 0 {
                            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                            if m == WM_LBUTTONUP {
                                emit(Click(id));
                            }
                        }
                        if id != a.hover {
                            a.hover = id;
                            refresh(h)
                        }
                    }
                }
            })
        }
        TRAY => {
            if l as u32 == WM_LBUTTONUP {
                emit(Open)
            } else if l as u32 == WM_RBUTTONUP {
                let menu = CreatePopupMenu();
                AppendMenuW(menu, MF_STRING, 1, w!("Open Svara"));
                AppendMenuW(menu, MF_STRING, 2, w!("Quit Svara"));
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                SetForegroundWindow(h);
                let cmd = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    0,
                    h,
                    null(),
                );
                DestroyMenu(menu);
                if cmd == 2 {
                    PostQuitMessage(0)
                } else if cmd == 1 {
                    emit(Open)
                }
            }
        }
        WM_APP => emit(Open),
        _ => return DefWindowProcW(h, m, w, l),
    }
    0
}
pub unsafe fn run() {
    let class = if cfg!(test) {
        w!("SvaraFixture06")
    } else {
        w!("SvaraNative06")
    };
    let old = FindWindowW(class, w!("Svara"));
    if !old.is_null() {
        PostMessageW(old, WM_APP, 0, 0);
        return;
    }
    let inst = GetModuleHandleW(null());
    let bytes = include_bytes!("../assets/logo.png");
    let icon = CreateIconFromResourceEx(bytes.as_ptr(), bytes.len() as _, 1, 0x30000, 40, 40, 0);
    let icon = if icon.is_null() {
        LoadIconW(inst, 1 as _)
    } else {
        icon
    };
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: inst,
        hIcon: icon,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class,
        ..Default::default()
    };
    RegisterClassW(&wc);
    let nil = null_mut();
    let style = WS_CLIPCHILDREN | WS_OVERLAPPEDWINDOW;
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 1220.min(GetSystemMetrics(SM_CXSCREEN) - 70),
        bottom: 766.min(GetSystemMetrics(SM_CYSCREEN) - 104).max(590),
    };
    AdjustWindowRect(&mut r, style, 0);
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    let main = CreateWindowExW(
        0,
        class,
        w!("Svara"),
        style,
        (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
        ((GetSystemMetrics(SM_CYSCREEN) - height) / 2).max(0),
        width,
        height,
        nil,
        nil,
        inst,
        nil,
    );
    if main.is_null() {
        return;
    }
    HANDLE.store(main as usize, Ordering::Release);
    let hud = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
        class,
        w!("Svara Preview"),
        WS_POPUP,
        0,
        0,
        PILL_WIDTH,
        PILL_HEIGHT,
        nil,
        nil,
        inst,
        nil,
    );
    let rich = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(w!("Msftedit.dll"));
    if rich.is_null() {
        MessageBoxW(
            main,
            w!("Windows Rich Edit is unavailable."),
            w!("Svara"),
            MB_OK,
        );
        return;
    }
    let font = draw::font(16, 400);
    let body = draw::font(19, 400);
    let edit = |id: usize, st: u32| {
        let h = CreateWindowExW(
            0,
            if matches!(id, 201 | 207 | 208) {
                w!("RICHEDIT50W")
            } else {
                w!("EDIT")
            },
            w!(""),
            WS_CHILD | WS_TABSTOP | st,
            0,
            0,
            10,
            10,
            main,
            id as HMENU,
            inst,
            nil,
        );
        if id == 201 {
            SendMessageW(h, WM_USER + 89, 1, 0);
        }
        SendMessageW(
            h,
            WM_SETFONT,
            if id == 201 { body } else { font } as usize,
            0,
        );
        SendMessageW(h, EM_SETLIMITTEXT, 120000, 0);
        h
    };
    let editor = edit(
        201,
        (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL) as u32 | WS_VSCROLL,
    );
    let comparison = [207, 208].map(|id| {
        edit(
            id,
            (ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY) as u32 | WS_VSCROLL,
        )
    });
    let key = edit(202, (ES_PASSWORD | ES_AUTOHSCROLL) as u32);
    let dict = edit(203, ES_AUTOHSCROLL as u32);
    let variant = edit(204, ES_AUTOHSCROLL as u32);
    let search = edit(205, ES_AUTOHSCROLL as u32);
    let announcement = CreateWindowExW(
        0,
        w!("STATIC"),
        w!(""),
        WS_CHILD | WS_VISIBLE,
        0,
        0,
        1,
        1,
        main,
        206 as _,
        inst,
        nil,
    );
    SetWindowSubclass(editor, Some(editor_menu), 1, 0);
    SendMessageW(editor, WM_USER + 69, 0, 0x80005);
    // PARAFORMAT2 (Windows SDK) with exact 30 logical pixel lines in twips.
    let mut para = [0u32; 47];
    para[0] = 188;
    para[1] = 0x100;
    para[41] = 450;
    para[42] = 4 << 16;
    SendMessageW(editor, WM_USER + 71, 0, para.as_ptr() as isize);
    {
        use windows::Win32::{System::Com::*, UI::Accessibility::*};
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let acc: windows::core::Result<IAccPropServices> =
            CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER);
        if let Ok(acc) = acc {
            for (h, name) in [
                (editor, "Dictation text"),
                (comparison[0], "Before"),
                (comparison[1], "Proposed changes"),
                (key, "Sarvam API key"),
                (dict, "Preferred spelling"),
                (variant, "Spoken variant"),
                (search, "Search"),
            ] {
                let _ = acc.SetHwndPropStr(
                    windows::Win32::Foundation::HWND(h),
                    0xfffffffc,
                    0,
                    PROPID_ACC_NAME,
                    windows::core::PCWSTR(wide(name).as_ptr()),
                );
            }
        }
    }
    let p = Prefs::load();
    let connected = cloud::connected();
    let mut a = App {
        main,
        hud,
        editor,
        comparison,
        capturing: false,
        key,
        dict,
        variant,
        search,
        announcement,
        s: Session::default(),
        icon,
        p,
        page: 0,
        stage: Idle,
        status: String::new(),
        connected,
        hits: vec![],
        hover: 0,
        preview: false,
        target: false,
        remote: false,
        cancelled: false,
        started: Instant::now(),
        level: 0.,
        remaining: 0,
        result: String::new(),
        deadline: None,
        slide: Instant::now(),
        leaving: false,
        devices: vec![],
    };
    if let Some(d) = a.p.resume.take() {
        a.load_doc(d);
        a.p.save();
    }
    a.check_devices();
    let setup = !connected;
    let binding = a.p.binding;
    if setup {
        a.s.tab = 1;
        a.page(3);
    } else {
        a.page(0);
    }
    APP.with(|c| *c.borrow_mut() = Some(a));
    tray(main, icon, NIM_ADD);
    hotkey::run(main as usize, binding);
    ShowWindow(main, SW_SHOW);
    UpdateWindow(main);
    let mut msg = MSG::default();
    SetFocus(if setup { key } else { editor });
    let mut hovered: HWND = null_mut();
    while GetMessageW(&mut msg, nil, 0, 0) > 0 {
        if msg.message == WM_KEYDOWN
            && APP.with(|c| {
                let mut app = c.borrow_mut();
                let Some(a) = app.as_mut() else { return false };
                if !a.capturing {
                    return false;
                }
                match msg.wParam {
                    27 => {
                        a.capturing = false;
                        a.status.clear();
                    }
                    k @ (32 | 48..=57 | 65..=90) => {
                        a.capturing = false;
                        if !hotkey::bind(k as u8) {
                            a.status = "Shortcut service unavailable.".into();
                        }
                    }
                    _ => {}
                }
                refresh(main);
                true
            })
        {
            continue;
        }
        if msg.message == WM_MOUSEMOVE && hovered != msg.hwnd {
            if !hovered.is_null() {
                refresh(hovered)
            }
            draw::hover(main, hovered, msg.hwnd);
            hovered = msg.hwnd;
            if GetDlgCtrlID(hovered) > 0 {
                refresh(hovered)
            }
        }
        if msg.message == SIGNAL {
            let batch = std::mem::take(&mut *EVENTS.lock().unwrap());
            APP.with(|c| {
                if let Some(a) = c.borrow_mut().as_mut() {
                    for e in batch {
                        a.handle(e)
                    }
                }
            });
        } else if msg.message == WM_KEYDOWN && msg.wParam == 27 {
            emit(Escape)
        } else if msg.message == WM_KEYDOWN && msg.wParam == 9 {
            APP.with(|c| {
                if let Some(a) = c.borrow().as_ref() {
                    let list =
                        a.s.actions
                            .iter()
                            .copied()
                            .filter(|&v| {
                                windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(
                                    v as HWND,
                                ) != 0
                            })
                            .collect::<Vec<_>>();
                    if !list.is_empty() {
                        let pos = list.iter().position(|&v| v == GetFocus() as usize);
                        let i = if GetKeyState(16) < 0 {
                            (pos.unwrap_or(0) + list.len() - 1) % list.len()
                        } else {
                            pos.map_or(0, |v| (v + 1) % list.len())
                        };
                        SetFocus(list[i] as HWND);
                        refresh(main);
                    }
                }
            });
        } else if msg.message == WM_KEYDOWN
            && msg.wParam == 13
            && GetDlgCtrlID(msg.hwnd) > 0
            && GetDlgCtrlID(msg.hwnd) < 200
        {
            if msg.lParam & (1 << 30) == 0 {
                emit(Click(GetDlgCtrlID(msg.hwnd)))
            }
        } else {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if matches!(
                msg.message,
                WM_KEYUP | WM_LBUTTONUP | WM_MOUSEWHEEL | WM_VSCROLL | WM_SETFOCUS
            ) && GetDlgCtrlID(msg.hwnd) == 201
            {
                emit(Focus)
            }
        }
    }
    stop(true);
    tray(main, icon, NIM_DELETE);
    DestroyWindow(hud);
    DestroyWindow(main);
    DeleteObject(font);
    DeleteObject(body);
}

#[cfg(test)]
mod checks;
