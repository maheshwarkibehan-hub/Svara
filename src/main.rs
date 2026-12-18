#![windows_subsystem = "windows"]
mod browser;
mod cloud;
mod endpoint;
#[cfg(test)]
mod fixtures;

mod hotkey;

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
mod import;
mod ui;
use ui::{emit, Event::*};
static ACTIVE: AtomicBool = AtomicBool::new(false);
static STOP: Mutex<Option<mpsc::Sender<bool>>> = Mutex::new(None);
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
fn stop(cancel: bool) {
    if let Some(s) = STOP.lock().unwrap().as_ref() {
        let _ = s.send(cancel);
    }
}
fn recoverable(kind: cpal::ErrorKind) -> bool {
    use cpal::ErrorKind::*;
    matches!(kind, Xrun | RealtimeDenied | DeviceChanged)
}
fn run_mic(
    device: String,
    lang: String,
    rx: mpsc::Receiver<bool>,
    pause: usize,
    test: bool,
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
    let recording = Arc::new(Mutex::new(Vec::with_capacity(rate as usize / 2)));
    let out = recording.clone();
    let level = Arc::new(AtomicU32::new(0));
    let peak_out = level.clone();
    let overflow = Arc::new(AtomicBool::new(false));
    let full = overflow.clone();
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
                        if data.len() >= rate as usize / 2 {
                            full.store(true, Ordering::Relaxed);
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
    let mut upload = if test { None } else { Some(begin(lang)?) };
    stream.play().map_err(|e| e.to_string())?;
    emit(Listening);
    let start = Instant::now();
    let mut ep = endpoint::Endpoint::new(pause);
    let mut prev = usize::MAX;
    let limit = if test { 8 } else { 1800 };
    let mut last_activity = start;
    let mut buf = Vec::with_capacity(rate as usize / 2);
    let mut pcm = Vec::with_capacity(6400);
    let block = rate as usize / 50;
    while start.elapsed() < Duration::from_secs(limit) {
        if overflow.load(Ordering::Relaxed) {
            return Err("Audio stalled. Check input and retry.".into());
        }
        if let Ok(e) = errors.try_recv() {
            return Err(format!(
                "Microphone error ({:?}). Reconnect the input or change it in Settings.",
                e.kind()
            ));
        }
        if let Some((_, task)) = upload.as_mut() {
            if task.0.is_finished() {
                return task.finish().map(|s| (s, 0.));
            }
        }
        {
            let mut data = recording.lock().unwrap();
            let len = data.len() / block * block;
            if len > 0 {
                last_activity = Instant::now();
                buf.extend(data.drain(..len));
            }
        }
        if last_activity.elapsed() > Duration::from_secs(4) {
            return Err("No audio packets. Check the input device.".into());
        }
        for frame in buf.chunks_exact(block) {
            if test {
                continue;
            }
            let (tx, task) = upload.as_mut().unwrap();
            let samples = mono16(frame);
            if pause > 0 {
                ep.audio(&samples)
            }
            for x in samples {
                pcm.extend_from_slice(&((x * 32767.) as i16).to_le_bytes())
            }
            if pcm.len() >= 3200 {
                if tx
                    .try_send(cloud::Packet::Audio(std::mem::replace(
                        &mut pcm,
                        Vec::with_capacity(3200),
                    )))
                    .is_err()
                {
                    if task.0.is_finished() {
                        return task.finish().map(|s| (s, 0.));
                    }
                    return Err("Network too slow for live audio. Please try again.".into());
                }
            }
        }
        buf.clear();
        emit(Meter(f32::from_bits(level.swap(0, Ordering::Relaxed))));
        if pause > 0 {
            if ep.finished() {
                break;
            }
            let remaining = if ep.thinking() { ep.left() } else { 0 };
            if prev != remaining {
                emit(Pause(remaining));
                prev = remaining
            }
        }
        match rx.recv_timeout(Duration::from_millis(if ep.thinking() { 20 } else { 60 })) {
            Ok(true) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok((String::new(), 0.)),
            Ok(false) => {
                // Drain audio captured since the last poll before closing the stream.
                stream.pause().ok();
                let data = recording.lock().unwrap();
                for frame in data.chunks_exact(block) {
                    let samples = mono16(frame);
                    if pause > 0 {
                        ep.audio(&samples);
                    }
                    for x in samples {
                        pcm.extend_from_slice(&((x * 32767.) as i16).to_le_bytes())
                    }
                }
                break;
            }
            _ => {}
        }
    }
    drop(stream);
    let Some((tx, mut task)) = upload else {
        return Ok((String::new(), 0.));
    };
    emit(Thinking);
    let seconds = start.elapsed().as_secs_f64();
    if pause > 0 && ep.last == 0 {
        return Err("No speech detected.".into());
    }
    for part in pcm.chunks(3200) {
        tx.try_send(cloud::Packet::Audio(part.to_vec()))
            .map_err(|_| "Audio connection interrupted.")?;
    }
    tx.try_send(cloud::Packet::End)
        .map_err(|_| "Audio connection interrupted.")?;
    while !task.0.is_finished() {
        if let Ok(true) = rx.recv_timeout(Duration::from_millis(30)) {
            return Ok((String::new(), 0.));
        }
    }
    Ok((task.finish()?, seconds))
}
fn mono16(data: &[f32]) -> [f32; 320] {
    let step = data.len() as f64 / 320.;
    std::array::from_fn(|i| {
        let a = i as f64 * step;
        let b = a + step;
        let mut sum = 0.;
        for k in a.floor() as usize..(b.ceil() as usize).min(data.len()) {
            sum += data[k] as f64 * (b.min(k as f64 + 1.) - a.max(k as f64))
        }
        (sum / step) as f32
    })
}
struct Upload(tokio::task::JoinHandle<Result<String, String>>);
impl Drop for Upload {
    fn drop(&mut self) {
        self.0.abort()
    }
}
impl Upload {
    fn finish(&mut self) -> Result<String, String> {
        runtime()
            .block_on(&mut self.0)
            .map_err(|_| "Audio session interrupted.")?
    }
}
fn begin(lang: String) -> Result<(tokio::sync::mpsc::Sender<cloud::Packet>, Upload), String> {
    let k = cloud::key()?;
    let (tx, rx) = tokio::sync::mpsc::channel(64);
    Ok((tx, Upload(runtime().spawn(cloud::stream(k, lang, rx)))))
}
fn record(device: String, lang: String, pause: usize, test: bool) -> Result<(), String> {
    #[cfg(test)]
    if crate::fixtures::active() {
        return crate::fixtures::record();
    }
    if ACTIVE.swap(true, Ordering::SeqCst) {
        return Err("Already listening".into());
    }
    let (tx, rx) = mpsc::channel();
    *STOP.lock().unwrap() = Some(tx);
    std::thread::spawn(move || {
        let result = run_mic(device, lang, rx, pause, test);
        STOP.lock().unwrap().take();
        ACTIVE.store(false, Ordering::SeqCst);
        emit(Finished(result));
    });
    Ok(())
}
fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap()
    })
}
fn main() {
    unsafe { ui::run() }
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
    fn resample() {
        for n in [160, 320, 882, 960] {
            assert_eq!(mono16(&vec![0.25; n]), [0.25; 320])
        }
    }
}
