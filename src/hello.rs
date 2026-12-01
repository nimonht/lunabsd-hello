//! LunaBSD Hello's backend: the facts the pages show, and the actions,
//! which run as root only through `pkexec /usr/local/libexec/lunabsd-helper
//! VERB ...` (one polkit action per verb). The helper prints pkg's progress
//! events ("event {json}") and a last line "done CODE"; they become the
//! `status` and `progress` properties and the `actionFinished` signal.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, distro_name, cxx_name = "distroName")]
        #[qproperty(QString, version)]
        #[qproperty(QString, codename)]
        #[qproperty(QString, freebsd_version, cxx_name = "freebsdVersion")]
        #[qproperty(QString, site_url, cxx_name = "siteUrl")]
        #[qproperty(QString, docs_url, cxx_name = "docsUrl")]
        #[qproperty(QString, bug_url, cxx_name = "bugUrl")]
        #[qproperty(bool, busy)]
        #[qproperty(QString, status)]
        #[qproperty(f64, progress)]
        #[qproperty(bool, autostart)]
        #[qproperty(QString, shots)]
        #[qproperty(QString, try_action, cxx_name = "tryAction")]
        type Hello = super::HelloRust;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        /// Whether rc.conf switches the service on (read as the user: sysrc -n).
        #[qinvokable]
        fn service_enabled(self: &Hello, name: &QString) -> bool;

        /// The helper is installed (it comes with the lunabsd-helper package).
        #[qinvokable]
        fn helper_available(self: &Hello) -> bool;

        /// Updating works: the helper, and sysup (lunabsd-setup's zfs stage
        /// installs it; the helper's upgrade runs it).
        #[qinvokable]
        fn upgrade_available(self: &Hello) -> bool;

        /// The package installer is installed.
        #[qinvokable]
        fn package_installer_available(self: &Hello) -> bool;

        #[qinvokable]
        fn open_package_installer(self: &Hello) -> bool;

        /// Actions (through pkexec and the helper); actionFinished says how it went.
        #[qinvokable]
        fn set_service(self: Pin<&mut Hello>, name: &QString, on: bool);

        #[qinvokable]
        fn upgrade(self: Pin<&mut Hello>);

        #[qinvokable]
        fn autoremove(self: Pin<&mut Hello>);

        #[qinvokable]
        fn clean(self: Pin<&mut Hello>);

        #[qinvokable]
        fn set_show_at_start(self: Pin<&mut Hello>, on: bool) -> bool;

        #[qsignal]
        fn action_finished(self: Pin<&mut Hello>, code: i32, message: QString);
    }

    impl cxx_qt::Threading for Hello {}
}

use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const TREE: &str = "/usr/local/share/freebsd-setup";
const HELPER: &str = "/usr/local/libexec/lunabsd-helper";
const PKEXEC: &str = "/usr/local/bin/pkexec";
const PACKAGE_INSTALLER: &str = "/usr/local/bin/lunabsd-packageinstaller";
const SYSUP: &str = "/usr/local/sbin/sysup";
/// Hello's autostart entry: the system's (lunabsd-setup's finish stage writes
/// it into /usr/local/etc/xdg/autostart), and the user's in ~/.config/autostart,
/// which wins (XDG autostart: Hidden=true there switches it off).
const AUTOSTART_NAME: &str = "lunabsd-hello.desktop";
/// The services the helper may switch (its SERVICES).
const SERVICES: [&str; 5] = ["pf", "sshd", "cupsd", "avahi_daemon", "ntpd"];

pub struct HelloRust {
    distro_name: QString,
    version: QString,
    codename: QString,
    freebsd_version: QString,
    site_url: QString,
    docs_url: QString,
    bug_url: QString,
    busy: bool,
    status: QString,
    progress: f64,
    autostart: bool,
    shots: QString,
    try_action: QString,
}

