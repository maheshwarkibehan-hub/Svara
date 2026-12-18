//! One-way, initiated only by an explicit media button. No playback event listeners.
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
fn browser(name: &str) -> bool {
    let id = name.to_ascii_lowercase();
    [
        "chrome",
        "chromium",
        "msedge",
        "microsoftedge",
        "firefox",
        "brave",
        "opera",
        "vivaldi",
        "youtube",
        "browser",
        "comet",
    ]
    .iter()
    .any(|s| id.contains(s))
}

pub fn pause_on_button() {
    std::thread::spawn(|| {
        use windows::Win32::System::Com::*;
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let Ok(manager) = Manager::RequestAsync().and_then(|a| a.join()) else {
            return;
        };
        let Ok(list) = manager.GetSessions() else {
            return;
        };
        for i in 0..list.Size().unwrap_or(0) {
            let Ok(s) = list.GetAt(i) else { continue };
            if browser(
                &s.SourceAppUserModelId()
                    .map(|id| id.to_string())
                    .unwrap_or_default(),
            ) && s.GetPlaybackInfo().and_then(|p| p.PlaybackStatus()).ok()
                == Some(Status::Playing)
            {
                let _ = s.TryPauseAsync().and_then(|a| a.join());
                break;
            }
        }
    });
}
#[cfg(test)]
mod tests {
    #[test]
    fn filter() {
        assert!(super::browser("MSEdge"));
        assert!(!super::browser("Svara.exe"))
    }
}
