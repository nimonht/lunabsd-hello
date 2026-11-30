//! LunaBSD Hello: the welcome app of installed LunaBSD systems.
//!   lunabsd-hello                      the window
//!   lunabsd-hello --self-test          checks, from QML, what the app relies on (exit 0: all good)
//!   lunabsd-hello --screenshots DIR    every page as DIR/N-name.png, then quit
//!   lunabsd-hello --autostart          at login: the window only when "Show at start" is on
//!   lunabsd-hello --self-test --try-action clean|autoremove|service:NAME:on|off
//!                                      also one real action through pkexec and the helper

pub mod hello;
pub mod probe;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

fn main() {
    if std::env::args().any(|a| a == "--autostart") && !hello::autostart_enabled() {
        return;
    }
    let page = if std::env::args().any(|a| a == "--self-test") { "SelfTest.qml" } else { "Main.qml" };
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(format!("qrc:/qt/qml/com/lunabsd/hello/qml/{page}").as_str()));
    }
    let code = app.as_mut().map(|app| app.exec()).unwrap_or(1);
    std::process::exit(code);
}
