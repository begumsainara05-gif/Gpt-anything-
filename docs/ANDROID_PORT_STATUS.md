# Android port status

## Current product baseline

This repository is a Rust workspace fork of Craft Anything. The desktop app and CLI contain the main project-building and inspection workflows. The existing browser app at `apps/craft-anything-web` is only a file/binary viewer; it is not the full website/app/game recreation product.

## Android status

**There is no working Android APK yet.** The generic Gradle template was incorrect because this repository has no Gradle project or `gradlew`. That workflow failed during Gradle cache setup, before compiling application code.

The UI uses eframe/egui, which supports Android, so an Android port is technically plausible. It is not automatic: the app currently starts through a desktop-oriented binary and pulls in desktop integrations.

## Port work required

1. Create an Android library entry point using eframe's Android activity integration and keep the desktop binary unchanged.
2. Make Android package metadata, app ID, display name, icons, and permissions explicit.
3. Audit and isolate desktop-only integrations: native file dialogs, clipboard access, window controls, desktop menus, screen capture, process/PTY management, update helpers, and OS credential storage.
4. Provide Android-safe alternatives or clearly disabled states for unsupported capabilities; do not silently pretend desktop features work on Android.
5. Cross-compile the Android app and its dependency graph for `aarch64-linux-android` on a GitHub-hosted runner.
6. Package a debug APK, upload it as a CI artifact, and install/test it on a real Android device before calling the port usable.
7. Add signing and release automation only after debug APK and device testing pass. Keep signing keys in repository secrets, never in source control.

## CI and automation policy

- The existing `.github/workflows/ci.yml` is the upstream project's main Rust quality gate.
- Keep CodeQL focused on languages actually present here: Rust and GitHub Actions.
- Do not keep generic Gradle or duplicate generic Rust templates.
- Add an Android APK workflow only when the Android entry point and packaging metadata exist.
- Use scheduled automation for concrete recurring checks (security/dependency review or nightly builds), not as a substitute for implementing product features.

## Definition of an Android MVP

The first acceptable Android milestone is a debug APK that launches, shows the GPT Anything interface, can configure a supported AI backend, and can complete one small supported project workflow without requiring desktop-only integrations. Broader feature parity comes later.