/// KEY="value" lines of distro.conf (plain sh, read as text: never run).
fn distro_conf() -> HashMap<String, String> {
    let mut m = HashMap::new();
    if let Ok(text) = std::fs::read_to_string(format!("{TREE}/distro.conf")) {
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                if let Some(rest) = v.strip_prefix('"') {
                    if let Some(end) = rest.find('"') {
                        m.insert(k.trim().to_string(), rest[..end].to_string());
                    }
                }
            }
        }
    }
    m
}

/// The user's autostart entry for Hello (~/.config/autostart/...).
fn autostart_file() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(base.join("autostart").join(AUTOSTART_NAME))
}

/// The system's autostart entry for Hello: the first in $XDG_CONFIG_DIRS
/// (FreeBSD's /usr/local/etc/xdg too, which sessions do not always name).
fn system_autostart_file() -> Option<PathBuf> {
    let dirs = std::env::var("XDG_CONFIG_DIRS").unwrap_or_default();
    let found = dirs
        .split(':')
        .filter(|d| !d.is_empty())
        .chain(["/usr/local/etc/xdg", "/etc/xdg"])
        .map(|d| PathBuf::from(d).join("autostart").join(AUTOSTART_NAME))
        .find(|p| p.exists());
    found
}

/// An autostart entry switched off (XDG: Hidden=true; GNOME's own key too).
fn entry_off(text: &str) -> bool {
    text.lines().map(|l| l.trim().replace(' ', "")).any(|l| {
        l.eq_ignore_ascii_case("Hidden=true") || l.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false")
    })
}

/// Hello starts at login: the user's entry decides when there is one,
/// else the system's (XDG autostart's rule).
fn autostart_state(user: Option<&str>, system: Option<&str>) -> bool {
    match (user, system) {
        (Some(u), _) => !entry_off(u),
        (None, Some(s)) => !entry_off(s),
        (None, None) => false,
    }
}

/// Whether Hello starts at login for this user (also `lunabsd-hello
/// --autostart`, which quits at once when it does not: Hyprland runs no XDG
/// autostart, so its configuration starts Hello that way).
pub fn autostart_enabled() -> bool {
    let read = |p: Option<PathBuf>| p.and_then(|p| std::fs::read_to_string(p).ok());
    let user = read(autostart_file().filter(|p| p.exists()));
    let system = read(system_autostart_file());
    autostart_state(user.as_deref(), system.as_deref())
}

/// The user's entry, switched on or off (it overrides the system's).
fn autostart_entry(on: bool) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=LunaBSD Hello\nExec=lunabsd-hello --autostart\nIcon=lunabsd-hello\n\
         NoDisplay=true\nHidden={on}\nX-GNOME-Autostart-enabled={}\n",
        if on { "true" } else { "false" },
        on = if on { "false" } else { "true" },
    )
}

fn arg_after(flag: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1).cloned())
}

impl Default for HelloRust {
    fn default() -> Self {
        let d = distro_conf();
        let get = |k: &str, dflt: &str| QString::from(d.get(k).map(String::as_str).unwrap_or(dflt));
        let fbsd = Command::new("freebsd-version")
            .arg("-u")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        Self {
            distro_name: get("DISTRO_NAME", "LunaBSD"),
            version: get("DISTRO_VERSION", ""),
            codename: get("DISTRO_CODENAME", ""),
            freebsd_version: QString::from(fbsd.as_str()),
            site_url: get("DISTRO_URL", "https://nimonht.github.io/LunaBSD/"),
            docs_url: get("DISTRO_DOCS_URL", "https://nimonht.github.io/LunaBSD/guide/"),
            bug_url: get("DISTRO_BUG_URL", "https://github.com/nimonht/LunaBSD/issues"),
            busy: false,
            status: QString::from(""),
            progress: -1.0,
            autostart: autostart_enabled(),
            shots: QString::from(arg_after("--screenshots").unwrap_or_default().as_str()),
            // --self-test --try-action clean|autoremove|service:NAME:on|off (CI: one
            // real action through pkexec and the helper)
            try_action: QString::from(arg_after("--try-action").unwrap_or_default().as_str()),
        }
    }
}

