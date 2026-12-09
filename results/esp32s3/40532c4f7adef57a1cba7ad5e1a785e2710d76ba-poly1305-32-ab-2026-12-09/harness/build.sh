#!/usr/bin/env bash
# Usage: build.sh <image-name> <rind-tree>
# Copies firmware/ to fw-<image-name>/ with rind's path set to <rind-tree>,
# builds it with the esp toolchain, and copies the ELF to images/.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
name=${1:?image name}; tree=$(cd "${2:?rind tree}" && pwd)
# ESP_DEPS holds esp-download/toolchain/rust-nightly-<host> (esp rustc 1.97.0.0),
# esp-tools/bin (espflash 4.7.0, ldproxy) and .embuild/espressif (ESP-IDF v5.5.1).
deps=${ESP_DEPS:?set ESP_DEPS}
esp="$deps/esp-download/toolchain/rust-nightly-x86_64-unknown-linux-gnu"
gcc=$(echo "$deps"/.embuild/espressif/tools/xtensa-esp-elf/*/xtensa-esp-elf/bin)
export RUSTC="$esp/rustc/bin/rustc"
export PATH="$esp/cargo/bin:$esp/rustc/bin:$deps/esp-tools/bin:$gcc:$PATH"
export LIBCLANG_PATH=${LIBCLANG_PATH:?set LIBCLANG_PATH to a libclang directory}
export ESP_IDF_TOOLS_INSTALL_DIR="custom:$deps/.embuild/espressif"
export RIND_POLY_IMAGE="$name"
fw="$here/fw-$name"
rm -rf "$fw/src" && mkdir -p "$fw"
cp -r "$here/firmware/src" "$here/firmware/build.rs" "$here/firmware/sdkconfig.defaults" "$here/firmware/.cargo" "$fw/"
sed "s|@RIND@|$tree|" "$here/firmware/Cargo.toml" > "$fw/Cargo.toml"
[ -f "$fw/Cargo.lock" ] || cp "$here/firmware/Cargo.lock" "$fw/Cargo.lock"
cd "$fw"
"$esp/cargo/bin/cargo" build --release
mkdir -p "$here/img-$name"
cp target/xtensa-esp32s3-espidf/release/rind-poly1305-esp32s3 "$here/img-$name/$name.elf"
sha256sum "$here/img-$name/$name.elf"
