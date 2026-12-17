# Windows-Only Cleanup Design (Approach A)

**Goal:** Remove Linux, macOS, and Android CI/release infrastructure, non-Windows dependencies, standalone Unix/Linux/Android modules, Unix/Linux-only test suites, and non-Windows documentation from `croft-windows` so the repository builds and tests exclusively for Windows (`x86_64-pc-windows-msvc`), accelerating CI and release turnaround while keeping future upstream `vitali87/croft` merges manageable.

## Architecture & Scope
- **CI & Releases (`.github/workflows/`):** Keep only `ci.yml`, `release.yml`, and `ci-failure-report.yml`, all running on `windows-latest`. Delete `macos.yml`, `publish-crate.yml`, `version-bump.yml`, `tag.yml`, `sonarcloud.yml`, `issue-vetting.yml`, and `conflict-label.yml`. Build and publish `croft.exe`, `SHA256SUMS`, and `SHA256SUMS.sigstore.json` without Linux, macOS, Android, Homebrew, or crates.io jobs.
- **Cargo & Dependencies (`Cargo.toml`, `Cargo.lock`):** Drop `[target.'cfg(unix)'.dependencies]` (`libc` and Unix `async-lsp/stdio`), make `trash = "5.2"` unconditional, and simplify `[package.metadata.binstall]` to `croft.exe`. Retain `vendor/async-lsp` since Windows uses it. Remove Linux/macOS release helper scripts (`homebrew_formula.py`, `check_binstall_contract.py`, `check_tag_workflow.py`, and their tests).
- **Standalone Non-Windows Code, Tests & Docs:**
  - Remove Unix-only `src/session_host/*` submodules (`attach`, `connection`, `detach_chord`, `frame_write`, `inner_channel`, `launch`, `outbox`, `pty`, `server`, `swap`, `tests`) while keeping `identity`, `protocol`, `roster`, `sidecars`, and Windows stubs in `src/session_host.rs`.
  - Remove Unix-only `src/cloud/{daemon,mirror,ws_client}.rs` and `mod unix_auth` in `src/cloud/auth.rs`, keeping `config`, `crypto`, and native-Windows refusal stubs.
  - Remove Android/Termux support (`src/widgets/file_tree/android_trash.rs`, `src/termux.rs`, and Android/macOS trash cfg arms in `src/widgets/file_tree/deletion.rs`).
  - Remove standalone Unix/Linux test files (`src/app/tests/{collab,golden,key_ledger,right_click}.rs`, `src/app/tests/golden/`, `src/pair/tests.rs`, `src/git/recorded_calls.rs`, `src/remote/recorded_calls.rs`, `src/proc/record.rs`, `tests/fixtures/devcontainer-uid-ownership.sh`) and 4 trailing `#[cfg(all(test, unix))]` test modules (`src/collab_agent.rs`, `src/gui_path.rs`, `src/proc/find.rs`, `src/remote/config_push.rs`).
  - Remove `docs/{LINUX,MACOS,ANDROID}.md` and tests embedding `docs/LINUX.md` in `src/app/tests/keybindings.rs` and `src/app/tests/terminal_panes.rs`.
- **Preserved:** All Windows runtime/platform code and tests, the SSH remote client (`src/remote/*`), and small inline `#[cfg(unix)]` branches inside shared files to minimize merge conflicts with future upstream releases.

## Verification
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo check --locked --bin croft --tests` and `cargo check --locked --tests`
- `cargo build --locked --bin croft`
- `cargo nextest run --locked --no-fail-fast --test-threads 4` for `--test platform`, `--test cli`, and `--bin croft`
- Windows-only GitHub Actions `CI` (`main`) and `release` (`v0.2.258`) runs completing with `success`.