/// What one of pkg's events says, for people: (status, progress 0..1 or None)
fn describe(event: &serde_json::Value) -> (Option<String>, Option<f64>) {
    let kind = event.get("type").and_then(|t| t.as_str()).unwrap_or("");
    let data = event.get("data");
    let field = |k: &str| data.and_then(|d| d.get(k)).and_then(|v| v.as_str()).map(String::from);
    let num = |k: &str| data.and_then(|d| d.get(k)).and_then(|v| v.as_f64());
    match kind {
        "INFO_FETCH_BEGIN" => {
            let name = field("url")
                .map(|u| u.rsplit('/').next().unwrap_or("").split('~').next().unwrap_or("").to_string())
                .unwrap_or_default();
            (Some(format!("Downloading {}", name.trim_end_matches(".pkg"))), Some(0.0))
        }
        "INFO_INSTALL_BEGIN" => (field("pkgname").map(|n| format!("Installing {n}")), None),
        "INFO_UPGRADE_BEGIN" => (field("pkgname").map(|n| format!("Updating {n}")), None),
        "INFO_DEINSTALL_BEGIN" => (field("pkgname").map(|n| format!("Removing {n}")), None),
        "INFO_INTEGRITYCHECK_BEGIN" => (Some("Checking the packages".into()), None),
        "INFO_PROGRESS_TICK" => match (num("current"), num("total")) {
            (Some(c), Some(t)) if t > 0.0 => (None, Some((c / t).clamp(0.0, 1.0))),
            _ => (None, None),
        },
        _ => (None, None),
    }
}

/// pkexec's own exit codes, and the helper's, as a sentence
fn explain(code: i32, stderr_tail: &str) -> String {
    match code {
        0 => "Done.".into(),
        // pkexec: "Error executing command as another user: No authentication agent found."
        127 if stderr_tail.contains("No authentication agent") => "No password window could be opened: \
            this session runs no polkit agent (KDE Plasma and LunaBSD's Hyprland start one). \
            In a terminal, doas does the same."
            .into(),
        126 => "Cancelled: the password was not given.".into(),
        127 => "Not allowed: this needs an administrator's password (an account in the wheel group).".into(),
        _ if stderr_tail.is_empty() => format!("It did not work (error {code})."),
        _ => format!("It did not work (error {code}): {stderr_tail}"),
    }
}

/// Reads what the helper prints: "event {json}" lines (passed to ON_EVENT)
/// up to its last line, "done CODE"; returns that code and the last line of
/// its error output. Reading stops at "done", and the error output is waited
/// for only briefly: a daemon the helper started (a service switched on)
/// keeps both pipes open for as long as it runs.
fn read_helper<O, E, F>(out: Option<O>, err: Option<E>, mut on_event: F) -> (Option<i32>, String)
where
    O: Read,
    E: Read + Send + 'static,
    F: FnMut(&serde_json::Value),
{
    use std::sync::{mpsc, Arc, Mutex};
    // the last non-empty error line so far, kept while the pipe stays open
    let last = Arc::new(Mutex::new(String::new()));
    let (tx, rx) = mpsc::channel::<()>();
    if let Some(e) = err {
        let last = Arc::clone(&last);
        std::thread::spawn(move || {
            for line in BufReader::new(e).lines().map_while(Result::ok) {
                if !line.trim().is_empty() {
                    if let Ok(mut l) = last.lock() {
                        *l = line.trim().to_string();
                    }
                }
            }
            let _ = tx.send(());
        });
    } else {
        let _ = tx.send(());
    }
    let mut done: Option<i32> = None;
    if let Some(out) = out {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(code) = line.strip_prefix("done ") {
                done = code.trim().parse().ok();
                break;
            } else if let Some(json) = line.strip_prefix("event ") {
                if let Ok(ev) = serde_json::from_str::<serde_json::Value>(json) {
                    on_event(&ev);
                }
            }
        }
    }
    // the helper has finished writing; its error output follows at once, or
    // a daemon holds the pipe: then what came so far is enough
    let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
    let tail = last.lock().map(|l| l.clone()).unwrap_or_default();
    (done, tail)
}

