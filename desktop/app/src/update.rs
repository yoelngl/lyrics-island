//! Update check against the latest GitHub release, at start and then daily. The update popup downloads the
//! release file that matches this install straight from GitHub, reporting progress, and installs it.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;
use winit::event_loop::EventLoopProxy;

use crate::AppEvent;

const LATEST: &str = "https://api.github.com/repos/yoelngl/lyrics-island/releases/latest";
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// After a failed check (offline at login, GitHub rate limit), so an update isn't missed for a day.
const RETRY_AFTER: Duration = Duration::from_secs(15 * 60);

pub struct Update {
    pub version: String,
    pub page: String,
    /// The release notes' bullet points as plain text, for the popup's "What's new".
    pub notes: Vec<String>,
    /// The release file for this install; None (unknown install, other CPU) means the popup offers the page.
    pub asset: Option<Asset>,
}

#[derive(Clone)]
pub struct Asset {
    name: String,
    url: String,
    size: u64,
    kind: Kind,
}

/// How this copy was installed, which decides the file to fetch and how to install it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)] // each OS builds only its own kinds
enum Kind {
    Deb,
    Rpm,
    Pacman,
    AppImage,
    /// A user-writable binary, e.g. from install.sh or the tarball: replaced in place.
    Binary,
    Setup,
    Dmg,
}

impl Kind {
    fn matches(self, name: &str) -> bool {
        match self {
            Kind::Deb => name.ends_with("_amd64.deb"),
            Kind::Rpm => name.ends_with(".x86_64.rpm"),
            Kind::Pacman => name.ends_with("-x86_64.pkg.tar.zst"),
            Kind::AppImage => name.ends_with("-x86_64.AppImage"),
            Kind::Binary => name == "lyrics-island",
            Kind::Setup => name.ends_with("-windows-x86_64-setup.exe"),
            Kind::Dmg => name.ends_with("-macos-arm64.dmg"),
        }
    }
}

#[allow(dead_code)] // each OS reaches only its own outcomes
pub enum Progress {
    /// Downloaded and total bytes.
    Bytes(u64, u64),
    Installing,
    /// Installed over this binary: start it once this process is gone, then exit.
    Restart(PathBuf),
    /// Setup took over; it closes the app and starts the new version itself.
    Exit,
    /// Handed to the system (the macOS disk image); the user finishes from there.
    Opened,
    Failed(String),
}

pub fn spawn(proxy: EventLoopProxy<AppEvent>) {
    let _ = std::thread::Builder::new().name("update-check".into()).spawn(move || loop {
        let wait = match check() {
            Some(Some(u)) => {
                if proxy.send_event(AppEvent::UpdateAvailable(u)).is_err() {
                    return;
                }
                CHECK_EVERY
            }
            Some(None) => CHECK_EVERY,
            None => RETRY_AFTER,
        };
        std::thread::sleep(wait);
    });
}

