# Cross-build environment for the R36S / PortMaster build of skate (aarch64, glibc 2.31).
# Ubuntu 20.04 on purpose: the binary links against its glibc 2.31 sysroot, so it also runs on
# the older ArkOS-era firmware. Nothing from the device is needed at build time, because SDL2 and
# GLES are loaded at run time (dlopen), not linked.
#
#   docker build -t skate-r36s-build port/r36s/docker
#   docker run --rm -v "$PWD":/src -v skate-r36s-cargo:/cargo skate-r36s-build \
#       cargo build --release -p skate-vita --target aarch64-unknown-linux-gnu
FROM ubuntu:20.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates curl build-essential pkg-config git python3 glslang-tools \
        gcc-aarch64-linux-gnu libc6-dev-arm64-cross \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/rustup CARGO_HOME=/cargo PATH=/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal \
        --default-toolchain nightly -c rust-src -t aarch64-unknown-linux-gnu
ENV CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc
WORKDIR /src
