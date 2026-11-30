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
