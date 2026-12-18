# Svara for Windows

<img src="ui/logo.png" width="76" alt="Svara">

Offline dictation for people who switch between Hindi and English mid-sentence. A Rust and Tauri 2 desktop app with a floating preview, speech endpoint detection, personal dictionary and optional local editing.

**Private beta 0.5.0** · Windows 10/11 x64 · [हिंदी गाइड](GUIDE.hi.md)

## First run

Launch Svara.exe with WebView2 installed and microphone access enabled. The embedded engine works immediately. Select **Hindi + English** and **Hinglish · ABC** for Roman Hindi, or choose **As spoken** before recording for native script. Use **English** as the input for English-only audio. **English · AI** is a separate translation option.

Press **Ctrl + Alt + Space** once to start and again to finish. Alternatively import a clip up to 30 seconds and 12 MB. Check Original and Clean. For example, “मुझे मुझे कल की meeting शाम पांच बजे रखनी है” can become “Mujhe kal ki meeting shaam 5 baje rakhni hai.” Clean removes common fillers and repetitions, applies dictionary replacements and formats times. Clear input may remain unchanged. Select AI Rewrite for deeper editing.

## Choose an engine

| Mode | Local components | Use |
| --- | --- | --- |
| Apex · Roman | [Whisper Hindi2Hinglish Apex](https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Apex), [Q5_1 weights](https://huggingface.co/voquill/whisper-hindi2hinglish-apex-ggml), [whisper.cpp b5130](https://github.com/ggml-org/whisper.cpp/releases/tag/b5130) | Default for mixed speech with the 624 MB model installed. Original is already Roman. Higher CPU cost. |
| Akshar · Lite | [AksharSTT V4](https://huggingface.co/byteknotlabs/AksharSTT-V4), Needle 3.3.3 | Embedded 29.5 MB model. Fast dictation, English-only and native script. Also used when Apex is absent. |
| AI Rewrite | [Qwen3.5 2B Q4_K_M](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF), [llama.cpp b13418](https://github.com/ggml-org/llama.cpp/releases/tag/b13418) | Optional 1.28 GB model for rewriting and translation. Review names, numbers, negation and intent. |

Settings → Hindi + English switches engines. Select the mode before recording. Restart after adding model folders. If an installed pack fails verification, reinstall it or choose Lite.

## Build and install

Install Rust stable MSVC, Visual Studio C++ Build Tools, Windows SDK and WebView2. Run from this checkout on Windows x64. Prebuilt frontend assets are included.

```powershell
cargo test --release --locked
cargo build --release --locked
# Optional one-time downloads with PowerShell 7
pwsh -File ./Install-Pack.ps1 -Pack Speech
pwsh -File ./Install-Pack.ps1 -Pack AI
./target/release/svara.exe
```

To use another executable directory, pass `-Destination 'C:\Apps\Svara'` to each installer. The script verifies archive, runtime and model SHA-256 hashes. Keep SvaraSpeech and SvaraAI beside the executable. The large packs are excluded from Git. Downloads require internet access. Dictation and rewriting run locally without API keys.

## Hands-free

Start in an empty local note with **Preview only**. Enable **Use Play / Pause**, position the cursor, tap once and speak after Listening appears. The detector waits through short thinking pauses. Tap again or use Esc to cancel. Adjust the pause and preview durations before trying **Insert + press Enter**. Enter may send a message immediately. Avoid terminals and command fields. The destination controls what Enter does. AI drafts require review.

Windows shares the media command across keyboards, headsets and media apps. Svara tries to pause playing browser media when it receives the button. Browser playback state changes alone never start recording. If Windows routes the button elsewhere, use the keyboard shortcut. Closing the window minimizes to tray. Use **Quit Svara** to exit.

## Implementation and verification

- `src/main.rs` and `endpoint.rs` handle CPAL capture, resampling, WebRTC VAD and pause detection. Manual capture lasts up to 30 seconds, hands-free up to three minutes in chunks.
- `src/engine.rs` loads the embedded Needle engine. `src/apex.rs` pipes mono 16 kHz WAV to a local process. Microphone audio is not saved by the app.
- `ui/refine.js` handles deterministic cleanup. `src/rewrite.rs` runs the prompt in `assets/prompt.txt`. Keep input under 2,000 characters. Long generations can truncate.
- `src/hotkey.rs`, `src/browser.rs` and `ui/hud.js` handle system controls, focus checks and preview. History is off by default. Enabled history stores up to 50 original transcripts in WebView2 local storage. Settings, dictionary and history lack separate encryption. Clear history explicitly.
- For audio fixture tests set SVARA_PCM to an absolute path containing spoken English as mono 16 kHz little-endian float32 PCM before running cargo test. For a manual regression test import a short Hindi clip with both engines, check the output script, then enable hands-free and pause a playing video on screen. Recording should stay idle.
- One 6.4-second Hindi FLEURS sample yielded “aadhe gantik” with Lite and “aadhe ghante” with Apex. Apex still misheard “tahalna” as “kahlana”. Full-context inference took about 20–25 seconds during local CPU testing. This single clip cannot establish overall accuracy or typical latency.

See [developer notes and credits](GUIDE.hi.md#developer-notes) and [third-party notices](assets/). This is an unsigned personal beta. Check model and runtime terms before redistribution. No license for public reuse of the application code has been granted.
