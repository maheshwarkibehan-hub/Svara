use std::{
    fs,
    io::Read,
    os::windows::fs::OpenOptionsExt,
    sync::{Mutex, OnceLock},
};
use windows_sys::Win32::System::LibraryLoader::*;
type Decode = unsafe extern "C" fn(*const f32, i32, *const u8, *const u8, i32, *mut u8, i32) -> i32;
static ENGINE: OnceLock<Result<Mutex<Decode>, String>> = OnceLock::new();
fn load() -> Result<Mutex<Decode>, String> {
    let dir =
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Local app data missing")?)
            .join("Svara")
            .join("engine-3.3.3");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("libneedle3.dll");
    let bytes = include_bytes!("../assets/libneedle3.dll");
    if !path.exists() {
        fs::write(&path, bytes).map_err(|e| e.to_string())?
    }
    let mut file = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)
        .map_err(|e| e.to_string())?;
    let mut copy = Vec::new();
    file.read_to_end(&mut copy).map_err(|e| e.to_string())?;
    if copy != bytes.as_slice() {
        return Err(
            "Speech library failed integrity check. Remove the Svara engine cache and restart."
                .into(),
        );
    }
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        let h = LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if h.is_null() {
            return Err(format!(
                "Unable to start Needle. {}",
                std::io::Error::last_os_error()
            ));
        }
        let init: unsafe extern "C" fn(*const u8, u64) -> i32 = std::mem::transmute(
            GetProcAddress(h, c"needle_load".as_ptr().cast()).ok_or("Missing speech loader")?,
        );
        let decode: Decode = std::mem::transmute(
            GetProcAddress(h, c"needle_transcribe".as_ptr().cast())
                .ok_or("Missing speech decoder")?,
        );
        let model = include_bytes!("../assets/akshar-v4.cact");
        if init(model.as_ptr(), model.len() as u64) < 0 {
            return Err("Could not load Akshar V4".into());
        }
        Ok(Mutex::new(decode))
    }
}
pub fn recognize(samples: &[f32], english: bool, apex: bool) -> Result<String, String> {
    if !(4800..=480000).contains(&samples.len()) {
        return Err("Choose a clip between 0.3 and 30 seconds.".into());
    }
    if samples.iter().any(|x| !x.is_finite()) || !samples.iter().any(|x| x.abs() > 0.002) {
        return Err("No sound detected. Check your microphone.".into());
    }
    if apex && !english {
        return crate::apex::run(samples);
    }
    let decode = ENGINE
        .get_or_init(load)
        .as_ref()
        .map_err(Clone::clone)?
        .lock()
        .map_err(|_| "Restart Svara")?;
    let mut out = vec![0u8; 262144];
    let lang = if english { c"en" } else { c"hi" };
    let result = unsafe {
        decode(
            samples.as_ptr(),
            samples.len() as i32,
            lang.as_ptr().cast(),
            std::ptr::null(),
            0,
            out.as_mut_ptr(),
            out.len() as i32,
        )
    };
    if result < 0 {
        return Err("Unable to transcribe this clip.".into());
    }
    out.truncate(out.iter().position(|&x| x == 0).unwrap_or(out.len()));
    let v: serde_json::Value = serde_json::from_slice(&out).map_err(|e| e.to_string())?;
    let text = v["text"].as_str().unwrap_or("").trim();
    if text.is_empty() {
        Err("No speech detected. Try speaking closer to the mic.".into())
    } else {
        Ok(text.to_owned())
    }
}
// Integrate each output sample across its source interval when downsampling.
pub fn mono16(data: &[f32], rate: u32) -> Vec<f32> {
    if rate == 16000 {
        return data.to_vec();
    }
    let step = rate as f64 / 16000.;
    (0..((data.len() as f64 / step) as usize).min(480000))
        .map(|i| {
            let a = i as f64 * step;
            let b = a + step;
            let mut sum = 0.;
            for k in a.floor() as usize..(b.ceil() as usize).min(data.len()) {
                sum += data[k] as f64 * (b.min(k as f64 + 1.) - a.max(k as f64))
            }
            (sum / step) as f32
        })
        .collect()
}
