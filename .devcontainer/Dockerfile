FROM rust:bookworm

ENV DEBIAN_FRONTEND=noninteractive \
    CARGO_BUILD_JOBS=2 \
    LIBGL_ALWAYS_SOFTWARE=1 \
    WGPU_BACKEND=gl

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl git pkg-config cmake clang lld libssl-dev \
    libgtk-3-dev libasound2-dev libudev-dev \
    libgl1-mesa-dev libgl1-mesa-dri libegl1-mesa-dev libvulkan1 mesa-vulkan-drivers \
    libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxrandr-dev \
    libxi-dev libxcursor-dev libxinerama-dev libx11-xcb-dev \
    libxcb1-dev libxcb-randr0-dev libxcb-xfixes0-dev libxcb-shape0-dev \
    xvfb x11vnc openbox novnc websockify \
    nodejs npm \
    && rm -rf /var/lib/apt/lists/*

RUN rustup toolchain install 1.97.0 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown \
    && rustup default 1.97.0

RUN useradd --create-home --shell /bin/bash vscode \
    && chown -R vscode:vscode /usr/local/cargo /usr/local/rustup

USER vscode
WORKDIR /workspaces
