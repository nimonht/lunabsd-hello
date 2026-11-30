//! LunaBSD Hello. For now the cxx-qt test build: `--self-test` checks, from
//! QML, everything the app will rely on, and exits 0 only if all of it works.

pub mod probe;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

fn main() {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/com/lunabsd/hello/qml/main.qml"));
    }
    let code = app.as_mut().map(|app| app.exec()).unwrap_or(1);
    std::process::exit(code);
}
