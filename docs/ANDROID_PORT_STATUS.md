# Android port status

## Current state

The repository is a Rust workspace with a native eframe/egui desktop application. It is not an Android Gradle project and does not contain a Gradle wrapper. The generic Android CI template therefore cannot build it.

The previous workflow failed during Java/Gradle cache setup because no Gradle files were present. That failure does not indicate a Rust source-code failure.

## Android direction

The preferred investigation path is to adapt the existing eframe application for Android, rather than replace the Rust engine or pretend the desktop binary is an APK.

Before an APK workflow is added, the port must:

1. Add Android-specific eframe/winit activity configuration and an Android entry point.
2. Separate desktop-only functionality (process spawning, pseudo-terminal, desktop file dialogs, screenshots, and credential storage) behind platform-specific implementations or disable unsupported features on Android.
3. Confirm all workspace dependencies compile for `aarch64-linux-android`.
4. Add Android package metadata, app icon, permissions, and an application identifier.
5. Build and install an unsigned debug APK in CI, then test it on a real Android device.
6. Add signing only after the debug build and device tests pass. Signing credentials must be stored as GitHub Actions secrets and must never be committed.

## CI policy

Do not use a generic Gradle workflow for this Rust project. Add an Android build workflow only after the Android target and packaging structure exist. Until then, the existing Rust CI remains the source-code quality gate; it is not an Android APK build.

## Automation policy

Use scheduled or event-driven workflows only for concrete recurring tasks such as dependency checks, nightly builds, release packaging, or notifications. Avoid adding unrelated workflow templates that create noise or consume CI minutes without validating a real project capability.