impl qobject::Hello {
    pub fn service_enabled(&self, name: &QString) -> bool {
        let name = name.to_string();
        if !SERVICES.contains(&name.as_str()) {
            return false;
        }
        Command::new("sysrc")
            .args(["-n", "-i", &format!("{name}_enable")])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "yes" | "true" | "on" | "1"))
            .unwrap_or(false)
    }

    pub fn helper_available(&self) -> bool {
        std::path::Path::new(HELPER).exists() && std::path::Path::new(PKEXEC).exists()
    }

    pub fn upgrade_available(&self) -> bool {
        self.helper_available() && std::path::Path::new(SYSUP).exists()
    }

    pub fn package_installer_available(&self) -> bool {
        std::path::Path::new(PACKAGE_INSTALLER).exists()
    }

    pub fn open_package_installer(&self) -> bool {
        Command::new(PACKAGE_INSTALLER).stdin(Stdio::null()).spawn().is_ok()
    }

    pub fn set_service(self: Pin<&mut Self>, name: &QString, on: bool) {
        let name = name.to_string();
        if !SERVICES.contains(&name.as_str()) {
            return;
        }
        let what = if on { "Switching on" } else { "Switching off" };
        self.run(vec!["service".into(), name.clone(), if on { "on" } else { "off" }.into()], format!("{what} {name}"));
    }

    pub fn upgrade(self: Pin<&mut Self>) {
        self.run(vec!["upgrade".into()], "Updating the system".into());
    }

    pub fn autoremove(self: Pin<&mut Self>) {
        self.run(vec!["autoremove".into()], "Removing software nothing needs".into());
    }

    pub fn clean(self: Pin<&mut Self>) {
        self.run(vec!["clean".into()], "Emptying the package cache".into());
    }

    /// Writes the user's autostart entry, on or off: it overrides the
    /// system's (so "off" stays off when lunabsd-setup wrote one).
    pub fn set_show_at_start(mut self: Pin<&mut Self>, on: bool) -> bool {
        let Some(path) = autostart_file() else { return false };
        let done = path.parent().map(|d| std::fs::create_dir_all(d).is_ok()).unwrap_or(false)
            && std::fs::write(&path, autostart_entry(on)).is_ok();
        self.as_mut().set_autostart(autostart_enabled());
        done
    }

    /// The helper with ARGS, through pkexec, on a thread of its own.
    fn run(mut self: Pin<&mut Self>, args: Vec<String>, title: String) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_progress(-1.0);
        self.as_mut().set_status(QString::from(format!("{title}: waiting for the password").as_str()));
        let qt = self.qt_thread();
        let self_qt = self.qt_thread();
        std::thread::spawn(move || {
            let child = Command::new(PKEXEC)
                .arg(HELPER)
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();
            let mut child = match child {
                Ok(c) => c,
                Err(e) => {
                    let msg = format!("pkexec could not be started: {e}");
                    let _ = qt.queue(move |mut h| {
                        h.as_mut().set_busy(false);
                        h.as_mut().set_status(QString::from(""));
                        h.as_mut().action_finished(1, QString::from(msg.as_str()));
                    });
                    return;
                }
            };
            let title2 = title.clone();
            let (done, tail) = read_helper(child.stdout.take(), child.stderr.take(), move |ev| {
                let (text, frac) = describe(ev);
                if text.is_some() || frac.is_some() {
                    let title = title2.clone();
                    let _ = qt.queue(move |mut h| {
                        if let Some(t) = text {
                            h.as_mut().set_status(QString::from(format!("{title}: {t}").as_str()));
                        }
                        if let Some(f) = frac {
                            h.as_mut().set_progress(f);
                        }
                    });
                }
            });
            let qt = self_qt;
            let status = child.wait().ok().and_then(|s| s.code()).unwrap_or(1);
            // pkexec's code when it refused; else what the helper said
            let code = if status == 126 || status == 127 { status } else { done.unwrap_or(status) };
            let msg = explain(code, &tail);
            let _ = qt.queue(move |mut h| {
                h.as_mut().set_busy(false);
                h.as_mut().set_progress(-1.0);
                h.as_mut().set_status(QString::from(""));
                h.as_mut().action_finished(code, QString::from(msg.as_str()));
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events() {
        let ev: serde_json::Value = serde_json::from_str(
            r#"{ "type": "INFO_FETCH_BEGIN", "data": { "url": "https://pkg.FreeBSD.org/FreeBSD:15:amd64/latest/All/Hashed/figlet-2.2.5_1~2a1b.pkg" } }"#,
        )
        .unwrap();
        assert_eq!(describe(&ev).0.as_deref(), Some("Downloading figlet-2.2.5_1"));
        let ev: serde_json::Value =
            serde_json::from_str(r#"{ "type": "INFO_PROGRESS_TICK", "data": { "current": 5, "total": 20 } }"#).unwrap();
        assert_eq!(describe(&ev).1, Some(0.25));
        let ev: serde_json::Value =
            serde_json::from_str(r#"{ "type": "INFO_INSTALL_BEGIN", "data": { "pkgname": "figlet", "pkgversion": "2.2.5_1" } }"#)
                .unwrap();
        assert_eq!(describe(&ev).0.as_deref(), Some("Installing figlet"));
        assert_eq!(describe(&serde_json::json!({"type": "INFO_UNKNOWN"})), (None, None));
    }

    #[test]
    fn autostart() {
        let sys = "[Desktop Entry]\nExec=lunabsd-hello --autostart\n";
        assert!(!autostart_state(None, None));
        assert!(autostart_state(None, Some(sys)));
        assert!(!autostart_state(None, Some("[Desktop Entry]\nHidden=true\n")));
        // the user's entry wins, either way
        assert!(!autostart_state(Some(&autostart_entry(false)), Some(sys)));
        assert!(autostart_state(Some(&autostart_entry(true)), None));
        assert!(!autostart_state(Some("[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"), Some(sys)));
        assert!(autostart_entry(true).contains("Hidden=false"));
        assert!(autostart_entry(false).contains("Hidden=true"));
    }

    #[test]
    fn helper_output_with_a_daemon_left_running() {
        // the helper's last line, then a "daemon" that keeps both pipes open for 20 s
        let mut child = Command::new("sh")
            .args([
                "-c",
                r#"echo 'event {"type":"INFO_PROGRESS_TICK","data":{"current":1,"total":2}}'; echo oops >&2; echo 'done 3'; sleep 20 &"#,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let t0 = std::time::Instant::now();
        let mut events = 0;
        let (done, tail) = read_helper(child.stdout.take(), child.stderr.take(), |_| events += 1);
        let _ = child.wait();
        assert!(t0.elapsed().as_secs() < 8, "waited for the daemon: {:?}", t0.elapsed());
        assert_eq!(done, Some(3));
        assert_eq!(events, 1);
        assert_eq!(tail, "oops");
    }

    #[test]
    fn codes() {
        assert!(explain(126, "").starts_with("Cancelled"));
        assert!(explain(127, "").starts_with("Not allowed"));
        assert!(explain(127, "Error executing command as another user: No authentication agent found.")
            .starts_with("No password window"));
        assert_eq!(explain(2, "lunabsd-helper: no"), "It did not work (error 2): lunabsd-helper: no");
    }
}
