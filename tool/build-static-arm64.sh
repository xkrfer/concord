#!/usr/bin/env bash
set -euo pipefail

target=aarch64-unknown-linux-musl
out=${1:-concord-linux-arm64-static}
export LC_ALL=C
if [[ -z ${RUSTC_WRAPPER:-} ]] && rustc -vV | grep -Eq '^host: .*-linux-musl$'; then
    export RUSTC_WRAPPER="$PWD/tool/musl-host-rustc.sh"
fi
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-Ctarget-feature=+crt-static --remap-path-prefix=$PWD=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export CFLAGS_aarch64_unknown_linux_musl="${CFLAGS_aarch64_unknown_linux_musl:-} -DNDEBUG -ffile-prefix-map=$PWD=/src"
export CXXFLAGS_aarch64_unknown_linux_musl="${CXXFLAGS_aarch64_unknown_linux_musl:-} -DNDEBUG -ffile-prefix-map=$PWD=/src"
cargo build --locked --release --target "$target" -p concord-desktop --features jemalloc

core=${CARGO_TARGET_DIR:-target}/$target/release/concord
headers=$(readelf -hld "$core")
if ! grep -Eq 'Machine:.*AArch64' <<<"$headers" || grep -Eq 'INTERP|NEEDED' <<<"$headers"; then
    echo "Expected a static AArch64 Linux executable" >&2
    exit 1
fi
install -m 755 "$core" "$out"
