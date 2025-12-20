# syntax=docker/dockerfile:1
# check=skip=FromPlatformFlagConstDisallowed;error=true
# We want to explicitly set the platform to ensure a constant host environment

# Images last updated on December 20th, 2025 (GMT)

# We need `rust-src` yet `stagex/pallet-rust` doesn't include it, so we fetch it ourselves
# TODO: Remove with https://codeberg.org/stagex/stagex/pulls/713
FROM stagex/core-git@sha256:6b3e0055f6aeaa8465f207a871db2c63a939cd7406113e9d769ff3b37239f3d0 AS git
FROM stagex/core-curl@sha256:bc8bab43d96a9167fbb85022ea773644a45ef335e7a9b747f203078973fa988e AS curl
FROM stagex/pallet-rust@sha256:9c38bf1066dd9ad1b6a6b584974dd798c2bf798985bf82e58024fbe0515592ca AS rust-src

COPY --from=git /usr/bin/git /usr/bin/
COPY --from=curl /usr/lib/libcurl* /usr/lib/
RUN git clone --branch "$(rustc --version | cut -d' ' -f2)" --depth 1 https://github.com/rust-lang/rust rust-src
# We initialize the submodules relevant to us here
RUN cd rust-src && git submodule update --init --checkout --recursive library/*

FROM --platform=linux/amd64 stagex/pallet-rust@sha256:9c38bf1066dd9ad1b6a6b584974dd798c2bf798985bf82e58024fbe0515592ca AS builder

# Install the `rust-src` component
RUN echo "rust-src" >> $(rustc --print sysroot)/lib/rustlib/components
RUN mkdir -p $(rustc --print sysroot)/lib/rustlib/src
COPY --from=git /usr/bin/git /usr/bin/
COPY --from=rust-src rust-src rust-src
# This is the Git commit for the Rust 1.88.0 release
RUN if [ ! "$(cd rust-src && git rev-parse HEAD)" = "6b00bc3880198600130e1cf62b8f8a93494488cc" ]; then echo "Unexpected Rust commit hash"; exit 2; fi
RUN mv rust-src $(rustc --print sysroot)/lib/rustlib/src/rust

# Add files for build
ADD patches /serai/patches
ADD common /serai/common
ADD crypto /serai/crypto
ADD networks /serai/networks
ADD message-queue /serai/message-queue
ADD processor /serai/processor
ADD coordinator /serai/coordinator
ADD substrate /serai/substrate
ADD orchestration/Cargo.toml /serai/orchestration/Cargo.toml
ADD orchestration/src /serai/orchestration/src
ADD mini /serai/mini
ADD tests /serai/tests
ADD Cargo.toml /serai
ADD Cargo.lock /serai
ADD AGPL-3.0 /serai

WORKDIR /serai

# Build the runtime
RUN cargo build --release -p serai-runtime --no-default-features

# Copy the artifact to its own image which solely exists to further export it
FROM busybox:musl
# Copy the artifact itself
COPY --from=builder /serai/target/release/serai_runtime.wasm /serai.wasm
# By default, copy the artifact to `/volume`, presumably a provided volume
CMD ["busybox", "cp", "/serai.wasm", "/volume/serai.wasm"]
