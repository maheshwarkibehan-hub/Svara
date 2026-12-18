# Svara 0.6 for Windows

A native Rust dictation editor for Windows x64. The window, editable document, history, dictionary, settings, quick guide, tray and floating recorder use Win32, RichEdit and GDI. No WebView, server process, model pack or JavaScript runtime is required.

## Start

1. Run Svara.exe. Select Settings → Input & shortcuts → Test microphone to check your device locally. Try preview shows the floating recorder without capturing audio.
2. For speech recognition and AI editing, open Settings → Writing & privacy → Get a Sarvam API key. This opens the [official dashboard](https://indus.sarvam.ai/key-management) in the default browser. Paste your own key into Svara and select Verify & save. Verification opens a speech session. Access to chat models and available credit also depend on your account. See [Sarvam's guide](https://docs.sarvam.ai/api/getting-started/quickstart).
3. Choose the writing preference at the bottom. New profiles keep the spoken languages. Select English for polished English, Roman Hinglish for Latin script or Mixed script for Devanagari with English words. The examples in this chooser are local illustrations.
4. Select Record or toggle Ctrl + Alt + Space. Stop explicitly for in-app dictation. Select a word and type over it. Remember adds an explicit whole-word replacement to Dictionary. Undo and dictionary management are separate operations.
5. Switch between Original and Draft. Select some text before Clean up, Rewrite or an output conversion to narrow the change. Review the proposal before applying it. Copy takes the visible version. Ctrl+C copies the selection. Use Tab to navigate, Enter or Space on buttons and Escape to dismiss a panel.
6. Closing the main window keeps the tray app available. Use the tray menu to quit.

## Audio and privacy

- Sarvam receives audio during cloud dictation or audio import. The speech connection uses Saaras v4 with 16 kHz mono PCM. Text actions and automatic reformats use Sarvam 105B Conversations. Usage charges and provider policies apply. There is no offline transcription fallback. The microphone test stays local.
- Windows Credential Manager holds the verified key. Settings can remove it locally. Revoke a compromised key at the provider. Local settings, dictionary and optional text history (up to 50 entries) live in %LOCALAPPDATA%\Svara\native.json as plain text. Disable history if appropriate. Svara does not save recordings or retain source audio for replay. Imported source files remain where they were.
- Import supports short WAV, MP3, FLAC, Ogg, M4A and AAC clips with a supported codec, up to 12 MB and 30 seconds. Microphone sessions are limited to 30 minutes. Check provider limits separately.
- The optional Play / Pause trigger can take over Windows media controls. Browser playback state changes alone do not start dictation. Hardware routing depends on the headset and Windows. Use Preview only for the first test. Insert + press Enter can send a message. The focus and empty-field checks deliberately exclude some applications. Copy from Svara if the target cannot be confirmed.

## Build and check

Install stable Rust for x86_64-pc-windows-msvc, Visual Studio C++ Build Tools and a Windows SDK. Run these commands from the project root in PowerShell.

~~~powershell
cargo build --locked --release
cargo test --locked --release
# Quit any running Svara instance before the interactive fixture test.
python -m pip install Pillow psutil
python -X utf8 tests/desktop.py
~~~

The executable is target/release/svara.exe. The desktop harness launches the Rust test binary in an isolated data directory and generates synthetic screenshots in target/svara-fixture-ui. The ignored desktop test is driven by that harness. Optional SVARA_WAV and SVARA_PCM environment variables enable audio fixture checks. See VALIDATION.md for what was actually tested.

This build uses a new local settings format. The source archive contains no user profile, API credentials, historical recordings or automatic 0.5 importer. Back up older drafts before changing installations.
