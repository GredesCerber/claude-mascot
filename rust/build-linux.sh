#!/usr/bin/env bash
# Build the one file for Linux, without any library of the system, into
# OUTPUT (default: target/linux). Needs rustup and musl-tools.
set -euo pipefail
cd "$(dirname "$0")"
out=${1:-target/linux}
target=x86_64-unknown-linux-musl
rustup target add "$target"
CC_x86_64_unknown_linux_musl=musl-gcc cargo build --locked --release --target "$target"
mkdir -p "$out"
install -m 755 "target/$target/release/claude-mascot" "$out/claude-mascot-linux-x86_64"
install -m 755 install-linux.sh "$out/install-linux.sh"
if readelf -d "$out/claude-mascot-linux-x86_64" | grep -q NEEDED; then
    echo "The program needs libraries of the system" >&2
    exit 1
fi
(cd "$out" && sha256sum claude-mascot-linux-x86_64 install-linux.sh >SHA256SUMS-linux)
ls -l "$out"
