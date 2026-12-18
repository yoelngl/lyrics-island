//! A system notification when an update is found, next to the update popup, so it's seen even when the popup is
//! behind other windows. Best effort: a desktop without a notification service just shows the popup.

use winit::event_loop::EventLoopProxy;

use crate::AppEvent;

/// Windows ties toasts to this id; the installer's Start menu shortcut carries it (lyrics-island.iss).
#[cfg(windows)]
pub const APP_ID: &str = "yoelngl.LyricsIsland";

const TITLE: &str = "Lyrics Island update available";

fn body(version: &str) -> String {
    format!("Version {version} is ready to install.")
}

/// Clicking the notification opens the update popup again.
pub fn update(version: &str, _proxy: &EventLoopProxy<AppEvent>) {
    #[cfg(target_os = "linux")]
    {
        let (body, proxy) = (body(version), _proxy.clone());
        let _ = std::thread::Builder::new().name("notify".into()).spawn(move || {
            if let Err(e) = linux(&body, &proxy) {
                eprintln!("lyrics-island: update notification: {e}");
            }
        });
    }
    #[cfg(windows)]
    if let Err(e) = windows(&body(version)) {
        eprintln!("lyrics-island: update notification: {e}");
    }
    #[cfg(target_os = "macos")]
    macos(&body(version));
}

#[cfg(target_os = "linux")]
fn linux(body: &str, proxy: &EventLoopProxy<AppEvent>) -> zbus::Result<()> {
    use std::collections::HashMap;
    use zbus::blocking::{Connection, MessageIterator};
    use zbus::message::Type;
    use zbus::zvariant::Value;
    use zbus::MatchRule;

    const DEST: &str = "org.freedesktop.Notifications";
    let conn = Connection::session()?;
    // Subscribed before Notify so a quick click isn't missed.
    let rule = |member| -> zbus::Result<MatchRule<'static>> {
        Ok(MatchRule::builder().msg_type(Type::Signal).interface(DEST)?.member(member)?.build())
    };
    let clicks = MessageIterator::for_match_rule(rule("ActionInvoked")?, &conn, Some(8))?;
    let closes = MessageIterator::for_match_rule(rule("NotificationClosed")?, &conn, Some(8))?;
    let hints = HashMap::from([("desktop-entry", Value::from("lyrics-island"))]);
    let actions = ["default", "See what's new"];
    let reply = conn.call_method(
        Some(DEST),
        "/org/freedesktop/Notifications",
        Some(DEST),
        "Notify",
        &("Lyrics Island", 0u32, "lyrics-island", TITLE, body, &actions[..], hints, -1i32),
    )?;
    let id: u32 = reply.body().deserialize()?;
    // Closing ends the click listener, so the thread doesn't outlive the notification.
    let conn2 = conn.clone();
    std::thread::spawn(move || {
        for msg in closes.flatten() {
            if msg.body().deserialize::<(u32, u32)>().is_ok_and(|(n, _)| n == id) {
                let _ = conn2.close();
                return;
            }
        }
    });
    for msg in clicks {
        let Ok(msg) = msg else { break };
        if msg.body().deserialize::<(u32, String)>().is_ok_and(|(n, _)| n == id) {
            let _ = proxy.send_event(AppEvent::Action(crate::Action::ShowUpdate));
            break;
        }
    }
    Ok(())
}

/// A click starts the app through its shortcut; the running copy gets that as "opened again" and shows the popup.
#[cfg(windows)]
fn windows(body: &str) -> windows::core::Result<()> {
    use windows::core::HSTRING;
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let xml = format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        esc(TITLE),
        esc(body)
    );
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))?.Show(&toast)
}

/// A click brings the app forward; the popup is already open.
#[cfg(target_os = "macos")]
#[allow(deprecated)] // UserNotifications needs a signed app with an authorization prompt; this works ad-hoc signed
fn macos(body: &str) {
    use objc2::rc::Retained;
    use objc2::{msg_send, ClassType};
    use objc2_foundation::{NSString, NSUserNotification, NSUserNotificationCenter};

    // nil outside an app bundle (the bare binary from cargo); objc2's typed getter would panic on that.
    let center: Option<Retained<NSUserNotificationCenter>> =
        unsafe { msg_send![NSUserNotificationCenter::class(), defaultUserNotificationCenter] };
    let Some(center) = center else { return };
    let n = NSUserNotification::new();
    n.setTitle(Some(&NSString::from_str(TITLE)));
    n.setInformativeText(Some(&NSString::from_str(body)));
    center.deliverNotification(&n);
}
