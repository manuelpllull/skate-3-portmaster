#!/bin/bash
# Builds the R36S / PortMaster binary in the cross-build container and puts it in the package folder.
#   port/r36s/build.sh          release build, stripped
set -e
cd "$(dirname "$0")/../.."
ROOT=$(pwd -W 2>/dev/null || pwd)
export MSYS_NO_PATHCONV=1
docker build -t skate-r36s-build port/r36s/docker
docker run --rm -v "$ROOT:/src" -v skate-r36s-cargo:/cargo -v skate-r36s-target:/target \
  -e CARGO_TARGET_DIR=/target -e RUSTFLAGS="-Z tune-cpu=cortex-a35" skate-r36s-build sh -c '
    cargo build --release -p skate-vita --target aarch64-unknown-linux-gnu &&
    aarch64-linux-gnu-strip -o /src/port/r36s/package/skate3/skate3/skate3.aarch64 \
      /target/aarch64-unknown-linux-gnu/release/skate-vita'
ls -l port/r36s/package/skate3/skate3/skate3.aarch64