/// `Some(None)` = up to date; `None` = GitHub couldn't be asked or gave no usable answer.
fn check() -> Option<Option<Update>> {
    let body = crate::lyrics::http_get(LATEST, &[("Accept", "application/vnd.github+json")])?;
    let release: Value = serde_json::from_slice(&body).ok()?;
    let tag = release["tag_name"].as_str()?;
    if !newer(tag, env!("CARGO_PKG_VERSION")) {
        return Some(None);
    }
    let asset = kind().and_then(|kind| {
        let a = release["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| kind.matches(n)))?;
        Some(Asset {
            name: a["name"].as_str()?.to_owned(),
            url: a["browser_download_url"].as_str()?.to_owned(),
            size: a["size"].as_u64()?,
            kind,
        })
    });
    Some(Some(Update {
        version: tag.trim_start_matches('v').to_owned(),
        page: release["html_url"].as_str()?.to_owned(),
        notes: notes(release["body"].as_str().unwrap_or_default()),
        asset,
    }))
}

/// The `- ` bullet points of the release notes (the CHANGELOG section) without Markdown: `**bold**`,
/// `` `code` `` and `[text](url)` become plain text.
fn notes(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| l.trim().strip_prefix("- "))
        .map(|l| {
            let mut out = String::with_capacity(l.len());
            let mut rest = l;
            while let Some(i) = rest.find(['*', '`', '[', ']']) {
                out.push_str(&rest[..i]);
                let c = rest.as_bytes()[i];
                rest = &rest[i + 1..];
                // A link's target goes, its text stays.
                if c == b']' && rest.starts_with('(') {
                    rest = rest.find(')').map_or("", |j| &rest[j + 1..]);
                }
            }
            out.push_str(rest);
            out
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn kind() -> Option<Kind> {
    if !cfg!(target_arch = "x86_64") {
        return None;
    }
    if std::env::var_os("APPIMAGE").is_some() {
        return Some(Kind::AppImage);
    }
    let exe = std::env::current_exe().ok()?;
    if !exe.starts_with("/usr") {
        return Some(Kind::Binary);
    }
    if Path::new("/var/lib/dpkg/info/lyrics-island.list").exists() {
        return Some(Kind::Deb);
    }
    let pacman = fs::read_dir("/var/lib/pacman/local").is_ok_and(|d| {
        d.flatten().any(|e| e.file_name().to_str().is_some_and(|n| n.starts_with("lyrics-island-")))
    });
    if pacman {
        return Some(Kind::Pacman);
    }
    // Anything else under /usr (a tarball unpacked by hand) has no package to install; the popup offers the page.
    Path::new("/var/lib/rpm").exists().then_some(Kind::Rpm)
}

#[cfg(target_os = "macos")]
fn kind() -> Option<Kind> {
    cfg!(target_arch = "aarch64").then_some(Kind::Dmg)
}

/// Setup puts its uninstaller next to the exe; a portable copy has none and gets the page instead.
#[cfg(windows)]
fn kind() -> Option<Kind> {
    let exe = std::env::current_exe().ok()?;
    exe.parent()?.join("unins000.exe").is_file().then_some(Kind::Setup)
}

/// Downloads `asset` on a worker thread, reporting progress, then installs it. Setting the returned flag cancels
/// the download; nothing is reported after that.
pub fn start(asset: Asset, proxy: EventLoopProxy<AppEvent>) -> Arc<AtomicBool> {
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    // Taken now: once the binary is replaced, /proc/self/exe reads "... (deleted)".
    let exe = std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok());
    let _ = std::thread::Builder::new().name("update-download".into()).spawn(move || {
        let send = |p| {
            let _ = proxy.send_event(AppEvent::UpdateProgress(p));
        };
        let res = fetch(&asset, &stop, &send).and_then(|path| {
            send(Progress::Installing);
            install(asset.kind, &path, exe)
        });
        if !stop.load(Ordering::Relaxed) {
            send(res.unwrap_or_else(Progress::Failed));
        }
    });
    cancel
}

fn fetch(asset: &Asset, stop: &AtomicBool, send: &impl Fn(Progress)) -> Result<PathBuf, String> {
    let dir = dirs::cache_dir().ok_or("no cache folder")?.join("lyrics-island").join("update");
    // Only the newest download is kept.
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| format!("Can't create {}: {e}", dir.display()))?;
    let path = dir.join(&asset.name);
    let part = dir.join(format!("{}.part", asset.name));
    let res = crate::lyrics::agent(Duration::from_secs(600))
        .get(&asset.url)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;
    let mut body = res.into_body().into_with_config().limit(asset.size + 1).reader();
    let mut file = fs::File::create(&part).map_err(|e| format!("Can't save the download: {e}"))?;
    let mut buf = vec![0; 64 * 1024];
    let mut got = 0;
    let mut sent_at = Instant::now();
    send(Progress::Bytes(0, asset.size));
    loop {
        if stop.load(Ordering::Relaxed) {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err("Cancelled".into());
        }
        let n = body.read(&mut buf).map_err(|e| format!("Download failed: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Can't save the download: {e}"))?;
        got += n as u64;
        if sent_at.elapsed() >= Duration::from_millis(100) {
            sent_at = Instant::now();
            send(Progress::Bytes(got, asset.size));
        }
    }
    send(Progress::Bytes(got, asset.size));
    if got != asset.size {
        return Err(format!("Download incomplete ({got} of {} bytes)", asset.size));
    }
    drop(file);
    // Renamed only when complete, so a half file is never installed.
    fs::rename(&part, &path).map_err(|e| format!("Can't save the download: {e}"))?;
    Ok(path)
}

#[allow(unused_variables)] // `exe` is only needed where the app replaces or restarts itself
fn install(kind: Kind, path: &Path, exe: Option<PathBuf>) -> Result<Progress, String> {
    #[cfg(target_os = "linux")]
    {
        let exe = exe.ok_or("Can't locate the running app")?;
        match kind {
            Kind::Deb => as_root(&["dpkg", "-i"], path)?,
            Kind::Rpm => as_root(&["rpm", "-U", "--replacepkgs"], path)?,
            Kind::Pacman => as_root(&["pacman", "-U", "--noconfirm"], path)?,
            _ => replace(path, &exe)?,
        }
        Ok(Progress::Restart(exe))
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).status().map_err(|e| format!("Can't open the disk image: {e}"))?;
        Ok(Progress::Opened)
    }
    #[cfg(windows)]
    {
        // /relaunch=1 makes Setup start the new version when it's done (see packaging/lyrics-island.iss).
        Command::new(path)
            .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/relaunch=1"])
            .spawn()
            .map_err(|e| format!("Can't start Setup: {e}"))?;
        Ok(Progress::Exit)
    }
}

