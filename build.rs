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
    CxxQtBuilder::new_qml_module(QmlModule::new("com.lunabsd.hello").qml_file("qml/main.qml"))
        .files(["src/probe.rs"])
        .build();
}
