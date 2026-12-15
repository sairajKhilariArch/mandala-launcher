# Mandala Launcher

A small Android launcher written in Rust. The whole app is Rust: the Slint UI
draws the clock, search and app list, JNI reads the installed apps from
`PackageManager`, and the app opens another app when you tap its row. There is
no Kotlin, no Java and no Gradle.

## Features

- Clock and date, updated every second.
- Every launchable app on the phone, sorted by name, with a stable color per
  package.
- Search field that filters the list.
- Tap an app to open it. Refresh reads the list again.
- Declares the HOME category, so Mandala can be set as the home screen.

Mandala asks for `QUERY_ALL_PACKAGES` (needed to list apps), `READ_CONTACTS`
(optional, for contact search) and `INTERNET` (for the weather widget, which
uses Open-Meteo). Settings are stored only in the app's private files folder.

## Preview on a desktop

```bash
cargo run
```

The desktop build shows demo apps so the UI can be developed without a phone.

## Build an APK

Requirements: Rust stable, `cargo-apk2`, Android SDK with a platform and build
tools, Android NDK and a JDK. The script links with NDK 27 and copies the
newer `libc++_shared.so` from NDK 30, because Skia needs symbols that NDK 27's
C++ runtime does not have.

```bash
cargo install cargo-apk2
export ANDROID_HOME="$HOME/AppData/Local/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"

# Phone (arm64):
scripts/build-android.sh

# Emulator (x86_64):
TARGET=x86_64-linux-android scripts/build-android.sh
```

On the first build the script creates a local dev signing key in
`dev-keys/mandala.p12` (gitignored). Override it with `MANDALA_KEYSTORE` and
`MANDALA_KEYSTORE_PASSWORD` for a real release.

The APK is written to `target/release/apk/mandala.apk`. Install it with:

A GitHub Actions workflow (`.github/workflows/build.yml`) builds both arm64 and
x86_64 APKs on push, pull request and release, and uploads them as artifacts.
The version is set manually in `Cargo.toml`. To publish, push a tag that matches
it (for example `v5.0.17`). `.github/workflows/release.yml` then builds both
APKs and attaches them to that GitHub release.

```bash
adb install -r target/release/apk/mandala.apk
adb shell am start -n org.mandala.launcher/android.app.NativeActivity
```

Set it as the home screen in Settings > Apps > Default apps > Home app, or press
Home and pick Mandala.

### Windows note

This machine has two Rust installs. The one in `C:\Program Files\Rust stable
MSVC 1.100` comes first in `PATH`, but rustup installs Android targets into
`%USERPROFILE%\.rustup`. Run the build through `scripts/build-android.sh`: it
puts the rustup toolchain first. If you call Cargo yourself, do the same:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin:$HOME/.cargo/bin:$PATH"
```

`ANDROID_JAR` is set to `platforms/android-35/android.jar` by the script, because
Slint's Android build helper cannot read version folders such as `android-37.0`.

## Layout

```
android/res/        icon and Android resources
scripts/            APK build and icon generator
src/apps.rs         PackageManager listing and app launching (JNI)
src/lib.rs          window setup, filter, clock, Android entry point
src/main.rs         desktop entry point
ui/main.slint       the whole screen
```
