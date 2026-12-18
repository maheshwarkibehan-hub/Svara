#![windows_subsystem = "windows"]
mod apex;
mod browser;
mod endpoint;
mod engine;
mod hotkey;
mod rewrite;
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    SampleFormat,
};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager};
static ACTIVE: AtomicBool = AtomicBool::new(false);
static STOP: Mutex<Option<mpsc::Sender<bool>>> = Mutex::new(None);
#[tauri::command]
fn devices() -> Vec<(String, String)> {
    cpal::default_host()
        .input_devices()
        .map(|it| {
            it.filter_map(|d| {
                Some((
                    d.id().ok()?.to_string(),
                    d.description().ok()?.name().to_owned(),
                ))
            })
            .collect()
        })
        .unwrap_or_default()
}
#[tauri::command]
fn stop(cancel: bool) {
    if let Some(s) = STOP.lock().unwrap().take() {
        let _ = s.send(cancel);
    }
}
fn recoverable(kind: cpal::ErrorKind) -> bool {
    use cpal::ErrorKind::*;
    matches!(kind, Xrun | RealtimeDenied | DeviceChanged)
}
fn run_mic(
    win: &tauri::WebviewWindow,
    device: String,
    english: bool,
    apex: bool,
    rx: mpsc::Receiver<bool>,
    pause: usize,
) -> Result<(String, f64), String> {
    let host = cpal::default_host();
    let d = if device.is_empty() {
        host.default_input_device()
    } else {
        host.device_by_id(
            &device
                .parse()
                .map_err(|_| "Select a microphone in Settings.")?,
        )
    }
    .ok_or("No microphone found. Choose an input in Settings.")?;
    let cfg = d.default_input_config().map_err(|e| e.to_string())?;
    let channels = cfg.channels() as usize;
    let rate = cfg.sample_rate();
    let recording = Arc::new(Mutex::new(Vec::with_capacity(12 * rate as usize)));
    let out = recording.clone();
    let level = Arc::new(AtomicU32::new(0));
    let peak_out = level.clone();
    let (fault, errors) = mpsc::channel();
    let fail = move |e: cpal::Error| {
        // A Bluetooth route can report repeated discontinuities while delivering
        // audio normally. CPAL keeps these streams running.
        if !recoverable(e.kind()) {
            let _ = fault.send(e);
        }
    };
    macro_rules! open {
        ($t:ty,$factor:expr) => {
            d.build_input_stream(
                cfg.into(),
                move |input: &[$t], _| {
                    let Ok(mut data) = out.lock() else { return };
                    let mut peak = 0f32;
                    for group in input.chunks_exact(channels) {
                        if data.len() >= 180 * rate as usize {
                            break;
                        }
                        let sample = group.iter().map(|s| *s as f32).sum::<f32>()
                            / (channels as f32 * $factor);
                        peak = peak.max(sample.abs());
                        data.push(sample)
                    }
                    drop(data);
                    peak_out.fetch_max(peak.to_bits(), Ordering::Relaxed);
                },
                fail,
                None,
            )
        };
    }
    let stream = match cfg.sample_format() {
        SampleFormat::F32 => open!(f32, 1.),
        SampleFormat::I16 => open!(i16, 32768.),
        SampleFormat::I32 => open!(i32, 2147483648.),
        _ => return Err("Unsupported audio format. Choose another microphone.".into()),
    }
    .map_err(|e| format!("Microphone unavailable. Check Windows privacy settings. {e}"))?;
    stream.play().map_err(|e| e.to_string())?;
    let _ = win.emit("listening", ());
    let start = Instant::now();
    let mut ep = endpoint::Endpoint::new(pause);
    let mut offset = 0;
    let mut prev = usize::MAX;
    let limit = if pause == 0 { 30 } else { 180 };
    let mut last_activity = start;
    let mut count = 0;
    while start.elapsed() < Duration::from_secs(limit) {
        if let Ok(e) = errors.try_recv() {
            return Err(format!(
                "Microphone error ({:?}). Reconnect the input or change it in Settings.",
                e.kind()
            ));
        }
        let length = recording.lock().unwrap().len();
        if length > count {
            count = length;
            last_activity = Instant::now();
        } else if last_activity.elapsed() > Duration::from_secs(4) {
            return Err(
                "No audio packets for 4 seconds. Check the selected input in Settings.".into(),
            );
        }
        let _ = win.emit("meter", f32::from_bits(level.swap(0, Ordering::Relaxed)));
        if pause > 0 {
            let block = rate as usize / 50;
            {
                let data = recording.lock().unwrap();
                while offset + block <= data.len() {
                    let f = engine::mono16(&data[offset..offset + block], rate);
                    ep.audio(&f);
                    offset += block;
                }
            }
            if ep.last == 0 && start.elapsed().as_secs() >= 10 {
                return Err("No speech detected. Try again.".into());
            }
            if ep.finished() {
                break;
            }
            let remaining = if ep.thinking() { ep.left() } else { 0 };
            if prev != remaining {
                let _ = win.emit("pause", remaining);
                prev = remaining
            }
        }
        match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(true) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok((String::new(), 0.)),
            Ok(false) => break,
            _ => {}
        }
    }
    drop(stream);
    let _ = win.emit("thinking", ());
    let seconds = start.elapsed().as_secs_f64();
    let mut pcm = Vec::new();
    for part in recording.lock().unwrap().chunks(25 * rate as usize) {
        pcm.extend(engine::mono16(part, rate));
    }
    if pause > 0 {
        if ep.last == 0 {
            return Err("No speech detected.".into());
        }
        pcm.truncate((ep.last + 14) * 320);
    }
    let mut sentences = Vec::new();
    let mut from = 0;
    for end in ep.cuts.into_iter().chain(Some(pcm.len())) {
        if end > pcm.len() || end <= from {
            continue;
        }
        let part = &pcm[from..end];
        if part.len() >= 4800 {
            sentences.push(engine::recognize(part, english, apex)?)
        }
        from = end;
    }
    if sentences.is_empty() {
        return Err("No speech detected.".into());
    }
    Ok((sentences.join(" "), seconds.min(limit as f64)))
}
#[tauri::command]
fn record(
    window: tauri::WebviewWindow,
    device: String,
    english: bool,
    apex: bool,
    pause: usize,
) -> Result<(), String> {
    if ACTIVE.swap(true, Ordering::SeqCst) {
        return Err("Already listening".into());
    }
    let (tx, rx) = mpsc::channel();
    *STOP.lock().unwrap() = Some(tx);
    std::thread::spawn(move || {
        let result = run_mic(&window, device, english, apex, rx, pause);
        STOP.lock().unwrap().take();
        ACTIVE.store(false, Ordering::SeqCst);
        let _ = window.emit("finished", result);
    });
    Ok(())
}
#[tauri::command]
async fn decode(request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("Expected PCM".into());
    };
    if bytes.len() > 1920000 {
        return Err("Choose a clip under 30 seconds.".into());
    }
    let pcm = bytes
        .chunks_exact(4)
        .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
        .collect::<Vec<_>>();
    let apex = request
        .headers()
        .get("language")
        .is_some_and(|x| x == "apex");
    let english = request.headers().get("language").is_some_and(|x| x == "en");
    tauri::async_runtime::spawn_blocking(move || engine::recognize(&pcm, english, apex))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn credits() -> String {
    format!(
        "{}\n{}\nNeedle 3.3.3\n{}",
        include_str!("../assets/Akshar-NOTICE.txt"),
        include_str!("../assets/Akshar-LICENSE.txt"),
        concat!(
            include_str!("../assets/Needle-LICENSE.txt"),
            "\n",
            include_str!("../assets/Lucide-LICENSE.txt"),
            "\n",
            include_str!("../assets/Manrope-LICENSE.txt"),
            include_str!("../assets/VAD.txt"),
            include_str!("../assets/Motion.txt"),
            include_str!("../assets/Words.txt")
        )
    )
}
fn show(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
fn main() {
    std::env::set_var("NEEDLE_TELEMETRY", "0");
    std::env::set_var("DO_NOT_TRACK", "1");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .setup(|app| {
            use tauri::{menu::MenuBuilder, tray::TrayIconBuilder};
            let menu = MenuBuilder::new(app)
                .text("open", "Open Svara")
                .text("quit", "Quit Svara")
                .build()?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Svara 0.5 • Ctrl + Alt + Space")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        ..
                    } = e
                    {
                        show(tray.app_handle())
                    }
                })
                .build(app)?;
            hotkey::run(app.handle().clone());
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                stop(true);
                let _ = w.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            devices,
            record,
            stop,
            decode,
            credits,
            hotkey::insert,
            hotkey::shortcut_ready,
            hotkey::media,
            apex::apex_ready,
            rewrite::has_model,
            rewrite::rewrite,
            hotkey::hide_hud,
            hotkey::review,
            hotkey::demo
        ])
        .run(tauri::generate_context!())
        .expect("Could not open Svara")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bluetooth_discontinuity_is_not_a_disconnect() {
        use cpal::ErrorKind::*;
        assert!(recoverable(Xrun));
        assert!(recoverable(DeviceChanged));
        assert!(recoverable(RealtimeDenied));
        assert!(!recoverable(StreamInvalidated));
        assert!(!recoverable(DeviceNotAvailable));
        assert!(!recoverable(PermissionDenied));
    }
    #[test]
    fn silent() {
        assert!(engine::recognize(&[0.; 16000], false, false).is_err());
    }
    #[test]
    fn resample() {
        assert_eq!(engine::mono16(&[0.25; 44100], 44100), vec![0.25; 16000])
    }
    #[test]
    fn engine_test() {
        if let Ok(path) = std::env::var("SVARA_PCM") {
            let data = std::fs::read(path).unwrap();
            let pcm = data
                .chunks_exact(4)
                .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
                .collect::<Vec<_>>();
            let now = Instant::now();
            let s = engine::recognize(&pcm, true, false).unwrap();
            println!("{s} {:?}", now.elapsed());
            assert!(s.len() > 5)
        }
    }
}