/// Runs a package manager through polkit, which asks for the password in a system dialog.
#[cfg(target_os = "linux")]
fn as_root(cmd: &[&str], path: &Path) -> Result<(), String> {
    let out = Command::new("pkexec").args(cmd).arg(path).output().map_err(|e| format!("Can't run pkexec: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(()),
        // pkexec: 126 = the password dialog was dismissed, 127 = not authorized.
        Some(126 | 127) => Err("Install cancelled".into()),
        _ => {
            let err = String::from_utf8_lossy(&out.stderr);
            Err(err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Install failed").trim().to_owned())
        }
    }
}

/// Swaps the downloaded file in for `target` (the AppImage or a user-writable binary).
#[cfg(target_os = "linux")]
fn replace(path: &Path, target: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    // Staged next to the target, so the final rename is atomic and never crosses filesystems.
    let staged = target.with_extension("update");
    let err = |e: std::io::Error| format!("Can't replace {}: {e}", target.display());
    fs::copy(path, &staged).map_err(err)?;
    fs::set_permissions(&staged, fs::Permissions::from_mode(0o755)).map_err(err)?;
    fs::rename(&staged, target).map_err(err)
}

/// Starts `exe` once this process has exited (only one instance runs at a time); the caller exits right after.
#[cfg(target_os = "linux")]
pub fn relaunch(exe: &Path) {
    let res = Command::new("sh")
        .args(["-c", r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; exec "$2""#, "sh"])
        .arg(std::process::id().to_string())
        .arg(exe)
        .spawn();
    if let Err(e) = res {
        eprintln!("lyrics-island: can't restart after the update: {e}");
    }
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

#[cfg(test)]
mod tests {
    use super::{newer, notes, Kind};

    #[test]
    fn notes_are_the_bullets_in_plain_text() {
        let body = "### Updates\r\n- **Update now** opens [the page](https://x.y/z) for `0.4.2`.\r\n\
                    Thanks to [@a](https://github.com/a).\n  - Second [link] stays";
        assert_eq!(notes(body), ["Update now opens the page for 0.4.2.", "Second link stays"]);
    }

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

    #[test]
    fn each_install_kind_picks_exactly_its_release_file() {
        // Asset names of the v0.3.0 release.
        let assets = [
            "lyrics-island",
            "lyrics-island-0.3.0-1-x86_64.pkg.tar.zst",
            "lyrics-island-0.3.0-1.x86_64.rpm",
            "Lyrics-Island-0.3.0-macos-arm64.dmg",
            "lyrics-island-0.3.0-windows-x86_64-setup.exe",
            "lyrics-island-linux-x86_64.tar.gz",
            "lyrics-island_0.3.0_amd64.deb",
            "Lyrics_Island-0.3.0-x86_64.AppImage",
        ];
        let want = [
            (Kind::Binary, "lyrics-island"),
            (Kind::Pacman, "lyrics-island-0.3.0-1-x86_64.pkg.tar.zst"),
            (Kind::Rpm, "lyrics-island-0.3.0-1.x86_64.rpm"),
            (Kind::Dmg, "Lyrics-Island-0.3.0-macos-arm64.dmg"),
            (Kind::Setup, "lyrics-island-0.3.0-windows-x86_64-setup.exe"),
            (Kind::Deb, "lyrics-island_0.3.0_amd64.deb"),
            (Kind::AppImage, "Lyrics_Island-0.3.0-x86_64.AppImage"),
        ];
        for (kind, name) in want {
            let hits: Vec<_> = assets.iter().filter(|a| kind.matches(a)).collect();
            assert_eq!(hits, [&name], "{kind:?}");
        }
    }
}
