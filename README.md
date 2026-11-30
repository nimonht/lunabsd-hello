# lunabsd-hello

LunaBSD Hello: the welcome app of installed LunaBSD systems (as Linux
Hello is Linux's): what LunaBSD is and where its guide is, updating the
system, the package installer, a hardware report, Secure Boot, and the
settings LunaBSD manages. Rust, with Qt 6 and QML through
[cxx-qt](https://github.com/KDAB/cxx-qt); root actions only through a small
helper with fixed verbs, started by pkexec (one polkit action per verb).
The plan: [lunabsd-setup's docs/RESTRUCTURE.md](https://github.com/nimonht/lunabsd-setup/blob/main/docs/RESTRUCTURE.md).

**Status: the first pages.** Welcome (the guide, problem reports, the
website), Get started (update the system, the package installer), Settings
(firewall, remote login, printing, finding devices, the clock: read without
root, switched through the helper) and Maintenance (remove software nothing
needs, empty the download cache), in the installer's look. Every action is
`pkexec /usr/local/libexec/lunabsd-helper VERB` (lunabsd-setup's
`files/helper/`), on a thread, with pkg's progress events as the progress
bar. CI builds it on FreeBSD 15.1 (both package branches), runs the
self-test and the unit tests, and saves a picture of every page
(`--screenshots DIR`, the artifact `hello-pages-*`).

It opens at login on LunaBSD desktops until "Show at start" is switched off
(XDG autostart; `--autostart` for Hyprland). The `lunabsd-hello` package
(with its menu entry and icon from `data/`) comes from
[lunabsd-pkg](https://github.com/nimonht/lunabsd-pkg), built against each
package branch's Qt; lunabsd-setup installs it on desktops. Not yet: a run
on a real desktop with the password window.

**The cxx-qt test build** came first: cxx-qt has not been tested on FreeBSD by
its authors, so this first checks that it builds there and that QML gets
everything from Rust that the app will rely on: values from methods
(including in a binding that must follow its input), properties and signals
with arguments, each 100 times. FreeBSD's PyQt6 6.11.0 package loses every
value a slot returns (see lunabsd-installer), which is the kind of failure
this catches. CI builds it in FreeBSD 15.1 against the Qt of both package
branches and runs:

```sh
QT_QPA_PLATFORM=offscreen target/release/lunabsd-hello --self-test
```

Result (2026-11-30, CI): builds and passes all 600 checks on FreeBSD 15.1 with
Rust 1.98.1 + Qt 6.11.2 (quarterly) and Rust 1.99.1 + Qt 6.11.3 (latest),
the Qt that has the PyQt6 problem. One FreeBSD workaround, in `build.rs`: Qt's
`.prl` files name `-L"/usr/local/lib"` with the quotes, which cxx-qt passes
on as they are, so the linker gets `/usr/local/lib` from us.

The root helper's design rests on pkexec choosing a polkit action by the
helper's path *and its first argument* (`org.freedesktop.policykit.exec.path`
and `.argv1`), so that allowing one verb allows nothing else.
`tests/pkexec-test.sh` checks it in CI: on FreeBSD 15.1 with polkit 128 the
allowed verb runs as root, a refused one is "Not authorized", and a verb with
no action of its own falls back to pkexec's default (an administrator's
password). Whether KDE's or Hyprland's password window appears is something
only a real desktop shows.

Build (FreeBSD 15): `pkg install rust qt6-base qt6-declarative pkgconf`, then
`QMAKE=/usr/local/lib/qt6/bin/qmake cargo build --release`.
