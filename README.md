<p align="center">
  <img src="assets/icons/rustudio-256.png" width="128" alt="rustudio icon">
</p>

<h1 align="center">rustudio (iOS)</h1>

<p align="center">
  <a href="https://discord.gg/8EX6cpgsRx">
    <img src="https://img.shields.io/badge/Discord-join%20the%20server-5865F2?logo=discord&logoColor=white" alt="Join the rustudio Discord">
  </a>
</p>

> This is an iOS port of [rustudio](https://github.com/rustudio-org/rustudio), make sure to check out the original repository

**A native Roblox Studio, written in Rust.**

Open, edit, and save Roblox places directly on your iOS device. Test your creations with Luau, physics, characters, touch controls, and GUIs.

![Playing a test place in rustudio](docs/images/play.png)

> Contributions are welcome, please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a pull request. You can also join our [Discord server](https://discord.gg/8EX6cpgsRx) for help, discussions, and bug reports.

## Features

- **Mobile interface:** Native UI with touch-friendly, collapsible panels for Explorer, Properties, Output, and Toolbox.
- **Touch controls:** Virtual joystick, touch-based camera controls, and pinch-to-zoom gestures.
- **Graphics:** Native iOS graphics rendering, SSAO, shadows, graphics settings, and a performance overlay.
- **Editor:** Explorer, Properties, Output, script tabs, move/scale/rotate tools, selection rotation, drag duplication, terrain editing, and undo/redo.
- **File support:** Open and save `.rbxl`, `.rbxlx`, `.rbxm`, and `.rbxmx` files. Supports project folders with Rojo/Argon sync rules and `sourcemap.json`.
- **Roblox integration:** Save to Roblox As, Publish As, browse experiences, and access personal, shared, and group creations.
- **Toolbox and plugins:** Browse the Creator Store, Inventory, Recent, and Creations. Insert models, meshes, images, and audio, and run Roblox Studio plugins.
- **Play testing:** Run places with separate server and client environments, remotes, physics, R6/R15 characters, sounds, tweens, and 2D/3D GUIs.
- **Luau:** Real Luau virtual machine with extensive Roblox engine API support.
- **Cloud features:** Access cloud places, load assets and avatars, use DataStores, and join Team Create sessions.

For more information about iOS rendering and engine support, see [iOS Documentation](docs/IOS.md) and [Engine Gaps](docs/ENGINE-GAPS.md).

## Installation

Prebuilt IPA files, when available, are published on the GitHub [Releases](https://github.com/GoyDevv/Rustudio-Android/releases) page. The iOS build targets **64-bit ARM devices (`aarch64-apple-ios`)**.

## Building

### Requirements

- macOS
- Xcode and its command-line tools (including `xcrun`)
- Rust stable toolchain
- The `aarch64-apple-ios` Rust target

### Build the .IPA

Install the required Rust target:

```bash
rustup target add aarch64-apple-ios
```

Build the release binary:

```bash
IPHONEOS_DEPLOYMENT_TARGET=15.0 \
cargo build -p rustudio --bin rustudio --release --target aarch64-apple-ios
```

The compiled binary is generated at:

```text
target/aarch64-apple-ios/release/rustudio
```

## Signing In

You can use local editing and Play testing without signing in.
To access cloud places, private assets, and other account features, sign in with your Roblox account:

1. Tap the account button in the top-right corner.
2. Select **Sign in with your browser**.
3. Follow the instructions and confirm the displayed code on roblox.com.

Alternatively, you can provide your `.ROBLOSECURITY` cookie.
See [docs/AUTH.md](docs/AUTH.md) for more information.

## Credits & Acknowledgements

See [CREDITS.md](CREDITS.md) for asset attributions, licenses, and vendored crate references.

## Contributing

Contributions are welcome! Before submitting a pull request, please read [CONTRIBUTING.md](CONTRIBUTING.md).

It covers:

- iOS build setup.
- Mobile development guidelines.
- Graphics and rendering requirements.
- Testing requirements.
- Pull request guidelines.

## Documentation

| Document | Description |
|---|---|
| [Contributing](CONTRIBUTING.md) | Contribution guidelines and pull request checklist. |
| [iOS Documentation](docs/IOS.md) | iOS build setup, packaging, signing, and device installation. |
| [Developing](docs/DEVELOPING.md) | Workspace structure, command-line options, and tests. |
| [Mechanics](docs/MECHANICS.md) | Tuning values and their sources. |
| [Engine Gaps](docs/ENGINE-GAPS.md) | Missing and unsupported Luau engine APIs. |
| [Team Create](docs/TEAMCREATE.md) | Team Create protocol and networking. |

## Roblox Terms of Use & Compliance Policy

We strictly respect Roblox's Terms of Use and **do not tolerate** rule-breaking, unauthorized live-server Roblox clients, game ripping (`saveinstance`), or anti-cheat/DRM circumvention. This repository is strictly for legitimate local editing, local Play testing, and authorized Roblox Cloud / Team Create workflows. We do not support or associate with forks or contributors that violate Roblox's Terms of Use.

## Not affiliated with Roblox

rustudio is an independent project. It is not made, endorsed or supported by Roblox Corporation. "Roblox" and "Roblox Studio" are trademarks of Roblox Corporation. This repository doesn't redistribute Roblox Studio or its content. Studio's built-in content (fonts, textures, avatar parts, `ReflectionMetadata.xml`) is downloaded from Roblox's CDN on first launch and is never redistributed here.

## License

GNU General Public License v3.0 or later (`GPL-3.0-or-later`, see [LICENSE](LICENSE)), with a GPLv3 Section 7 linking exception for the optional Discord Social SDK. **Rustudio-Android is not dual-licensed under MIT**: all Rustudio-Android modifications, Android port code, and distributed builds are governed strictly by `GPL-3.0-or-later`. [LICENSE-MIT](LICENSE-MIT) is retained solely to satisfy the original upstream MIT copyright and permission notice requirement for the pre-fork baseline; vendored crates in `vendor/` keep their own licenses.
