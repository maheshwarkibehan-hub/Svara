<div align="center">

<img src="assets/logo.png" alt="Svara logo" width="88" height="88" />

# Svara

**Bas bolo.** Voice typing for Windows in Hindi, English, or Hinglish.

Turn a voice note into an editable draft, compare changes side by side, or dictate straight into another app — in a native Rust desktop app with no WebView2 or Electron overhead.

<p>
  <a href="https://github.com/maheshwarkibehan-hub/Svara/releases/latest">
    <img src="https://img.shields.io/badge/Release-v0.7.0-EE481A?style=flat-square" alt="Release v0.7.0" />
  </a>
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-201B18?style=flat-square&logo=windows&logoColor=white" alt="Windows 10 / 11 x64" />
  <img src="https://img.shields.io/badge/Built%20with-Rust%20%26%20Win32-5C2C1B?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust and Win32" />
  <a href="https://svara.maheshwarkibehan.workers.dev/">
    <img src="https://img.shields.io/badge/Film-30s%20Instrumental-C43C15?style=flat-square" alt="30s Instrumental Launch Film" />
  </a>
  <a href="GUIDE.hi.md">
    <img src="https://img.shields.io/badge/Docs-%E0%A4%B9%E0%A4%BF%E0%A4%A8%E0%A5%8D%E0%A4%A6%E0%A5%80%20%E0%A4%97%E0%A4%BE%E0%A4%87%E0%A4%A1-201B18?style=flat-square" alt="Hindi Guide" />
  </a>
</p>

<p>
  <a href="https://github.com/maheshwarkibehan-hub/Svara/releases/latest/download/Svara-Setup-x64.exe"><strong>⬇ Download Svara for Windows x64</strong></a>
  &nbsp;·&nbsp;
  <a href="https://svara.maheshwarkibehan.workers.dev/"><strong>▶ Watch Launch Film</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/maheshwarkibehan-hub/Svara/releases/latest">Release notes &amp; SHA-256</a>
  &nbsp;·&nbsp;
  <a href="GUIDE.hi.md">हिन्दी गाइड</a>
</p>

<sub>Windows 10 or 11 · Version 0.7.0 · Internet and your own Sarvam API key required for transcription and AI editing.</sub>

</div>

<br />

## Watch the launch film

A 30-second instrumental launch film showing Svara's logo, shortcut-to-dictation flow, Hinglish/English switching, and native Windows footprint.

<div align="center">
  <a href="https://svara.maheshwarkibehan.workers.dev/">
    <img src="docs/film-cover.jpg" alt="Watch the Svara 30-second instrumental launch film" width="840" />
  </a>
  <p>
    <sub>
      <a href="https://svara.maheshwarkibehan.workers.dev/"><strong>Play on web (1080p with sound)</strong></a>
      &nbsp;·&nbsp;
      <a href="https://svara.maheshwarkibehan.workers.dev/svara.mp4">Direct MP4 download</a>
    </sub>
  </p>
</div>

> **Note:** GitHub READMEs cannot auto-embed external `<video>` players directly, so clicking the cover opens the official instrumental film page with audio controls.

---

## Highlights

| Feature | Details |
| --- | --- |
| **Multilingual dictation** | Speak in Hindi, English, or Hinglish. Keep spoken languages as-is, or output polished **English**, **Roman Hinglish**, or **Mixed script** (Devanagari + English). |
| **Native Windows app** | Built in Rust with Win32, RichEdit, Direct2D, and DirectWrite (with GDI fallback). No WebView2, server process, model pack, or JavaScript runtime. |
| **Low memory footprint** | Measured **21.43 MiB** working set (**3.88 MiB** private bytes) with an empty editor in one local release test — see [VALIDATION.md](VALIDATION.md). Memory varies by session. |
| **Side-by-side review** | Compare **Original** vs **Draft**, or review **Clean up**, **Rewrite**, and output conversions before clicking **Apply**. Select text first to narrow edits. |
| **Custom dictionary** | Select a misspelled word, type over it, and click **Remember** to save an explicit whole-word replacement for future transcripts. |
| **Global shortcut & headset trigger** | Dictate anywhere with customizable `Ctrl + Alt + <key>` (default `Ctrl + Alt + Space`) or optional headset **Play / Pause** tap-to-start / tap-to-stop control. |
| **Local-first key safety** | Verified Sarvam API key is stored in **Windows Credential Manager**. No source audio is saved on disk. |

---

## Inside the app

<div align="center">
  <img src="docs/tour.gif" alt="Animated tour of Svara recording, draft, and review screens with sample text" width="840" />
  <br />
  <sub>Animated tour using synthetic sample text.</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/listening.png" alt="Svara listening view with live waveform and transcript" /><br />
      <sub><strong>Listening</strong> — live waveform and streaming transcript</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/draft.png" alt="Svara draft editor with Hindi, Hinglish, and English text" /><br />
      <sub><strong>Draft editor</strong> — switch Original/Draft, Clean up, or Rewrite</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/compare.png" alt="Svara side-by-side review changes dialog" /><br />
      <sub><strong>Review changes</strong> — compare Before vs Proposed before applying</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/dictionary.png" alt="Svara dictionary screen with preferred spelling" /><br />
      <sub><strong>Dictionary</strong> — save preferred spellings and spoken variants</sub>
    </td>
  </tr>
</table>

---

## Install & quick start

