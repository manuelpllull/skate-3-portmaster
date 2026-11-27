# Makes the game data (the SKATEVITA packs) from your own Skate 3 disc image. Linux-only tools, so it runs here.
# Ubuntu 24.04 (Python 3.12): the reference project's converter uses hashlib.file_digest, which needs 3.11 or newer.
FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates git curl unzip build-essential cmake pkg-config python3 python3-pip python3-numpy python3-pil \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/rustup CARGO_HOME=/cargo PATH=/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain nightly -c rust-src
WORKDIR /work/skate_vita
