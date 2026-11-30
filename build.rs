use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    // FreeBSD: the library folder Qt names comes through with its quotes
    // (-L"/usr/local/lib" in Qt's .prl files), so the libraries Qt links
    // from there (libGLX and libOpenGL from libglvnd) are not found. Name
    // the folder here as well.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("freebsd") {
        let base = std::env::var("LOCALBASE").unwrap_or_else(|_| "/usr/local".into());
        println!("cargo:rustc-link-search=native={base}/lib");
    }
    let mut module = QmlModule::new("com.lunabsd.hello");
    for qml in [
        "qml/Main.qml",
        "qml/SelfTest.qml",
        "qml/NavItem.qml",
        "qml/WelcomePage.qml",
        "qml/StartPage.qml",
        "qml/SettingsPage.qml",
        "qml/MaintenancePage.qml",
        "qml/LButton.qml",
        "qml/Panel.qml",
        "qml/PageHeader.qml",
        "qml/MenuRow.qml",
    ] {
        module = module.qml_file(qml);
    }
    CxxQtBuilder::new_qml_module(module)
        .files(["src/probe.rs", "src/hello.rs"])
        .build();
}
