use std::{
    fs::File,
    io::{Read, Write},
    os::windows::{io::FromRawHandle, process::CommandExt},
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::*, Storage::FileSystem::*, System::Pipes::*};
fn dir() -> PathBuf {
    std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("SvaraAI")
}
#[tauri::command]
pub fn has_model() -> bool {
    dir()
        .join("model.gguf")
        .metadata()
        .is_ok_and(|m| m.len() == 1280835840)
        && dir().join("llama-completion.exe").is_file()
}
#[tauri::command]
pub async fn rewrite(text: String, output: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || run(text, output))
        .await
        .map_err(|e| e.to_string())?
}
fn run(text: String, output: String) -> Result<String, String> {
    if !has_model() {
        return Err("Keep the SvaraAI folder next to Svara.exe.".into());
    }
    if text.chars().count() > 2000 || text.trim().is_empty() {
        return Err("Use a shorter passage (up to 2,000 characters).".into());
    }
    use sha2::{Digest, Sha256};
    for item in include_str!("../assets/ai.sha256").lines() {
        let (hash, name) = item.split_once(' ').unwrap();
        let buf = std::fs::read(dir().join(name)).map_err(|e| e.to_string())?;
        if format!("{:x}", Sha256::digest(buf)) != hash {
            return Err("Check the SvaraAI installation.".into());
        }
    }
    let style=match output.as_str(){"en"=>"Write ONLY natural English. Translate all Hindi into English.","native"=>"Keep the same language and script as the input.",_=>"Write ONLY natural Hinglish in Latin letters. Keep Hindi grammar, English terms and names. Example: Kal meeting 5 baje kar do. Never use Devanagari."};
    let prompt=format!("<|im_start|>system\n{}\n{style}<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n",include_str!("../assets/prompt.txt"),text.replace("<|","").replace("|>",""));
    let name = format!(
        r"\\.\pipe\svara-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
    let h = unsafe {
        CreateNamedPipeW(
            wide.as_ptr(),
            PIPE_ACCESS_OUTBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            65536,
            0,
            0,
            std::ptr::null(),
        )
    };
    if h == INVALID_HANDLE_VALUE {
        return Err("Could not open local text pipe".into());
    }
    let mut pipe = unsafe { File::from_raw_handle(h) };
    let mut child = Command::new(dir().join("llama-completion.exe"))
        .current_dir(dir())
        .creation_flags(0x08000000)
        .args([
            "--offline",
            "-m",
            "model.gguf",
            "--no-conversation",
            "--no-display-prompt",
            "--no-escape",
            "--no-warmup",
            "--temp",
            "0",
            "-t",
            "5",
            "-c",
            "3072",
            "-n",
            "320",
            "-f",
            &name,
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let clock = Instant::now();
    loop {
        let mut pid = 0;
        if unsafe {
            ConnectNamedPipe(h, std::ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED
        } {
            if unsafe { GetNamedPipeClientProcessId(h, &mut pid) } == 0
                || pid != child.id()
                || pipe.write_all(prompt.as_bytes()).is_err()
            {
                let _ = child.kill();
                return Err("Could not pass text to the local model".into());
            }
            break;
        }
        if child.try_wait().ok().flatten().is_some() || clock.elapsed().as_secs() > 6 {
            let _ = child.kill();
            return Err("Local model did not start".into());
        }
        thread::sleep(Duration::from_millis(10))
    }
    drop(pipe);
    let mut stdout = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut v = String::new();
        let _ = stdout.read_to_string(&mut v);
        v
    });
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if clock.elapsed().as_secs() > 55 {
            let _ = child.kill();
            return Err("Draft took too long. Try a shorter message.".into());
        }
        thread::sleep(Duration::from_millis(40))
    }
    let v = reader.join().unwrap_or_default();
    let reply = v
        .split("[end of text]")
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches('"')
        .trim();
    if reply.is_empty() || reply.contains("<think>") || reply.contains("<|") {
        return Err("No usable draft. Try again.".into());
    }
    Ok(reply.into())
}
