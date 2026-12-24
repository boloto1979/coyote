#!/bin/bash
set -euo pipefail

rust=1.94.1
rustup=1.29.4
node=v22.23.4
nfpm=2.49.2

download() {
    curl -fsSL -o "$2" "$1"
    echo "$3  $2" | sha256sum -c --quiet
}

export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -yqq --no-install-recommends \
    build-essential ca-certificates curl git libasound2-dev libdbus-1-dev \
    libgtk-layer-shell-dev librsvg2-dev libwayland-dev libwebkit2gtk-4.1-dev \
    libxkbcommon-dev pkg-config xz-utils > /dev/null

cd /tmp
download "https://static.rust-lang.org/rustup/archive/$rustup/x86_64-unknown-linux-gnu/rustup-init" \
    rustup-init dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
download "https://nodejs.org/dist/$node/node-$node-linux-x64.tar.xz" \
    node.tar.xz 1805bcd35e6815559bd2eb97db438d3fdb0eb3a5e6a977b7c1badca76337e9ce
download "https://github.com/goreleaser/nfpm/releases/download/v$nfpm/nfpm_${nfpm}_Linux_x86_64.tar.gz" \
    nfpm.tar.gz 494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15
chmod +x rustup-init
./rustup-init -qy --profile minimal --default-toolchain "$rust"
mkdir node
tar -xJf node.tar.xz -C node --strip-components 1
tar -xzf nfpm.tar.gz nfpm
export PATH="$HOME/.cargo/bin:/tmp/node/bin:/tmp:$PATH"

mkdir /tmp/coyote
tar -C /source --exclude=./target --exclude=./.git --exclude=node_modules --exclude=./ui/dist -cf - . |
    tar -C /tmp/coyote -xf -
cd /tmp/coyote
(cd ui && npm ci --no-fund --no-audit && npm run build)
cargo build --release --locked -p app-desktop
cargo build --release --locked -p app-applet
cargo test --release --locked --workspace
strip target/release/app-desktop target/release/app-applet

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export VERSION
for format in deb rpm; do
    nfpm package --config packaging/nfpm.yaml --packager "$format" --target /packages/
done
chown "$OWNER" /packages/*
