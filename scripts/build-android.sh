#!/usr/bin/env bash
# Build the Mandala APK. Default target is a phone (arm64); set TARGET to
# x86_64-linux-android for the emulator.
set -euo pipefail
cd "$(dirname "$0")/.."

SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "$SDK" ]; then
  for candidate in "$HOME/AppData/Local/Android/Sdk" "$HOME/Android/Sdk"; do
    if [ -d "$candidate" ]; then
      SDK="$candidate"
      break
    fi
  done
fi
if [ -z "$SDK" ] || [ ! -d "$SDK/platforms" ]; then
  echo "error: set ANDROID_HOME to an Android SDK with a platform installed" >&2
  exit 1
fi
export ANDROID_HOME="$SDK"
export ANDROID_SDK_ROOT="$SDK"

NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [ -z "$NDK" ]; then
  # Prefer NDK 27; newer NDKs can drop toolchains that older cargo-apk2 expects.
  NDK="$(ls -d "$SDK"/ndk/27.* 2>/dev/null | sort -V | tail -1 || true)"
  [ -n "$NDK" ] || NDK="$(ls -d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -1 || true)"
fi
if [ -z "$NDK" ] || [ ! -d "$NDK" ]; then
  echo "error: set ANDROID_NDK_HOME to an installed Android NDK" >&2
  exit 1
fi
export ANDROID_NDK_HOME="$NDK"
export ANDROID_NDK_ROOT="$NDK"
echo "==> SDK: $SDK"
echo "==> NDK: $NDK"

# Slint's Android backend reads android.jar directly, and cannot parse
# platform folders such as android-37.0. Use a plain integer platform.
ANDROID_JAR="${ANDROID_JAR:-}"
if [ -z "$ANDROID_JAR" ]; then
  for version in 35 34 36; do
    if [ -f "$SDK/platforms/android-$version/android.jar" ]; then
      ANDROID_JAR="$SDK/platforms/android-$version/android.jar"
      break
    fi
  done
fi
if [ -z "$ANDROID_JAR" ] || [ ! -f "$ANDROID_JAR" ]; then
  ANDROID_JAR="$(ls "$SDK"/platforms/android-*/android.jar 2>/dev/null | head -1 || true)"
fi
if [ -z "$ANDROID_JAR" ]; then
  echo "error: no android.jar found; install an SDK platform" >&2
  exit 1
fi
export ANDROID_JAR

# A standalone rustc can sit before rustup's shim in PATH. Use rustup's
# stable toolchain so the Android standard library is found.
if [ -x "$HOME/.cargo/bin/rustup" ]; then
  RUSTC_PATH="$("$HOME/.cargo/bin/rustup" which --toolchain stable rustc 2>/dev/null || true)"
  if [ -n "$RUSTC_PATH" ]; then
    export PATH="$(dirname "$RUSTC_PATH"):$HOME/.cargo/bin:$PATH"
  fi
fi

TARGET="${TARGET:-aarch64-linux-android}"
if command -v rustup >/dev/null 2>&1; then
  rustup target add "$TARGET" >/dev/null
fi

python scripts/make-icon.py

# Skia's prebuilt objects need a newer libc++ than NDK 27 ships. Stage the
# matching runtime from NDK 30, even though the Rust link uses NDK 27 (NDK 30
# conflicts with Rust's own std when linking). cargo-apk2 packages these.
RUNTIME_LIBS="$PWD/target/android-runtime-libs"
CPP_NDK="$(ls -d "$SDK"/ndk/30.* 2>/dev/null | sort -V | tail -1 || true)"
if [ -z "$CPP_NDK" ]; then
  echo "warning: NDK 30 not found; Skia may fail to load without its libc++" >&2
  CPP_NDK="$NDK"
fi
if [ -d "$CPP_NDK" ]; then
  HOST_TAG="windows-x86_64"
  case "$(uname -s)" in
    Linux*) HOST_TAG="linux-x86_64" ;;
    Darwin*) HOST_TAG="darwin-x86_64" ;;
  esac
  mkdir -p "$RUNTIME_LIBS/x86_64" "$RUNTIME_LIBS/arm64-v8a"
  for pair in "x86_64:x86_64-linux-android" "arm64-v8a:aarch64-linux-android"; do
    abi="${pair%%:*}"
    triple="${pair#*:}"
    src="$CPP_NDK/toolchains/llvm/prebuilt/$HOST_TAG/sysroot/usr/lib/$triple/libc++_shared.so"
    if [ -f "$src" ]; then
      cp "$src" "$RUNTIME_LIBS/$abi/libc++_shared.so"
      strip_tool="$CPP_NDK/toolchains/llvm/prebuilt/$HOST_TAG/bin/llvm-strip"
      [ -x "$strip_tool.exe" ] && strip_tool="$strip_tool.exe"
      if [ -x "$strip_tool" ]; then
        "$strip_tool" --strip-unneeded "$RUNTIME_LIBS/$abi/libc++_shared.so"
      fi
    fi
  done
fi

# cargo-apk2 never signs a release build without a keystore. Use a local dev
# key on first build; dev-keys/ is gitignored. Override it for a real release.
KEYSTORE="${MANDALA_KEYSTORE:-dev-keys/mandala.p12}"
KEYSTORE_PASSWORD="${MANDALA_KEYSTORE_PASSWORD:-mandala-local-dev}"
if [ ! -f "$KEYSTORE" ]; then
  echo "==> creating local dev signing key at $KEYSTORE"
  mkdir -p "$(dirname "$KEYSTORE")"
  keytool -genkeypair -noprompt \
    -keystore "$KEYSTORE" -storetype PKCS12 -alias mandala \
    -keyalg RSA -keysize 2048 -validity 10000 \
    -storepass "$KEYSTORE_PASSWORD" -keypass "$KEYSTORE_PASSWORD" \
    -dname "CN=Mandala Development, O=Mandala, C=US" >/dev/null
fi
export CARGO_APK_RELEASE_KEYSTORE="$PWD/$KEYSTORE"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="$KEYSTORE_PASSWORD"

cargo apk2 build --release --features android --target "$TARGET" --lib

echo
echo "APK: target/release/apk/mandala.apk"
