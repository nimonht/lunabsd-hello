# lunabsd-hello: LunaBSD's welcome app

Part of LunaBSD; the project's rules and facts are in lunabsd-setup's
CLAUDE.md (../lunabsd-setup/CLAUDE.md next to this checkout): user-facing
text for non-experts, never claim something works unless it ran (say where:
CI's FreeBSD VM, the dev VM, real hardware).

- Installed systems only (never on the live image). Rust + cxx-qt + QML.
- Root work only through the helper with fixed verbs, started by pkexec,
  one polkit action per verb; never a root shell, never `pkexec sh -c`.
- Right now this is the cxx-qt test build: `--self-test` must pass in CI
  (FreeBSD 15.1, quarterly and latest) before the app is written on it.