1. **Install:** Quit any running copy from the system tray, then run **`Svara-Setup-x64.exe`**. Setup adds Svara to Start and offers a desktop shortcut (default folder: `%LOCALAPPDATA%\Programs\Svara`).
   - The installer is unsigned, so Windows may show an unknown publisher warning. Compare the file hash against `SHA256SUMS.txt` on the [latest release](https://github.com/maheshwarkibehan-hub/Svara/releases/latest) before running it.
2. **Connect Sarvam:** On first launch, select **Get a Sarvam API key**, create a key in the [Sarvam dashboard](https://indus.sarvam.ai/key-management), paste it into the masked field, and click **Verify & save**. Keep your key private. Saved keys skip setup on subsequent launches.
3. **Pick your shortcut:** Under **Input & shortcuts**, click **Ctrl + Alt + Space** and press a letter, digit, or Space (`Ctrl + Alt` stays fixed; `Esc` cancels). If another app owns the shortcut, pick another key.
4. **Test your mic:** Select **Test microphone** and speak for 8 seconds — this check stays completely local and works without a key. Then open **Dictation**, select **Record**, say *"Kal meeting das baje hai"*, and stop to inspect your draft.

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/setup.png" alt="First launch Sarvam API key setup screen" /><br />
      <sub><strong>First launch</strong> — guided Sarvam API key setup</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/settings.png" alt="Dark mode Settings screen with microphone, shortcut, and headset options" /><br />
      <sub><strong>Settings (dark mode)</strong> — mic, shortcut &amp; headset controls</sub>
    </td>
  </tr>
</table>

---

## Everyday use & controls

| Action | How it works |
| --- | --- |
| **Start / stop dictation** | Click **Record** or press `Ctrl + Alt + Space` (customizable). Outside Svara, the shortcut types the completed text without pressing Enter. |
| **Floating recorder pill** | **Try preview** previews the pill without capturing audio. While listening, click the waveform to finish or press `Esc` to cancel. |
| **Output preference** | Choose **Keep spoken languages**, **English**, **Roman Hinglish**, or **Mixed script** at the bottom. Examples shown in the chooser are local illustrations. |
| **Refine drafts** | Toggle **Original** and **Draft**. Select a span before **Clean up**, **Rewrite**, or output conversion to limit the change, then review before applying. |
| **Fix & remember names** | Select a word, type over it, and click **Remember** to add a whole-word replacement to **Dictionary**. Undo and dictionary edits are separate. |
| **Copy & navigate** | **Copy** copies the visible version; `Ctrl + C` copies the selection. Use `Tab`, `Enter`/`Space`, and `Esc` to navigate and dismiss panels. |
| **Quit app** | Closing the main window keeps Svara running in the system tray. Use the tray menu to quit. |

---

## Audio, privacy & limits

- **Cloud processing:** Sarvam receives audio during cloud dictation and audio import (**Saaras v4**, 16 kHz mono PCM). Text actions and automatic reformats use **Sarvam 105B Conversations**. Usage charges and provider policies apply. There is no offline transcription fallback.
- **Local storage:** Verified API keys live in **Windows Credential Manager** (removable in Settings; revoke compromised keys at the provider). Settings, dictionary entries, and optional text history (up to 50 entries) are stored as plain text in `%LOCALAPPDATA%\Svara\native.json`. History can be disabled.
- **No audio retention:** The microphone test stays local. Svara does not save recordings or keep source audio for replay. Imported source files stay in their original location.
- **Clip & session limits:** Audio import supports **WAV, MP3, FLAC, Ogg, M4A, and AAC** (supported codecs) up to **12 MB** and **30 seconds**. Microphone sessions are capped at **30 minutes**. Check provider limits separately.
- **Headset trigger & auto-send guardrails:** The optional **Play / Pause** trigger can take over Windows media controls (tap once to start, tap again to finish immediately; `Esc` or `×` cancels). Hardware routing depends on the headset and Windows. **Stop after silence** defaults to **0.65 seconds** for new profiles (pick a longer interval for natural pauses, or **Manual stop** for button-only control). After headset dictation, **Type + press Enter** only presses Enter in a verified empty field; **Type immediately** inserts without Enter, and **Preview only** requires clicking **Insert**. Focus changes and password fields prevent delivery.

---

## Updates & removal

Quit Svara from the system tray before running a newer installer. To uninstall, open **Windows Settings → Apps → Svara → Uninstall**.

Setup preserves your profile and credentials. To remove them completely, delete your API key in **Writing & privacy** before uninstalling, and delete `%LOCALAPPDATA%\Svara` only if you no longer need your drafts or dictionary.

---

## Build & verify from source

Requires stable Rust (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools, and a Windows SDK. Run from the repository root in PowerShell:

```powershell
cargo build --locked --release
cargo test --locked --release

# Isolated UI fixture (separate window class, data directory, and simulated target)
python -m pip install Pillow psutil
python -X utf8 tests/desktop.py
```

- Release binary: `target/release/svara.exe`
- Desktop harness screenshots: `target/svara-fixture-ui` (optional `SVARA_WAV` and `SVARA_PCM` enable audio fixture checks)
- Installer: compile `installer.iss` with **Inno Setup 6** after building; output is placed in `target/installer`.
- Settings format note: this build uses a new local settings format with no automatic 0.5 importer. Back up older drafts before upgrading.

See [VALIDATION.md](VALIDATION.md) for full test coverage and what has (and has not) been validated live.

---

<div align="center">
  <sub>
    <a href="https://github.com/maheshwarkibehan-hub/Svara/releases/latest">Releases</a>
    &nbsp;·&nbsp;
    <a href="GUIDE.hi.md">हिन्दी गाइड</a>
    &nbsp;·&nbsp;
    <a href="VALIDATION.md">Validation Report</a>
    &nbsp;·&nbsp;
    <a href="https://docs.sarvam.ai/api/getting-started/quickstart">Sarvam API Quickstart</a>
  </sub>
</div>
