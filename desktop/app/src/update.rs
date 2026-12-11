//! Update check against the latest GitHub release, at start and then daily.
//! A Windows copy installed by Setup downloads the new Setup and runs it silently at the next start;
//! anywhere else the tray offers the release page.

use std::time::Duration;

use serde_json::Value;
use winit::event_loop::EventLoopProxy;

use crate::AppEvent;

const LATEST: &str = "https://api.github.com/repos/yoelngl/lyrics-island/releases/latest";
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Update {
    pub version: String,
    pub page: String,
}

pub fn spawn(proxy: EventLoopProxy<AppEvent>) {
    let _ = std::thread::Builder::new().name("update-check".into()).spawn(move || loop {
        if let Some(u) = check() {
            if proxy.send_event(AppEvent::UpdateAvailable(u)).is_err() {
                return;
            }
        }
        std::thread::sleep(CHECK_EVERY);
    });
}

fn check() -> Option<Update> {
    let body = crate::lyrics::http_get(LATEST, &[("Accept", "application/vnd.github+json")])?;
    let release: Value = serde_json::from_slice(&body).ok()?;
    let tag = release["tag_name"].as_str()?;
    if !newer(tag, env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let version = tag.trim_start_matches('v').to_owned();
    #[cfg(windows)]
    if win::installed() {
        let setup = release["assets"].as_array()?.iter().find(|a| {
            a["name"].as_str().is_some_and(|n| n.ends_with(win::ASSET_SUFFIX))
        });
        if let Some(a) = setup {
            win::download(&version, a["browser_download_url"].as_str()?, a["size"].as_u64()?);
            return None;
        }
    }
    Some(Update { version, page: release["html_url"].as_str()?.to_owned() })
}

/// Compares dotted numeric versions (`v` prefix and `-pre` / `+build` suffixes ignored); unparsable means not newer.
fn newer(candidate: &str, current: &str) -> bool {
    fn parts(v: &str) -> Option<Vec<u64>> {
        let core = v.trim_start_matches('v').split(['-', '+']).next()?;
        core.split('.').map(|p| p.parse().ok()).collect()
    }
    let (Some(mut a), Some(mut b)) = (parts(candidate), parts(current)) else { return false };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

#[cfg(windows)]
pub use win::apply_pending;

#[cfg(windows)]
mod win {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::Duration;

    pub const ASSET_SUFFIX: &str = "-windows-x86_64-setup.exe";
    const PREFIX: &str = "lyrics-island-";
    const SUFFIX: &str = "-setup.exe";

    fn dir() -> Option<PathBuf> {
        Some(dirs::cache_dir()?.join("lyrics-island").join("update"))
    }

    /// Setup puts its uninstaller next to the exe; a portable copy has none and is never replaced.
    pub fn installed() -> bool {
        std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.join("unins000.exe").is_file()))
            .unwrap_or(false)
    }

    pub fn download(version: &str, url: &str, size: u64) {
        let Some(dir) = dir() else { return };
        let path = dir.join(format!("{PREFIX}{version}{SUFFIX}"));
        if path.metadata().is_ok_and(|m| m.len() == size) {
            return;
        }
        let bytes = crate::lyrics::agent(Duration::from_secs(600))
            .get(url)
            .call()
            .and_then(|mut r| r.body_mut().with_config().limit(size + 1).read_to_vec());
        let bytes = match bytes {
            Ok(b) if b.len() as u64 == size => b,
            Ok(b) => return eprintln!("lyrics-island: update download truncated ({} of {size} bytes)", b.len()),
            Err(e) => return eprintln!("lyrics-island: update download failed: {e}"),
        };
        // A newer download supersedes older ones; write beside and rename so a half file is never run.
        let _ = fs::remove_dir_all(&dir);
        let part = path.with_extension("part");
        if let Err(e) = fs::create_dir_all(&dir).and_then(|_| fs::write(&part, bytes)).and_then(|_| fs::rename(&part, &path)) {
            eprintln!("lyrics-island: can't save update: {e}");
        }
    }

    /// Starts a downloaded Setup newer than this build; true means exit now so Setup can replace the exe.
    pub fn apply_pending() -> bool {
        if !installed() {
            return false;
        }
        let Some(entries) = dir().and_then(|d| fs::read_dir(d).ok()) else { return false };
        for path in entries.flatten().map(|e| e.path()) {
            let version = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix(PREFIX)?.strip_suffix(SUFFIX));
            if !version.is_some_and(|v| super::newer(v, env!("CARGO_PKG_VERSION"))) {
                // Already installed, a leftover from a run, or a partial download; in use only while Setup still runs.
                let _ = fs::remove_file(&path);
                continue;
            }
            // Renamed first: a Setup that fails isn't retried on every start, only after the next daily download.
            let running = path.with_extension("running.exe");
            if fs::rename(&path, &running).is_err() {
                continue;
            }
            // /relaunch=1 makes Setup start the new version when it's done (see packaging/lyrics-island.iss).
            match Command::new(&running).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/relaunch=1"]).spawn() {
                Ok(_) => return true,
                Err(e) => eprintln!("lyrics-island: can't start the update: {e}"),
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn compares_numeric_versions() {
        assert!(newer("v0.2.0", "0.1.0"));
        assert!(newer("v0.10.0", "0.9.9"));
        assert!(newer("1.0", "0.9.9"));
        assert!(newer("v0.2.0-rc.1", "0.1.0"));
        assert!(!newer("v0.1.0", "0.1.0"));
        assert!(!newer("0.1", "0.1.0"));
        assert!(!newer("v0.0.9", "0.1.0"));
        assert!(!newer("latest", "0.1.0"));
        assert!(!newer("", "0.1.0"));
    }
}
