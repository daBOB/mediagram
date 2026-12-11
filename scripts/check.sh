#!/usr/bin/env bash
#
# Everything that must be true before work leaves this machine.
#
# One script rather than a list inside a hook, so the same commands run from a
# terminal, from the pre-push hook, and from CI if this repo ever gains a
# remote. The whole thing takes a few seconds; there is no fast subset worth
# maintaining separately.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# A check is a full run, not an edit loop, so incremental caches only pile up:
# left on, they grew the workspace's Cargo output to hundreds of gigabytes.
export CARGO_INCREMENTAL=0

step() { printf '\n\033[1m==> %s\033[0m\n' "$1"; }

step "cargo audit (RustSec advisories)"
# A vulnerability fails; unmaintained and yanked crates only warn. Skipped rather than failed when the tool is
# not installed, like the other tool-dependent steps below.
if command -v cargo-audit >/dev/null; then
  cargo audit
else
  echo "skipping: cargo-audit is not installed (run 'cargo install cargo-audit')"
fi

step "clippy (warnings are errors)"
cargo clippy --all-targets --all-features -- -D warnings

step "cargo test"
cargo test --all

step "game protocol types are committed"
# cargo test regenerates them from the Rust protocol (ts-rs); a diff means the client was built against stale ones.
if ! git diff --exit-code -- crates/mediagram-game/client/src/protocol ||
  [ -n "$(git ls-files --others --exclude-standard -- crates/mediagram-game/client/src/protocol)" ]; then
  echo "the game protocol types changed: commit crates/mediagram-game/client/src/protocol"
  exit 1
fi

step "Spieltisch's Kotlin bindings match its core"
# Generated from a host build, which carries the same uniffi metadata as the Android libraries; a diff means
# the app was built against a stale surface.
bindings="$(mktemp -d)"
trap 'rm -rf "$bindings"' EXIT
cargo build -q -p spieltisch-core
cargo run -q -p spieltisch-core --features cli --bin uniffi-bindgen -- generate \
  --library "${CARGO_TARGET_DIR:-target}/debug/libspieltisch_core.so" --language kotlin --no-format --out-dir "$bindings"
if ! sed 's/[[:blank:]]*$//' "$bindings/uniffi/spieltisch_core/spieltisch_core.kt" |
  diff -q - android/spieltisch/src/main/kotlin/uniffi/spieltisch_core/spieltisch_core.kt >/dev/null; then
  echo "Spieltisch's bindings are stale: run scripts/generate-spieltisch-bindings.sh"
  exit 1
fi

step "bun test"
# Skipped rather than failed when the player's dependencies are not installed:
# the uploader is usable without them, and an absent node_modules is a setup
# state, not a broken change.
if [ -d web/node_modules ]; then
  (cd web && bun run lint)
  (cd web && bun test)
else
  echo "skipping: web dependencies are not installed (run 'cd web && bun install')"
fi

step "funstation doctor tests"
# Standard library only, so nothing to install first.
(cd scripts/funstation/doctor && python3 -m unittest discover -s tests)

step "funstation iPhone tests"
(cd scripts/funstation/iphone && python3 -m unittest discover -s tests)

step "bumper kit tests"
# The ones that need no Blender; test_bumper_letters.py runs inside it and says how.
(cd crates/mediagram-game/tools/kopfnuss-bumpers && python3 test_bumper_timeline.py && python3 test_bumper_rounds.py &&
  python3 test_bumper_sound_takes.py && python3 test_bumper_built_from.py && python3 test_bumper_film_files.py)

step "game client typecheck and tests"
if [ -d crates/mediagram-game/client/node_modules ]; then
  (cd crates/mediagram-game/client && bun run typecheck && bun test)
else
  echo "skipping: game client dependencies are not installed (run 'cd crates/mediagram-game/client && bun install')"
fi

step "gradle test and lint"
# Skipped rather than failed when there is no Android SDK: the uploader and
# the player are usable without one, and an absent SDK is a setup state, not
# a broken change. Neither task needs the cross-compiled native core, so this
# stays a Kotlin-only build with no Rust toolchain in it.
if [ -n "${ANDROID_HOME:-}" ]; then
  # `:core:model` is a plain JVM module: it has `test`, not `testDebugUnitTest`,
  # so it is named here or its tests never run. compileDebugAndroidTestKotlin
  # catches an instrumented test that does not compile without needing a device
  # connected — testDebugUnitTest and lint never touch the androidTest source set.
  # That includes core:rust's RealCoreContractTest, which holds the real core to
  # core:testing's CoreContract, and core:data's EncryptedSettingsTest; running
  # them still takes a device (connectedDebugAndroidTest). testDebugUnitTest and lint run in every
  # module, Spieltisch's (:spieltisch) included. The controller builds two apps, so its tests carry
  # the app's name and are named here.
  (cd android && ./gradlew testDebugUnitTest :core:model:test :controller:testSpieltischDebugUnitTest lint :ui-tv:compileDebugAndroidTestKotlin :core:ffmpeg:compileDebugAndroidTestKotlin \
    :core:rust:compileDebugAndroidTestKotlin :core:data:compileDebugAndroidTestKotlin)
else
  echo "skipping: no Android SDK (set ANDROID_HOME to run the Android checks)"
fi

printf '\n\033[1;32m==> all checks passed\033[0m\n'
