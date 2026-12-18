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

The Android target audit workflow cross-compiles the platform, engine, AI, and setup crates. The first run passed. A second check now also targets the Android cdylib app shell. It dynamically selects the newest stable Android SDK platform and NDK published to the runner's SDK package catalog, instead of pinning an older API/NDK release. It is not an APK build. Android Storage Access Framework (SAF) file selection, report export, and clipboard replacement are still outstanding; these are explicitly surfaced as unavailable rather than silently failing. It uses the Android SDK manager on the hosted runner to accept SDK licenses and install the NDK. The license pipeline is configured to tolerate the expected early exit of the `yes` input process without hiding an SDK manager failure.

## Milestone B — Android application shell

- [x] Add an Android cdylib entry point using the eframe Android activity integration.
- [ ] Verify the existing CraftApp and UI dependency graph compile for Android (new app-shell CI check pending).
- [ ] Complete Android packaging metadata, icon, minimum SDK, and manifest; package ID and app label are configured.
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
