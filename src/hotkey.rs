use crate::ui::{emit, Event::*};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::*},
        Mutex,
    },
    thread,
    time::Duration,
};
use windows::{
    Foundation::TypedEventHandler,
    Media::*,
    Win32::{
        System::{Com::*, WinRT::ISystemMediaTransportControlsInterop},
        UI::Accessibility::*,
    },
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{
        GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

static THREAD: AtomicU32 = AtomicU32::new(0);
static KEY: AtomicBool = AtomicBool::new(false);
static TEXT: Mutex<Option<(String, bool)>> = Mutex::new(None);
const INSERT: u32 = WM_APP + 42;
const MEDIA: u32 = WM_APP + 43;
const RELEASE: u32 = WM_APP + 44;
const REMOTE: u32 = WM_APP + 45;
fn post(m: u32, arg: usize) -> bool {
    let t = THREAD.load(SeqCst);
    t != 0 && unsafe { PostThreadMessageW(t, m, arg, 0) != 0 }
}
#[cfg(test)]
pub fn fixture_press(id: usize) {
    assert!(crate::fixtures::active());
    post(WM_HOTKEY, id);
}
pub fn shortcut_ready() -> bool {
    KEY.load(SeqCst)
}
pub fn media(enabled: bool) -> bool {
    post(MEDIA, enabled as usize)
}
pub fn insert(text: String, send: bool) -> Result<(), String> {
    if text.trim().is_empty()
        || text.len() > 64000
        || text.chars().any(|c| c.is_control() && c != '\n')
    {
        return Err("Use Copy for this text.".into());
    }
    let mut slot = TEXT.lock().unwrap();
    if slot.is_some() {
        return Err("Insertion in progress".into());
    }
    *slot = Some((text, send));
    if !post(INSERT, 0) {
        *slot = None;
        return Err("Use Copy instead.".into());
    }
    Ok(())
}
pub fn release() {
    post(RELEASE, 0);
}
unsafe fn editable(a: &IUIAutomation) -> Option<IUIAutomationElement> {
    let el = a.GetFocusedElement().ok()?;
    if el.CurrentIsPassword().ok()?.as_bool() || !el.CurrentHasKeyboardFocus().ok()?.as_bool() {
        return None;
    }
    let t = el.CurrentControlType().ok()?;
    if t != UIA_EditControlTypeId && t != UIA_DocumentControlTypeId {
        return None;
    }
    if let Ok(p) = el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) {
        if p.CurrentIsReadOnly().ok()?.as_bool() {
            return None;
        }
    } else if t == UIA_DocumentControlTypeId {
        return None;
    }
    Some(el)
}
struct Target {
    hwnd: usize,
    el: IUIAutomationElement,
    remote: bool,
}
fn app_name(path: &str) -> String {
    let exe = path.rsplit(['\\', '/']).next().unwrap_or_default();
    let stem = exe.rsplit_once('.').map_or(exe, |(s, _)| s);
    match stem.to_ascii_lowercase().as_str() {
        "chrome" => "Google Chrome",
        "msedge" => "Microsoft Edge",
        "firefox" => "Firefox",
        "brave" => "Brave",
        "code" => "VS Code",
        "notepad" => "Notepad",
        "winword" => "Microsoft Word",
        "msedgewebview2" | "applicationframehost" | "" => "Active field",
        _ => stem,
    }
    .to_owned()
}
unsafe fn destination(hwnd: windows_sys::Win32::Foundation::HWND) -> String {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if handle.is_null() {
        return "Active field".into();
    }
    let mut path = [0u16; 1024];
    let mut size = path.len() as u32;
    let ok = QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut size);
    CloseHandle(handle);
    if ok == 0 {
        return "Active field".into();
    }
    app_name(&String::from_utf16_lossy(&path[..size as usize]))
}
// Windows may report a single press through both WM_HOTKEY and SMTC.
// Use the original event time even if looking up the target took a while.
#[derive(Default)]
struct MediaTaps(Option<u32>);
impl MediaTaps {
    fn accept(&mut self, time: u32) -> bool {
        if self.0.is_some_and(|last| time.wrapping_sub(last) < 200) {
            return false;
        }
        self.0 = Some(time);
        true
    }
}
unsafe fn focused(a: &IUIAutomation, t: &Target) -> bool {
    if GetForegroundWindow() as usize != t.hwnd {
        return false;
    }
    let Some(now) = editable(a) else { return false };
    a.CompareElements(&t.el, &now)
        .map(|v| v.as_bool())
        .unwrap_or(false)
        && GetForegroundWindow() as usize == t.hwnd
        && ![VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
            .iter()
            .any(|v| GetAsyncKeyState(*v as i32) < 0)
}
impl Target {
    unsafe fn value(&self) -> Option<String> {
        self.el
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .ok()
            .and_then(|p| p.CurrentValue().ok())
            .map(|s| s.to_string())
    }
}
unsafe fn deliver(a: &IUIAutomation, t: Target, text: String, send: bool) -> bool {
    let field_value = || t.value();
    if send && (!t.remote || !field_value().is_some_and(|s| s.is_empty())) {
        return false;
    }
    if !focused(a, &t) {
        return false;
    }
    if text.contains('\n') || text.len() > 3000 {
        // A simulated line break may submit a chat. Only set a verified empty field atomically.
        if !field_value().is_some_and(|s| s.is_empty()) {
            return false;
        }
        let Ok(p) =
            t.el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        else {
            return false;
        };
        if !focused(a, &t) || p.SetValue(&windows::core::BSTR::from(&text)).is_err() {
            return false;
        }
        if !field_value().is_some_and(|s| s.replace("\r\n", "\n") == text) {
            return false;
        }
    } else {
        let mut keys = Vec::new();
        for unit in text.encode_utf16() {
            for flag in [0, KEYEVENTF_KEYUP] {
                let mut key: INPUT = std::mem::zeroed();
                key.r#type = INPUT_KEYBOARD;
                key.Anonymous.ki.wScan = unit;
                key.Anonymous.ki.dwFlags = KEYEVENTF_UNICODE | flag;
                keys.push(key)
            }
        }
        if SendInput(
            keys.len() as u32,
            keys.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        ) != keys.len() as u32
        {
            return false;
        }
    }
    if send {
        // Never press Enter before the target reflects the complete text.
        for attempt in 0..=12 {
            if field_value().is_some_and(|s| s.replace("\r\n", "\n").trim() == text.trim()) {
                break;
            }
            if attempt == 12 || GetForegroundWindow() as usize != t.hwnd {
                return false;
            }
            thread::sleep(Duration::from_millis(20));
        }
        if !focused(a, &t) {
            return false;
        }
        let mut enter: [INPUT; 2] = std::mem::zeroed();
        for (i, k) in enter.iter_mut().enumerate() {
            k.r#type = INPUT_KEYBOARD;
            k.Anonymous.ki.wVk = VK_RETURN;
            k.Anonymous.ki.dwFlags = if i == 1 { KEYEVENTF_KEYUP } else { 0 }
        }
        return SendInput(2, enter.as_ptr(), std::mem::size_of::<INPUT>() as i32) == 2;
    }
    true
}
// Some headsets route through System Media Transport Controls rather than a virtual key.
fn transport(hwnd: windows::Win32::Foundation::HWND) -> Option<SystemMediaTransportControls> {
    let factory = windows::core::factory::<
        SystemMediaTransportControls,
        ISystemMediaTransportControlsInterop,
    >()
    .ok()?;
    let ctrl: SystemMediaTransportControls = unsafe { factory.GetForWindow(hwnd).ok()? };
    ctrl.SetIsPlayEnabled(true).ok()?;
    ctrl.SetIsPauseEnabled(true).ok()?;
    ctrl.ButtonPressed(&TypedEventHandler::<
        SystemMediaTransportControls,
        SystemMediaTransportControlsButtonPressedEventArgs,
    >::new(|_, args| {
        if let Some(e) = args.as_ref() {
            if matches!(
                e.Button()?,
                SystemMediaTransportControlsButton::Play
                    | SystemMediaTransportControlsButton::Pause
            ) {
                post(REMOTE, 0);
            }
        }
        Ok(())
    }))
    .ok()?;
    Some(ctrl)
}
const REBIND: u32 = WM_APP + 46;
pub fn bind(key: u8) -> bool {
    post(REBIND, key as usize)
}
pub fn run(main: usize, mut key: u8) {
    thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let automation: Option<IUIAutomation> =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok();
        let mut msg: MSG = std::mem::zeroed();
        let nil = std::ptr::null_mut();
        PeekMessageW(&mut msg, nil, 0, 0, PM_NOREMOVE);
        #[cfg(test)]
        let simulated = crate::fixtures::active();
        #[cfg(not(test))]
        let simulated = false;
        KEY.store(
            simulated
                || RegisterHotKey(nil, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, key as u32) != 0,
            SeqCst,
        );
        THREAD.store(GetCurrentThreadId(), SeqCst);
        emit(Ready);
        let mut target: Option<Target> = None;
        let mut taps = MediaTaps::default();
        let mut armed = simulated;
        let mut session = None;
        let mut preview = false;

        // Keep media routing attached to a tiny native window independently of editor visibility.
        let native = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            windows_sys::w!("STATIC"),
            windows_sys::w!("Svara Media"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            nil,
            nil,
            nil,
            nil,
        );
        while GetMessageW(&mut msg, nil, 0, 0) > 0 {
            if msg.message == REBIND {
                let next = msg.wParam as u8;
                if !matches!(next,32|48..=57|65..=90) {
                    continue;
                }
                let mut ok = true;
                if !simulated && (next != key || !shortcut_ready()) {
                    if shortcut_ready() {
                        UnregisterHotKey(nil, 1);
                    }
                    let register = |k: u8| {
                        RegisterHotKey(nil, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, k as u32) != 0
                    };
                    ok = register(next);
                    KEY.store(ok || register(key), SeqCst);
                }
                if ok {
                    key = next;
                }
                emit(Bound(ok.then_some(key)));
            } else if msg.message == MEDIA {
                let enable = msg.wParam != 0;
                if enable != armed {
                    if enable {
                        let ok =
                            RegisterHotKey(nil, 2, MOD_NOREPEAT, VK_MEDIA_PLAY_PAUSE as u32) != 0;
                        let ctrl = session.get_or_insert_with(|| {
                            transport(windows::Win32::Foundation::HWND(native))
                        });
                        let smtc = ctrl.as_ref().is_some_and(|c| {
                            c.SetIsEnabled(true).is_ok()
                                && c.SetPlaybackStatus(MediaPlaybackStatus::Paused).is_ok()
                        });
                        armed = ok || smtc;
                    } else {
                        UnregisterHotKey(nil, 2);
                        if let Some(Some(c)) = &session {
                            let _ = c.SetPlaybackStatus(MediaPlaybackStatus::Closed);
                            let _ = c.SetIsEnabled(false);
                        }
                        armed = false;
                    }
                }
                emit(Armed(armed));
            } else if msg.message == RELEASE {
                UnregisterHotKey(nil, 3);
                target = None;
                preview = false;
            } else if msg.message == WM_HOTKEY || msg.message == REMOTE {
                let remote = msg.message == REMOTE || msg.wParam == 2;
                if remote && (!armed || !taps.accept(msg.time)) {
                    continue;
                }
                if msg.message == WM_HOTKEY && msg.wParam == 3 {
                    crate::stop(true);
                    emit(Cancel);
                    continue;
                }
                if preview || crate::ACTIVE.load(SeqCst) {
                    // Queue behind Shortcut, including presses during microphone startup.
                    emit(StopRecording);
                    continue;
                }
                #[cfg(test)]
                if simulated {
                    preview = true;
                    emit(Destination(app_name("chrome.exe")));
                    emit(Shortcut(true, remote));
                    continue;
                }
                if remote {
                    crate::browser::pause_on_button();
                }
                let h = GetForegroundWindow();
                target = None;
                if !h.is_null() && h as usize != main {
                    target = automation
                        .as_ref()
                        .and_then(|a| editable(a))
                        .filter(|_| GetForegroundWindow() == h)
                        .map(|el| Target {
                            hwnd: h as usize,
                            el,
                            remote,
                        });
                }
                if h as usize == main && !remote {
                    emit(InApp);
                    continue;
                }
                let name = if target.is_some() {
                    destination(h)
                } else {
                    "Svara editor".into()
                };
                emit(Destination(name));
                preview = true;
                RegisterHotKey(nil, 3, MOD_NOREPEAT, VK_ESCAPE as u32);
                emit(Shortcut(target.is_some(), remote));
            } else if msg.message == INSERT {
                if let Some((text, send)) = TEXT.lock().unwrap().take() {
                    #[cfg(test)]
                    if simulated {
                        let path =
                            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
                                .join("typing.json");
                        std::fs::write(path, serde_json::to_vec(&(text, send)).unwrap()).unwrap();
                        emit(Inserted(true, send));
                        continue;
                    }
                    // Dictate into an existing message without submitting unrelated content.
                    let send = send
                        && target
                            .as_ref()
                            .is_some_and(|t| t.remote && t.value().is_some_and(|s| s.is_empty()));
                    let ok = if let (Some(a), Some(t)) = (&automation, target.take()) {
                        deliver(a, t, text, send)
                    } else {
                        false
                    };
                    emit(Inserted(ok, send));
                }
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn media_duplicates_and_second_tap() {
        let mut taps = MediaTaps::default();
        assert!(taps.accept(1000));
        assert!(!taps.accept(1060));
        assert!(taps.accept(1260));
        assert!(!taps.accept(1280));
        assert!(taps.accept(u32::MAX - 20));
        assert!(!taps.accept(30));
        assert!(taps.accept(240));
    }
    #[test]
    fn destination_uses_only_the_application() {
        assert_eq!(
            app_name(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            "Google Chrome"
        );
        assert_eq!(app_name("msedge.EXE"), "Microsoft Edge");
        assert_eq!(app_name(""), "Active field");
    }
}
