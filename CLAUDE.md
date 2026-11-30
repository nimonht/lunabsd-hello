# lunabsd-hello: LunaBSD's welcome app

Part of LunaBSD; the project's rules and facts are in lunabsd-setup's
CLAUDE.md (../lunabsd-setup/CLAUDE.md next to this checkout): user-facing
text for non-experts, never claim something works unless it ran (say where:
CI's FreeBSD VM, the dev VM, real hardware).

- Installed systems only (never on the live image). Rust + cxx-qt + QML.
- Root work only through the helper with fixed verbs, started by pkexec,
  one polkit action per verb; never a root shell, never `pkexec sh -c`.
- `--self-test` (cxx-qt basics and the backend, from QML) and
  `--screenshots DIR` (every page) must pass in CI on FreeBSD 15.1, quarterly
  and latest; look at the pictures (artifact `hello-pages-*`) after UI changes.
- The QML components (LButton, Panel, PageHeader, MenuRow) are copies of
  lunabsd-installer's and read their colours and fonts from `app`: keep the
  look the same as the installer's.
- cxx-qt: a second `extern "RustQt"` block must name the type (`self: &Hello`);
  FreeBSD needs `/usr/local/lib` as a link path (build.rs).
- Packaged by lunabsd-pkg (its apps.conf, tools/build-app.sh): it needs
  `Cargo.lock` (built with `--locked`), `data/lunabsd-hello.desktop` and
  `data/lunabsd-hello.svg`, and `--self-test` passing off screen; its
  tests/app-test.sh installs the package on a fresh FreeBSD VM and runs real
  actions through pkexec (`--self-test --try-action ...`).
- "Show at start" follows XDG autostart: lunabsd-setup's finish stage writes
  the system's entry (/usr/local/etc/xdg/autostart), Hello writes the user's
  (`Hidden=true` for off), which wins. `--autostart` quits at once when it is
  off (Hyprland runs it from hypr-user.lua: no XDG autostart there).
- Quick local loop (Linux, Qt 6 from the distribution): cargo build, then
  `QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen ... --self-test`
  (without it, Qt on a systemd system sends QML's output to the journal).
  FreeBSD's Qt is older: CI decides.
