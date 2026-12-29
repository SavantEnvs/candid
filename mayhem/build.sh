#!/usr/bin/env bash
#
# mayhem/build.sh — build the cargo-fuzz targets (additive crate in mayhem/fuzz, ASan via RUSTFLAGS)
# plus the project's own test binaries (normal flags) that mayhem/test.sh runs.
#
# Runs in the commit image as `mayhem` in /mayhem. CARGO_HOME/RUSTUP_HOME are pinned by the
# Dockerfile ENV at /opt/toolchains/rust. No `--offline` here: the first (online) build fills
# the registry cache; the air-gapped re-run exports CARGO_NET_OFFLINE=true.
set -euo pipefail

[ -n "${SOURCE_DATE_EPOCH:-}" ] || unset SOURCE_DATE_EPOCH
: "${MAYHEM_JOBS:=$(nproc)}"
export CARGO_BUILD_JOBS="$MAYHEM_JOBS"
# DWARF <= 3 on rustc nightly: -Zdwarf-version=3 (llvm-args=-gdwarf-3 is not accepted by rustc).
: "${RUST_DEBUG_FLAGS:=-C debuginfo=2 -Zdwarf-version=3}"

cd "$SRC"

# Upstream's rust-toolchain.toml asks for `stable` + wasm32; the image has only the pinned
# nightly, so pin the toolchain explicitly (also set by the Dockerfile ENV).
if [ -z "${RUSTUP_TOOLCHAIN:-}" ]; then
  RUSTUP_TOOLCHAIN="$(rustup toolchain list | sed -n 's/ .*//; 1p')"
  export RUSTUP_TOOLCHAIN
fi

# 1) Project test binaries, NORMAL flags (no sanitizer), for mayhem/test.sh.
(
  unset RUSTFLAGS
  export CARGO_TARGET_DIR="$SRC/target"
  cargo test --no-run -p ic_principal -p candid_parser -p candid --all-features
)

# 2) Sanitized fuzz binaries. Rust ignores clang's $SANITIZER_FLAGS (ASan+UBSan); the Rust equivalent is
#    -Zsanitizer=address below, with --debug-assertions (overflow/UB checks) on in cargo fuzz build.
# The ASan runtime shipped with rustc carries DWARF-5 CUs (we cannot rebuild it). The DWARF gate reads the
# FIRST compile unit, so lsan_off.o (DWARF 3, ours) is placed first on the link line with -Zpre-link-arg.
# LeakSanitizer off at build time: link mayhem/lsan_off.c (compiled by name via $CC) into each fuzz binary.
mkdir -p "$SRC/mayhem/fuzz/target"
"${CC:-clang}" ${SANITIZER_FLAGS:-} -g -gdwarf-3 -c mayhem/lsan_off.c -o "$SRC/mayhem/fuzz/target/lsan_off.o"

export RUSTFLAGS="${RUSTFLAGS:-} -Zpre-link-arg=$SRC/mayhem/fuzz/target/lsan_off.o --cfg fuzzing -Zsanitizer=address -Cforce-frame-pointers $RUST_DEBUG_FLAGS"

FUZZ_DIR="mayhem/fuzz"
TRIPLE="x86_64-unknown-linux-gnu"
FUZZ_TARGETS=()
for f in "$FUZZ_DIR"/fuzz_targets/*.rs; do
  FUZZ_TARGETS+=("$(basename "${f%.*}")")
done
[ "${#FUZZ_TARGETS[@]}" -gt 0 ] || { echo "ERROR: no fuzz targets" >&2; exit 1; }

echo "RUSTFLAGS=$RUSTFLAGS"
echo "targets: ${FUZZ_TARGETS[*]}"
for t in "${FUZZ_TARGETS[@]}"; do
  echo "--- building fuzz target: $t ---"
  cargo fuzz build --fuzz-dir "$FUZZ_DIR" -O --debug-assertions "$t"
  bin="$SRC/$FUZZ_DIR/target/$TRIPLE/release/$t"
  [ -x "$bin" ] || { echo "ERROR: expected fuzz binary not found at $bin" >&2; exit 1; }
  cp "$bin" "/mayhem/$t"
  echo "built /mayhem/$t"
done
echo "build.sh complete"
