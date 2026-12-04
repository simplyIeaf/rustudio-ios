# rustudio on iOS

Rustudio for iOS is the mobile build of the same editor used on desktop. Most of the editor, Roblox engine, Luau runtime, and rendering code lives in the shared workspace. The iOS build targets 64-bit ARM devices and packages the `rustudio` executable inside an iOS application bundle.

The iOS port is still in development. This document covers the build that is currently configured in the repository. It avoids assuming that Android-specific services or behavior work the same way on iOS.

## Building

An iOS build must be compiled on macOS. Rust can produce an iOS target from other operating systems in some situations, but this project has native build dependencies that use Apple's toolchain. In particular, `cc-rs` calls `xcrun` to locate the iOS SDK. A Windows runner does not include Xcode, `xcrun`, or the iOS SDK, so it cannot complete this build.

### Requirements

- macOS
- Xcode with its command-line tools installed
- Rust stable
- The `aarch64-apple-ios` Rust target
- The repository's normal build dependencies

Check that Apple's command-line tools are available:

```sh
xcode-select --install
xcrun --version
```

If Xcode is installed in a non-default location, select it with:

```sh
sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
```

Install the Rust target:

```sh
rustup target add aarch64-apple-ios
```

### Build the executable

From the repository root, run:

```sh
export IPHONEOS_DEPLOYMENT_TARGET=15.0

cargo build -p rustudio --bin rustudio \
  --release \
  --target aarch64-apple-ios
```

The resulting executable is:

```text
target/aarch64-apple-ios/release/rustudio
```

This command builds the Rust executable. It does not, by itself, create a signed app or an installable IPA.

### Build errors

If a build stops with an error similar to:

```text
error occurred in cc-rs: failed to find tool "xcrun": program not found
```

the Apple command-line tools are missing or Xcode is not selected. Install or select Xcode, then verify that `xcrun --version` works.

If Cargo reports that a Rust target is unavailable, install it with:

```sh
rustup target add aarch64-apple-ios
```

A successful `cargo check` is not a substitute for a full build. Native build scripts and linker requirements are only exercised during compilation and linking.

## Architecture

The iOS build uses the `aarch64-apple-ios` target. It is a device target, not an iOS Simulator target. Simulator builds use a different target triple and are not produced by the current workflow.

The main application code is shared with the other Rustudio builds. Platform-specific behavior should live behind the relevant platform modules and target-specific dependencies rather than being copied into the shared editor or engine.

Touch handling and game input are implemented in the shared engine/player crates where possible. That keeps gesture recognition and Roblox input behavior independent of Android or iOS APIs. The operating-system integration still needs to provide the appropriate native events and services.

## App bundle and resources

The IPA contains the app bundle under `Payload/rustudio.app`. The current packaging workflow copies these resources:

- `rustudio`, the compiled executable
- `api-dump.json`
- `plugins/`, if the repository contains that directory
- App icons generated from `assets/icons/rustudio-1024.png`
- `Info.plist`, generated from `tools/ios/Info.plist`

When changing the app's bundle metadata, deployment target, or icon setup, update the source files in `tools/ios/` and keep the packaging workflow in sync.

## Debugging

For build failures, start with the complete Cargo output and check that Xcode, `xcrun`, and the Rust target are available.
For runtime issues, include:

- The iOS version and device model
- Whether the IPA was built in debug or release mode
- The steps that reproduce the issue
- Relevant device logs and any Rustudio crash report available
- Whether the issue also occurs in the desktop build

A release build is the better measure of normal performance. Debug builds include extra checks and are not representative of release performance.

## Platform differences

Android-specific implementation details do not automatically apply to iOS. Android components such as `NativeActivity`, JNI, `adb`, `logcat`, the Android NDK, APK assets, Android storage permissions, Turnip/PanVK driver loading, and Android system-bar handling are not part of the iOS build.

Likewise, iOS behavior should only be documented once it is implemented and tested against the iOS application. In particular, file access, app lifecycle, keyboard handling, clipboard access, safe-area layout, haptics, backgrounding, and native GPU behavior depend on Apple's APIs and should not be inferred from the Android implementation.

Shared engine behavior can be documented in the relevant cross-platform documentation. Keep iOS-specific setup and verified behavior here.

## Related documentation

- [README](../README.md) - project overview and installation notes.
- [Contributing](../CONTRIBUTING.md) - contribution guidelines.
- [Developing](DEVELOPING.md) - workspace structure, commands, and tests.
- [Mechanics](MECHANICS.md) - tuning values and their sources.
- [Engine Gaps](ENGINE-GAPS.md) - missing and unsupported engine APIs.
- [Team Create](TEAMCREATE.md) - Team Create protocol and networking.
- [Authentication](AUTH.md) - Roblox account authentication.
