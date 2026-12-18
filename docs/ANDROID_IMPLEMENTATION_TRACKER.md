# GPT Anything Android port: implementation tracker

This tracker separates an actual phone build from a desktop build that merely passes Rust CI.

## Current baseline

- The inherited project is a Rust workspace with an eframe/egui desktop app, CLI/MCP server, and a small WASM file viewer.
- The WASM viewer is not the full rebuild interface.
- The generic Gradle workflow was removed in the CI cleanup PR because there is no Gradle project in this repository.
- eframe supports Android, but the application still needs an Android activity entry point and platform-specific dependency work.

## Milestone A — Android core compatibility

- [x] Cross-compile the platform, engine, AI, and setup crates for aarch64-linux-android (GitHub Actions passed).
- [ ] Record and fix Android-only dependency/compiler blockers.
- [x] Gate desktop-only UI updates, file dialogs, and clipboard integrations by target; Android now displays explicit notices for unsupported file selection/report export.
- [ ] Keep unsupported functions visibly unavailable rather than allowing runtime crashes.

The Android target audit workflow cross-compiles the platform, engine, AI, and setup crates; the portable core check passed in CI. A second check also targets the Android cdylib app shell and remains pending verification. The workflow dynamically selects the newest stable Android SDK platform and NDK published to the runner's SDK package catalog. Android SAF single-file selection and report export are implemented; folder/tree selection, multi-file selection, extracted-picture save dialogs, and clipboard image paste remain unavailable. Unsupported actions show explicit notices rather than silently failing.

## Milestone B — Android application shell

- [x] Add an Android cdylib entry point using the eframe Android activity integration.
- [ ] Verify the existing CraftApp and UI dependency graph compile for Android (app-shell CI check pending).
- [ ] Complete Android packaging metadata and manifest; package ID, app label, and minimum SDK are configured. Verify launcher icon in the APK.
- [ ] Configure app-private storage and Android-safe key storage.

## Milestone C — Debug APK

- [ ] Build a debug APK on GitHub-hosted runners.
- [ ] Upload the APK as a short-lived Actions artifact.
- [ ] Install and test on a physical Android device.
- [ ] Verify keyboard, touch, rotation, storage access, network access, and background/resume behavior.

## Milestone D — Phone-first usability

- [ ] Review every core screen at phone width.
- [ ] Replace desktop-only menus and dialogs with mobile controls.
- [ ] Confirm the project creation, study, build, check, and refinement flow works end to end.

## Milestone E — Release

- [ ] Complete privacy, licensing, attribution, and support information.
- [ ] Add release signing through repository secrets only after debug testing.
- [ ] Publish a versioned APK and release notes.

No milestone is considered complete from a workflow badge alone; the APK and real-device behavior must be verified.


## Android SAF file access update
- Added `robius-file-picker 0.3.1` for Android system document selection and report creation.
- Android minimum SDK is now API 26 (Android 8.0), required by the picker's Android helper.
- Android can select one file at a time for target-file, agent-program, picture, and message-attachment flows. Selected SAF content is copied into app cache before the picker-owned temporary file is released.
- Android report export now uses the system create-document flow.
- Still not implemented: folder/tree selection (needed for project roots and game folders) and multi-file selection. Extracted game pictures now export to a temporary file and then use the Android SAF create-document flow; this still needs CI and device verification. The picker crate used here does not expose folder picking.
- Physical-device testing remains required for document-provider compatibility, keyboard/IME, rotation, and lifecycle behavior.
