# Svara 0.7.0 Windows validation

- Release build and 19 Rust tests passed. The desktop harness ran the ignored fixture separately and passed setup, simulated verification, saving Ctrl + Alt + D and restoring Space, dictation, review and import.
- Inno Setup installed twice into the same temporary directory. Both runs produced a matching executable hash and Start shortcut. Uninstall removed both.
- Screenshots use fixture data. Live API calls, hardware and cross-version upgrades were not verified in this run.

# Svara 0.6 Windows validation

## What changed

- Cargo.toml, Cargo.lock, build.rs and icons/icon.ico build a Rust Win32 executable. The release no longer bundles Tauri, WebView2, JS, the offline installers or model packs.
- src/ui.rs owns the window, tray, native controls, preferences and event dispatch. src/ui/paper.rs defines the shared layout, colours and responsive controls. src/ui/draw.rs paints the floating recorder. src/ui/session.rs handles the document, undo, versions, history, review, privacy and dictionary.
- src/main.rs, src/endpoint.rs, src/hotkey.rs and src/browser.rs connect capture, speech detection, automatic delivery, system shortcut, play/pause and guarded external insertion. src/cloud.rs and src/import.rs implement streaming, text processing, credential access and local file decoding.
- src/fixtures.rs, src/protocol_tests.rs, src/ui/checks.rs and tests/desktop.py provide test coverage. The desktop fixture is only compiled into the test binary. No script feeds the production editor.

## Workflow comparison

These are counts from the controls, starting with the same text or preference. Selecting a span and typing its replacement count as two actions. They are not timed user trials.

| Task | 0.5 | 0.6 |
| --- | --- | --- |
| Fix Ananya to Anaya | 2 | 2 |
| Save that correction for later | 4 more, open dictionary, fill two fields, save | 1 more, Remember |
| Switch English output to Roman Hinglish | 2 | 3, open preferences, choose script, confirm for next dictation |
| Copy a visible clean draft | 1 | 1 |
| Use an existing clean version from Original | 2 | 2, return to Draft and Copy |
| Request an additional clean pass on Draft and copy | No equivalent review step | 3, Clean up, Apply, Copy |

The extra confirmation separates the next recording from a change to the existing document. At small sizes navigation collapses into a menu. Change review uses side-by-side or stacked content according to the available width. Writing examples are built in. Recognition confidence, audio replay and suggested alternatives are not fabricated.

## Tap and silence update

The headset button now finishes dictation on a second press. Escape and × cancel. The 650 ms setting fires after 33 consecutive unvoiced 20 ms frames following detected speech. Detection, cloud processing and delivery each take additional time. There is no review countdown. The keyboard shortcut types directly by default. Only the headset can request Enter and the insertion code verifies the empty field and reads back the completed text before sending Enter.

The desktop harness uses a separate window class and simulated Windows media events. It verified duplicate suppression, a second tap producing one draft with Enter requested, Escape cancelling the next recording and the keyboard shortcut requesting insertion without Enter. The harness intercepted delivery before any external keystrokes. A separate Rust test exercised the fast silence detector. Physical buttons and real chat delivery remain unverified.

## Evidence

- Release build passed. Eighteen Rust tests passed. One desktop test is marked ignored for command-line runs and launched separately by Python. Coverage includes Unicode selection and spelling, light/dark contrast checks, resampling, short clicks, pauses, Bluetooth discontinuity handling, audio file decoding, incomplete cloud messages and a bounded 30-minute simulated stream.
- The separate desktop run drives real Windows controls with synthetic phrases and simulated network outcomes. It exercises start, listening, silence, stop, cancellation, processing, Original and Draft, a selected change with surrounding text preserved, discard, apply, undo, explicit name learning, dictionary search and deletion, history, hidden previews, import and restoration, late edits, retry, the floating preview, privacy, guide and settings. Tab and Escape have smoke coverage. The sample includes “5” with no AM/PM and a negative instruction. These fixtures validate the UI, not a service's translation quality.
- Screenshot archive contains synthetic sessions. Captures include a 53-word bilingual document, empty editor, 2,000 words, 1366×768, 1920×1080, 960×640 and 800×640 outer windows. Images show the client area. Iteration fixed stale redraws, clipping and corrupted Hindi examples. The small settings image shows the key-management link. No personal drafts are in the archive.
- A separate release test opened a real Bluetooth microphone locally without cloud audio. The empty release measured 3.88 MiB private bytes and 21.43 MiB working set. The local microphone test measured 4.55 and 23.60 MiB. After returning to the tray the readings were 4.73 and 24.41 MiB. No child processes were observed. A second launch restored the existing window. The older running build previously showed 322.71 MiB private across its process tree with seven WebView2 children. Different sessions and workloads prevent treating that as a speedup ratio. No competitor ranking or latency promise follows from these samples.

## Remaining live checks

A valid Sarvam key with speech and chat access is needed to verify live recognition, provider errors, model availability, quotas, response latency, long prompts and translation accuracy. No personal speech was submitted. The real headset button, routing against YouTube, unplugging during capture, denied microphone permission, external focus changes and automatic Enter were not verified end to end. No message was sent. Full clipboard interoperability, all keyboard paths, Hindi IME composition, Narrator, Windows high contrast and actual 125% and 150% desktop scaling still need manual validation. Do not treat this build as accessibility-certified.

For a live test, first enable Preview only. Dictate “Kal 5 baje Anaya ko project file bhej dena. File abhi mat bhejna.” Confirm the name, the unspecified time and the negative instruction before trying automatic entry in a disposable local document.

