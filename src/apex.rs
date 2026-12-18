use sha2::{Digest, Sha256};
use std::{
    io::Write,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::OnceLock,
    time::{Duration, Instant},
};
fn dir() -> PathBuf {
    std::env::current_exe()
        .unwrap()
        .with_file_name("SvaraSpeech")
}
#[tauri::command]
pub fn apex_ready() -> bool {
    dir()
        .join("model.bin")
        .metadata()
        .is_ok_and(|m| m.len() == 624065675)
        && include_str!("../assets/whisper.sha256")
            .lines()
            .all(|line| dir().join(line.split_once(' ').unwrap().1).is_file())
}
fn verify() -> Result<(), String> {
    static MODEL: OnceLock<()> = OnceLock::new();
    for line in include_str!("../assets/whisper.sha256").lines() {
        let (hash, name) = line.split_once(' ').unwrap();
        if name == "model.bin" && MODEL.get().is_some() {
            continue;
        }
        let mut file = std::fs::File::open(dir().join(name)).map_err(|e| e.to_string())?;
        let mut digest = Sha256::new();
        std::io::copy(&mut file, &mut digest).map_err(|e| e.to_string())?;
        if format!("{:x}", digest.finalize()) != hash {
            return Err(format!(
                "Check SvaraSpeech/{name} or select Akshar in Settings."
            ));
        }
        if name == "model.bin" {
            let _ = MODEL.set(());
        }
    }
    Ok(())
}
fn wav(samples: &[f32]) -> Vec<u8> {
    let size = (samples.len() * 2) as u32;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((size + 36).to_le_bytes());
    bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    bytes.extend(16000u32.to_le_bytes());
    bytes.extend(32000u32.to_le_bytes());
    bytes.extend(b"\x02\0\x10\0data");
    bytes.extend(size.to_le_bytes());
    for s in samples {
        bytes.extend(((s.clamp(-1., 1.) * 32767.) as i16).to_le_bytes())
    }
    bytes
}
pub fn run(samples: &[f32]) -> Result<String, String> {
    verify()?;
    let mut child = Command::new(dir().join("whisper-cli.exe"))
        .current_dir(dir())
        .creation_flags(0x08000000)
        .args([
            "-m",
            "model.bin",
            "-l",
            "hi",
            "-t",
            "5",
            "-bs",
            "1",
            "-bo",
            "1",
            "-nt",
            "-np",
            "-of",
            "transcript",
            "-f",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut pipe = child.stdin.take().unwrap();
    let bytes = wav(samples);
    let writer = std::thread::spawn(move || pipe.write_all(&bytes));
    let start = Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() > Duration::from_secs(100) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Apex timed out. Try Akshar in Settings.".into());
        }
        std::thread::sleep(Duration::from_millis(35));
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() || !matches!(writer.join(), Ok(Ok(()))) {
        return Err("Apex failed. Check SvaraSpeech or choose Akshar.".into());
    }
    let text = String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.is_empty() || text.starts_with('[') && text.ends_with(']') {
        return Err("No speech detected.".into());
    }
    Ok(text)
}
#[test]
fn header() {
    let b = wav(&[0., 1.]);
    assert_eq!(b.len(), 48);
    assert_eq!(&b[36..40], b"data");
}
