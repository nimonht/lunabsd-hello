//! The test build's object: what QML must get from Rust (the PyQt6 6.11.0
//! package on FreeBSD lost every value a slot returned; lunabsd-installer's
//! CLAUDE.md): values from methods, properties, signals with arguments.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, count)]
        #[qproperty(QString, label)]
        #[qproperty(bool, selftest)]
        type Probe = super::ProbeRust;

        #[qinvokable]
        fn twice(&self, x: i32) -> i32;

        #[qinvokable]
        fn greet(&self, name: &QString) -> QString;

        #[qinvokable]
        fn even(&self, x: i32) -> bool;

        #[qinvokable]
        fn ping(self: Pin<&mut Self>, x: i32);

        #[qsignal]
        fn pinged(self: Pin<&mut Self>, value: i32);
    }
}

use core::pin::Pin;
use cxx_qt_lib::QString;

pub struct ProbeRust {
    count: i32,
    label: QString,
    selftest: bool,
}

impl Default for ProbeRust {
    fn default() -> Self {
        Self {
            count: 0,
            label: QString::from(""),
            selftest: std::env::args().any(|a| a == "--self-test"),
        }
    }
}

impl qobject::Probe {
    pub fn twice(&self, x: i32) -> i32 {
        x * 2
    }

    pub fn greet(&self, name: &QString) -> QString {
        QString::from(format!("Hello, {name}").as_str())
    }

    pub fn even(&self, x: i32) -> bool {
        x % 2 == 0
    }

    pub fn ping(mut self: Pin<&mut Self>, x: i32) {
        self.as_mut().set_label(QString::from(format!("pinged {x}").as_str()));
        self.as_mut().pinged(x);
    }
}
