//! Test binary only. No network, real account, microphone capture or key storage.
use crate::ui::{emit, Event::*};
use std::{thread, time::Duration};
pub fn active() -> bool {
    std::env::var_os("SVARA_UI_TEST").is_some()
}
pub fn record() -> Result<(), String> {
    if crate::ACTIVE.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return Err("Already recording".into());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    *crate::STOP.lock().unwrap() = Some(tx);
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(160));
        emit(Listening);
        let mut count = 0;
        let cancelled = loop {
            if let Ok(c) = rx.recv_timeout(Duration::from_millis(80)) {
                break c;
            }
            count += 1;
            emit(Meter(if count < 14 {
                [0.03, 0.12, 0.04, 0.015][count % 4]
            } else {
                0.
            }));
            if count == 2 {
                emit(Phrase("Kal 5 baje".into(), false))
            }
            if count == 8 {
                emit(Phrase(
                    "Kal 5 baje Ananya ko project file bhej dena.".into(),
                    true,
                ))
            }
            if count == 12 {
                emit(Phrase("File abhi mat bhejna.".into(), false))
            }
        };
        if !cancelled {
            emit(Thinking);
            thread::sleep(Duration::from_millis(200))
        }
        crate::ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
        emit(Finished(Ok((
            if cancelled {
                String::new()
            } else {
                "Kal 5 baje Ananya ko project file bhej dena. File abhi mat bhejna.".into()
            },
            count as f64 * 0.08,
        ))))
    });
    Ok(())
}
pub async fn edit(s: &str, mode: usize, act: usize) -> Result<String, String> {
    tokio::time::sleep(Duration::from_millis(410)).await;
    if s.contains("fail-fixture") {
        return Err("Test service unavailable.".into());
    }
    let name = if s.contains("Ananya") {
        "Ananya"
    } else {
        "Anaya"
    };
    Ok(match act {
        1 => s.replace("um ", "").replace("  ", " "),
        2 => format!("Please review this request.\n{s}"),
        _ if mode == 3 => {
            format!("Please send {name} the project file tomorrow at 5. Do not send the file yet.")
        }
        _ if mode == 4 => format!("कल 5 बजे {name} को परियोजना की फ़ाइल भेज देना। अभी फ़ाइल मत भेजना।"),
        _ if mode == 2 => format!("कल 5 बजे {name} को project file भेज देना। अभी file मत भेजना।"),
        _ => s.to_owned(),
    })
}
#[test]
#[ignore = "Run with the standalone desktop fixture harness"]
fn desktop() {
    assert!(active());
    assert!(std::env::var("LOCALAPPDATA")
        .unwrap()
        .contains("svara-fixture-"));
    unsafe { crate::ui::run() }
}
