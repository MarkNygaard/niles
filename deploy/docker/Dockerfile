# syntax=docker/dockerfile:1
#
# Multi-stage build for the `niles` binary. Built + pushed to GHCR by
# .github/workflows/image.yml; consumed by the kustomize manifests under
# deploy/kustomize/. See deploy/docker/README.md.

# ---- web bundle -------------------------------------------------------
# The config UI is bundled separately and embedded into the binary by the
# `ui` feature. Kept in its own stage so a Rust-only change doesn't
# reinstall node_modules, and so the Rust builder needs no JS toolchain.
FROM oven/bun:1 AS web
WORKDIR /web
COPY web/package.json web/bun.lock* ./
RUN bun install --frozen-lockfile
COPY web/ ./
RUN bun run build

# ---- builder ----------------------------------------------------------
FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
COPY --from=web /web/dist ./web/dist
# Which build this is: an ARG is in the RUN's environment, where
# `option_env!` reads it at compile time. A build without them, such as
# CI's compose job or a local one, is a dev build.
ARG NILES_GIT_SHA=""
ARG NILES_BUILD_TIME=""
# Cache the cargo registry + target dir across builds (BuildKit cache
# mounts). The binary must be copied OUT of the cache mount within the
# same RUN, since cache-mount contents aren't part of the image layer.
#
# niles-recognition depends on `ort` (onnxruntime) with the
# `download-binaries` feature, so this build pulls the ORT lib from the
# network. `ort` is `load-dynamic`, so the shared library it opens at
# runtime is not this one — the `deps` stage below fetches that.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release -p niles-bin --features ui \
 && cp target/release/niles /usr/local/bin/niles

# ---- onnx runtime + speaker model -------------------------------------
# Speaker recognition needs two files the Rust build does not produce.
#
# `ort` is built `load-dynamic`, which means it opens `libonnxruntime.so`
# at *runtime* and panics if it cannot. A runtime image without it does
# not degrade to "recognition off" — it dies the moment `[recognition]
# enabled` is true. Pinned to what ort 2.0-rc.12 asks for (`api-24` is
# onnxruntime 1.24.2); on a mismatch `GetApi(ORT_API_VERSION)` returns
# null and the assert behind it fires.
#
# The library comes from the Microsoft.ML.OnnxRuntime NuGet package, a zip
# with the same build under runtimes/linux-x64/native. The GitHub release
# tarball it used to come from went away with the microsoft/onnxruntime
# repository in November 2026.
#
# The ECAPA model is optional at build time. Until somebody has exported
# one (scripts/export-ecapa-onnx.py) and attached it to a release there
# is nothing to fetch, and an image that refused to build for want of it
# would block every deploy that has nothing to do with voices.
FROM debian:bookworm-slim AS deps
ARG ORT_VERSION=1.24.2
ARG ORT_SHA256=782564d3d68e87269ea1812cc94710ad06fe014faf093f01a6f89d0bd58719d3
ARG ECAPA_URL=""
ARG ECAPA_SHA256=""
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl unzip \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /deps
RUN curl -fsSL -o ort.nupkg \
      "https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime/${ORT_VERSION}/microsoft.ml.onnxruntime.${ORT_VERSION}.nupkg" \
 && echo "${ORT_SHA256}  ort.nupkg" | sha256sum -c - \
 && unzip -q ort.nupkg runtimes/linux-x64/native/libonnxruntime.so \
 && install -D runtimes/linux-x64/native/libonnxruntime.so /out/lib/libonnxruntime.so \
 && rm -rf ort.nupkg runtimes
# The directory is created either way, so the COPY below works whether
# or not a model was asked for.
RUN mkdir -p /out/share \
 && if [ -n "${ECAPA_URL}" ]; then \
      curl -fsSL -o /out/share/ecapa.onnx "${ECAPA_URL}" \
   && echo "${ECAPA_SHA256}  /out/share/ecapa.onnx" | sha256sum -c -; \
    fi

# ---- claude code ------------------------------------------------------
# The app's chat can be answered by Claude Code on the household's Claude
# subscription (`[integrations.claude_code]`). The native build is one
# self-contained executable, so the runtime image gets that file and no
# Node. Pinned, because Niles relies on its print-mode flags and its
# JSON output, and an unpinned CLI would change them under a deploy.
FROM debian:bookworm-slim AS claude
ARG CLAUDE_CODE_VERSION=2.1.267
RUN apt-get update  && apt-get install -y --no-install-recommends ca-certificates curl bash  && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL https://claude.ai/install.sh | bash -s "${CLAUDE_CODE_VERSION}"  && install -D "$(readlink -f /root/.local/bin/claude)" /out/claude  && /out/claude --version

# ---- pi ---------------------------------------------------------------
# The same assistant on a ChatGPT subscription (`[integrations.chatgpt]`)
# runs through pi, which is a Node program. Installed here and copied in,
# so npm and its cache stay out of the runtime image. Pinned: pi's model
# registry decides which ChatGPT models a subscription can reach at all
# (gpt-6-astra needs 0.85.1), and Niles relies on its flags and its JSON
# events. Bookworm, like the runtime, whose libstdc++ node links against.
FROM node:22-bookworm-slim AS pi
ARG PI_VERSION=0.85.1
RUN npm install -g "@earendil-works/pi-coding-agent@${PI_VERSION}"

# ---- runtime ----------------------------------------------------------
FROM debian:bookworm-slim AS runtime
# ca-certificates: TLS roots for outbound HTTPS (ElevenLabs, Cerebras, etc.).
# chrono-tz bundles the IANA database, so no tzdata package is needed for
# `home.timezone` resolution.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/*
RUN useradd --system --uid 10001 --user-group niles
COPY --from=builder /usr/local/bin/niles /usr/local/bin/niles
COPY --from=claude /out/claude /usr/local/bin/claude
# node and pi, and nothing else from npm.
COPY --from=pi /usr/local/bin/node /usr/local/bin/node
COPY --from=pi /usr/local/lib/node_modules/@earendil-works /usr/local/lib/node_modules/@earendil-works
RUN chmod +x /usr/local/lib/node_modules/@earendil-works/pi-coding-agent/dist/cli.js \
 && ln -s /usr/local/lib/node_modules/@earendil-works/pi-coding-agent/dist/cli.js /usr/local/bin/pi \
 && pi --version
# The extension that gives pi Niles's tools, alone in its directory: pi is
# handed this one file with `-e` and discovers nothing else.
COPY deploy/pi/niles.ts /usr/local/lib/niles/pi/niles.ts
# Named explicitly rather than left to the loader: the file is installed
# under its plain name, and ORT_DYLIB_PATH is the only thing `ort`
# consults before falling back to a system search that would not find it.
COPY --from=deps /out/lib/libonnxruntime.so /usr/local/lib/libonnxruntime.so
ENV ORT_DYLIB_PATH=/usr/local/lib/libonnxruntime.so
# Empty unless the build was given a model. `[recognition] model_path`
# points at /usr/local/share/niles/ecapa.onnx when there is one.
COPY --from=deps /out/share/ /usr/local/share/niles/
USER niles
# 8080 = HTTP API + /healthz · 10300 = Wyoming voice (idle without a satellite).
EXPOSE 8080 10300
ENTRYPOINT ["niles"]
# No config file: Niles runs on its defaults and what the app saves in
# the database. Pass `--config <file>` to start from one instead.
CMD ["serve"]
