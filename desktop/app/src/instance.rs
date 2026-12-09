//! Single-instance guard: prevents opening a second Lyrics Island process when one is already running.

#[cfg(unix)]
use std::os::unix::net::UnixListener;
#[cfg(unix)]
use std::path::PathBuf;

use winit::event_loop::EventLoopProxy;

use crate::{Action, AppEvent};

pub struct InstanceGuard {
    #[cfg(unix)]
    sock_path: PathBuf,
    #[cfg(unix)]
    listener: Option<UnixListener>,
    #[cfg(windows)]
    _lock_file: std::fs::File,
    /// Auto-reset events a second launch signals (`[show island, open settings]`); the waiter thread takes them.
    #[cfg(windows)]
    events: Option<[windows::Win32::Foundation::HANDLE; 2]>,
}

impl InstanceGuard {
    /// Must run before building the event loop so duplicate launches exit immediately without touching X11/OS windows.
    pub fn try_lock(open_settings_on_existing: bool) -> Option<Self> {
        #[cfg(unix)]
        {
            try_lock_unix(&sock_path(), open_settings_on_existing)
        }
        #[cfg(windows)]
        {
            try_lock_windows(open_settings_on_existing)
        }
    }

    pub fn spawn_ipc(&mut self, proxy: EventLoopProxy<AppEvent>) {
        #[cfg(unix)]
        if let Some(listener) = self.listener.take() {
            use std::io::Read;
            let _ = std::thread::Builder::new().name("instance-ipc".into()).spawn(move || {
                for conn in listener.incoming().flatten() {
                    let mut buf = String::new();
                    let _ = conn.take(64).read_to_string(&mut buf);
                    // A plain second launch (app menu, launcher) only reveals a hidden island.
                    let action = match buf.trim() {
                        "show" => Action::ShowIsland,
                        "settings" => Action::OpenSettings,
                        _ => continue,
                    };
                    let _ = proxy.send_event(AppEvent::Action(action));
                }
            });
        }
        #[cfg(windows)]
        if let Some(events) = self.events.take() {
            use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
            use windows::Win32::System::Threading::{WaitForMultipleObjects, INFINITE};
            // HANDLE wraps a raw pointer (not Send); the events live until process exit.
            let raw = events.map(|h| h.0 as usize);
            let _ = std::thread::Builder::new().name("instance-ipc".into()).spawn(move || {
                let handles = raw.map(|r| HANDLE(r as *mut _));
                loop {
                    let action = match unsafe { WaitForMultipleObjects(&handles, false, INFINITE) }.0
                        .wrapping_sub(WAIT_OBJECT_0.0)
                    {
                        0 => Action::ShowIsland,
                        1 => Action::OpenSettings,
                        _ => return,
                    };
                    if proxy.send_event(AppEvent::Action(action)).is_err() {
                        return;
                    }
                }
            });
        }
    }
}

#[cfg(unix)]
fn sock_path() -> PathBuf {
    let base = dirs::runtime_dir()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir);
    base.join("lyrics-island-instance.sock")
}

#[cfg(unix)]
fn try_lock_unix(path: &PathBuf, open_settings_on_existing: bool) -> Option<InstanceGuard> {
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    if let Ok(mut stream) = UnixStream::connect(path) {
        let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
        let msg: &[u8] = if open_settings_on_existing { b"settings\n" } else { b"show\n" };
        let _ = stream.write_all(msg);
        eprintln!("lyrics-island: already running");
        return None;
    }

    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::remove_file(path);
    match UnixListener::bind(path) {
        Ok(listener) => Some(InstanceGuard { sock_path: path.clone(), listener: Some(listener) }),
        Err(e) => {
            eprintln!("lyrics-island: can't bind instance lock {}: {e}", path.display());
            None
        }
    }
}

#[cfg(unix)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.sock_path);
    }
}

#[cfg(windows)]
const SHOW_EVENT: windows::core::PCWSTR = windows::core::w!("Local\\LyricsIslandShowIsland");
#[cfg(windows)]
const SETTINGS_EVENT: windows::core::PCWSTR = windows::core::w!("Local\\LyricsIslandOpenSettings");

#[cfg(windows)]
fn try_lock_windows(open_settings_on_existing: bool) -> Option<InstanceGuard> {
    use std::os::windows::fs::OpenOptionsExt;

    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{CreateEventW, OpenEventW, SetEvent, EVENT_MODIFY_STATE};

    let dir = dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("lyrics-island");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("instance.lock");
    match std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .share_mode(0)
        .open(&path)
    {
        Ok(file) => {
            let create = |name| unsafe { CreateEventW(None, false, false, name) }.ok();
            let events = create(SHOW_EVENT).zip(create(SETTINGS_EVENT)).map(|(a, b)| [a, b]);
            Some(InstanceGuard { _lock_file: file, events })
        }
        Err(_) => {
            let name = if open_settings_on_existing { SETTINGS_EVENT } else { SHOW_EVENT };
            if let Ok(h) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, name) } {
                unsafe {
                    let _ = SetEvent(h);
                    let _ = CloseHandle(h);
                }
            }
            eprintln!("lyrics-island: already running");
            None
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;

    #[test]
    fn blocks_duplicate_instance_and_recovers_stale_socket() {
        let path = std::env::temp_dir().join(format!("li-single-inst-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let first = try_lock_unix(&path, false);
        assert!(first.is_some(), "first instance acquires lock");
        assert!(try_lock_unix(&path, false).is_none(), "second instance rejected while first is alive");
        drop(first);

        let after_drop = try_lock_unix(&path, false);
        assert!(after_drop.is_some(), "new instance acquires lock after first exits");
        drop(after_drop);
    }
}
