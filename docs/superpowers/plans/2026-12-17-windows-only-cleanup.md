# Windows-Only Cleanup Implementation Plan

> **For agentic workers:** Follow `superpowers:verification-before-completion` before committing/pushing.

**Goal:** Remove Linux, macOS, and Android CI/release jobs, non-Windows deps/scripts, standalone Unix/Android modules, Linux/Unix-only test suites, and non-Windows docs (Approach A) while keeping Windows functionality and `src/remote/*` intact.

**Spec:** [2026-12-17-windows-only-cleanup-design.md](../specs/2026-12-17-windows-only-cleanup-design.md)

## Tasks

- [x] **Task 1:** Write design spec and implementation plan.
- [x] **Task 2:** Simplify `.github/workflows/` (`ci.yml`, `release.yml`, `ci-failure-report.yml`) to Windows-only and remove 7 non-Windows/upstream workflows.
- [x] **Task 3:** Clean up `Cargo.toml` (remove Unix target deps, move `trash` to `[dependencies]`, simplify binstall metadata, drop `/src/app/tests/golden/` exclude) and remove non-Windows scripts.
- [x] **Task 4:** Delete standalone Unix/Linux/Android modules, test files, inline `#[cfg(all(test, unix))]` blocks, and `docs/{LINUX,MACOS,ANDROID}.md`, updating module wiring cleanly.
- [x] **Task 5:** Refresh `Cargo.lock` and run full Windows verification (`fmt`, `clippy`, `check`, `build`, `platform`, `cli`, `--bin croft`).
- [x] **Task 6:** Commit on `devel`, push `devel`, fast-forward `main`, re-tag `v0.2.258`, push `main` + `v0.2.258`, and verify green Windows-only GitHub Actions `CI` and published `v0.2.258` release.
