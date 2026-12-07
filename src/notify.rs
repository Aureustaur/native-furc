//! Desktop notification popups.
//!
//! On Linux this talks directly to the freedesktop `org.freedesktop.Notifications` daemon over
//! the session D-Bus instead of shelling out to `notify-send`, so popups also work inside
//! Flatpak/AppImage sandboxes that do not ship libnotify, and so the configured urgency and
//! lifetime are carried as real notification hints. Windows and macOS keep their native paths.

/// How prominently the desktop should present a popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyUrgency {
    Low,
    Normal,
    Critical,
}

impl NotifyUrgency {
    /// Parses a stored setting; unknown values fall back to `Normal`.
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "low" => Self::Low,
            "critical" => Self::Critical,
            _ => Self::Normal,
        }
    }

    /// Canonical spelling, used in `config.ini` and the settings UI.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::Critical => "Critical",
        }
    }

    #[cfg(target_os = "linux")]
    fn freedesktop_value(self) -> u8 {
        match self {
            Self::Low => 0,
            Self::Normal => 1,
            Self::Critical => 2,
        }
    }
}

/// Sends a desktop notification popup.
///
/// `timeout_ms` is the requested on-screen lifetime; pass `0` (or a negative value) to let the
/// desktop use its own default duration. Returns a user-facing error when no popup could be
/// delivered.
pub fn show(
    title: &str,
    body: &str,
    urgency: NotifyUrgency,
    timeout_ms: i32,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        linux::show(title, body, urgency, timeout_ms)
    }
    #[cfg(target_os = "windows")]
    {
        windows::show(title, body, urgency, timeout_ms)
    }
    #[cfg(target_os = "macos")]
    {
        macos::show(title, body, urgency, timeout_ms)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        notify_send(title, body, urgency, timeout_ms)
    }
}

/// Fallback for desktops without a reachable session notification daemon.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn notify_send(
    title: &str,
    body: &str,
    urgency: NotifyUrgency,
    timeout_ms: i32,
) -> Result<(), String> {
    use std::process::{Command, Stdio};
    let mut cmd = Command::new("notify-send");
    cmd.arg("-a").arg("Furcadia");
    cmd.arg("-u").arg(match urgency {
        NotifyUrgency::Low => "low",
        NotifyUrgency::Normal => "normal",
        NotifyUrgency::Critical => "critical",
    });
    if timeout_ms > 0 {
        cmd.arg("-t").arg(timeout_ms.to_string());
    }
    cmd.args([title, body])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match cmd.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("notify-send exited with {status}")),
        Err(err) => Err(format!("notify-send is unavailable: {err}")),
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{notify_send, NotifyUrgency};
    use std::collections::HashMap;
    use zbus::zvariant::{OwnedValue, Value};

    const APP_NAME: &str = "Furcadia Native Client";
    /// Desktop-entry basename, so KDE/GNOME can group popups under the app's own icon settings.
    const DESKTOP_ENTRY: &str = "io.github.morganlowe.FurcadiaNative";
    const NOTIFY_SERVICE: &str = "org.freedesktop.Notifications";
    const NOTIFY_PATH: &str = "/org/freedesktop/Notifications";

    pub fn show(
        title: &str,
        body: &str,
        urgency: NotifyUrgency,
        timeout_ms: i32,
    ) -> Result<(), String> {
        let mut hints: HashMap<String, OwnedValue> = HashMap::new();
        if let Ok(value) = OwnedValue::try_from(Value::from(urgency.freedesktop_value())) {
            hints.insert("urgency".to_owned(), value);
        }
        if let Ok(value) = OwnedValue::try_from(Value::from(DESKTOP_ENTRY.to_owned())) {
            hints.insert("desktop-entry".to_owned(), value);
        }
        if let Ok(value) = OwnedValue::try_from(Value::from("im.received".to_owned())) {
            hints.insert("category".to_owned(), value);
        }
        // `-1` asks the daemon for its configured default lifetime.
        let expire_timeout = if timeout_ms > 0 { timeout_ms } else { -1 };

        let connection = match zbus::blocking::Connection::session() {
            Ok(connection) => connection,
            Err(err) => {
                return notify_send(title, body, urgency, timeout_ms).map_err(|fallback| {
                    format!("no session D-Bus ({err}); notify-send fallback failed: {fallback}")
                })
            }
        };
        let reply = connection.call_method(
            Some(NOTIFY_SERVICE),
            NOTIFY_PATH,
            Some(NOTIFY_SERVICE),
            "Notify",
            &(
                APP_NAME,
                0u32,
                "",
                title,
                body,
                Vec::<String>::new(),
                hints,
                expire_timeout,
            ),
        );
        match reply {
            Ok(reply) => {
                let _id: u32 = reply.body().deserialize().unwrap_or(0);
                Ok(())
            }
            Err(err) => notify_send(title, body, urgency, timeout_ms).map_err(|fallback| {
                format!("desktop notification daemon error ({err}); notify-send fallback failed: {fallback}")
            }),
        }
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use super::NotifyUrgency;

    pub fn show(
        title: &str,
        body: &str,
        _urgency: NotifyUrgency,
        timeout_ms: i32,
    ) -> Result<(), String> {
        let escape = |s: &str| s.replace('\'', "''");
        let display_ms = if timeout_ms > 0 {
            timeout_ms.clamp(3_000, 30_000)
        } else {
            5_000
        };
        let sleep_secs = display_ms / 1000 + 1;
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; \
             $n = New-Object System.Windows.Forms.NotifyIcon; \
             $n.Icon = [System.Drawing.SystemIcons]::Information; $n.Visible = $true; \
             $n.ShowBalloonTip({display_ms}, '{}', '{}', [System.Windows.Forms.ToolTipIcon]::None); \
             Start-Sleep -Seconds {sleep_secs}; $n.Dispose()",
            escape(title),
            escape(body)
        );
        match crate::sys::command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
        {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(format!("PowerShell notification exited with {status}")),
            Err(err) => Err(format!("could not start PowerShell: {err}")),
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::NotifyUrgency;

    pub fn show(
        title: &str,
        body: &str,
        _urgency: NotifyUrgency,
        _timeout_ms: i32,
    ) -> Result<(), String> {
        match std::process::Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "display notification (item 2 of argv) with title (item 1 of argv)",
                "-e",
                "end run",
                "--",
                title,
                body,
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
        {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(format!("osascript exited with {status}")),
            Err(err) => Err(format!("could not start osascript: {err}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NotifyUrgency;

    #[test]
    fn urgency_settings_roundtrip_and_fall_back() {
        for urgency in [
            NotifyUrgency::Low,
            NotifyUrgency::Normal,
            NotifyUrgency::Critical,
        ] {
            assert_eq!(NotifyUrgency::parse(urgency.as_str()), urgency);
        }
        assert_eq!(NotifyUrgency::parse("critical"), NotifyUrgency::Critical);
        assert_eq!(NotifyUrgency::parse("loud"), NotifyUrgency::Normal);
        assert_eq!(NotifyUrgency::parse(""), NotifyUrgency::Normal);
    }
}
