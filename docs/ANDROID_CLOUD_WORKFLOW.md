# Running GPT Anything from Android with a cloud workspace

This repository's full product is a native Rust desktop application. The included browser
application (`apps/craft-anything-web`) is currently a limited file-identification and binary
triage viewer; it is **not** the full website/app/game study-and-build interface.

For an Android-only maintainer, this repository provides a GitHub Codespaces development
container. It runs the native desktop app in a private virtual Linux desktop and streams that
desktop to a browser tab using noVNC.

## What this environment provides

- Rust stable, Cargo, rustfmt, Clippy and the `wasm32-unknown-unknown` target.
- Linux libraries used by the native egui/wgpu application.
- A virtual X11 display, Openbox and a browser-accessible remote desktop.
- Node.js/npm for working with generated web projects.
- A two-job Cargo build limit to reduce memory pressure.

The desktop is not a native Android build. Compilation and execution happen in the Codespace.
The forwarded desktop port is configured as **private**; do not change it to public.

## Create the Codespace from an Android phone

1. Open the GPT Anything repository in a browser:  
   https://github.com/begumsainara05-gif/Gpt-anything-
2. Switch to the `feature/android-cloud-desktop` branch.
3. Open **Code → Codespaces → Create codespace on feature/android-cloud-desktop**.
4. Choose the smallest suitable machine first. Check the current Codespaces quota and billing
   page before creating it; compute and storage allowances depend on the account and usage.
5. Wait for the container build to finish. The first image build and Rust dependency compilation
   can take time and use significant disk space.

## Start the desktop

In the Codespaces terminal, run:

```bash
bash .devcontainer/start-desktop.sh
```

When Codespaces reports port **6080** as forwarded, open that port in the browser. Keep its
visibility private. The noVNC page displays the Linux desktop; GPT Anything launches after its
first compilation.

If the app fails to start, inspect:

```bash
tail -n 100 /tmp/gpt-anything-xvfb.log
tail -n 100 /tmp/gpt-anything-x11vnc.log
tail -n 100 /tmp/gpt-anything-novnc.log
```

Stop the running app with Ctrl+C in the terminal. Stop the Codespace itself when finished so it
does not continue consuming compute time.

## Useful development commands

Run these from the repository root:

```bash
# Confirm the toolchain
rustc --version
cargo --version

# Check repository formatting and architecture rules
cargo xtask fmt --check
cargo xtask layers
cargo xtask locks

# Check the browser-safe Rust crates
cargo xtask wasm

# Build the native desktop app
cargo build -p craft-anything

# Build the command-line app
cargo build -p craft-anything-cli

# Run focused tests for a crate you changed
cargo test -p craft-anything-engine
```

The full `cargo xtask ci` / `cargo test --workspace` suite is much heavier. Run it when the
Codespace has enough time, memory and disk; never report it as passed unless it actually finishes.

## AI builder setup

The desktop application does not include a hosted AI account. The existing builder integration
expects a supported coding-agent CLI to be installed and authenticated by its owner in that
environment. Do not paste API keys or login tokens into source files, terminal transcripts,
commits or screenshots. Configure a provider only after reviewing its current pricing and terms.
A Codespace is temporary compute, so sign-in may need to be repeated when the environment is
recreated.

## Current limits

- The native desktop is streamed to the phone; touch, keyboard and screen size may feel less
  natural than a purpose-built mobile interface.
- GPU acceleration may be unavailable. The container requests software OpenGL; performance can
  be slower than a physical desktop.
- Browser port forwarding is for private development access, not public hosting.
- The browser-only viewer does not provide the complete rebuild workflow.
- Android device inspection, native iOS/macOS tools and hardware-dependent integrations remain
  unavailable unless the relevant device or host OS is connected.
- Codespaces is not guaranteed to be free for every account or every usage pattern. Check the
  current allowance before starting and stop the machine when idle.

## Safety and repository workflow

Work on a feature branch, inspect diffs, run relevant checks, and open a pull request for review.
Do not commit credentials or generated build output. Preserve the upstream MIT / Apache-2.0
licence files, notices and attribution. Do not force-push, merge, publish or release without
explicit approval.
