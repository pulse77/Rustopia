# Rustopia

Rustopia is an open-source rewrite of the Growtopia Windows client, built with **Rust** and **Bevy**. It reads the original game assets directly and runs without `Growtopia.exe`. This branch also has an experimental iPhone version.

![Rustopia title screen with the Play Online, Options, About and Quit buttons](docs/images/title.png)

> **Work in progress.** Rustopia targets Growtopia 5.62. Live server support is experimental. The project uses older Windows and Android builds to study client behavior and checks those findings against 5.62.

## Screenshots

| World selection | Inventory at spawn |
| --- | --- |
| ![Selecting TEST in the world browser](docs/images/world-selection.png) | ![Open inventory showing the fist and wrench at the world entrance](docs/images/inventory.png) |
| **Gameplay** | **Growing a tree** |
| ![Player on grass with the quickbar visible](docs/images/gameplay.png) | ![Lava Tree harvest countdown above the player and seed counts in the quickbar](docs/images/harvesting.png) |

The top row shows the private 2.994 server’s TEST world. The bottom row shows scenes from the client’s rendering tests. The title screen uses optional Rustopia artwork.

### iPhone

![Rustopia on an iPhone in a busy world, with the original touch buttons](docs/images/iphone.png)

## Features

### Signing in

- Sign in with a GrowID, or with Google through Growtopia's official login page. Apple sign-in is included but untested.
- On Windows, the last GrowID login can be remembered in Windows Credential Manager.

### Gameplay

- Select a world and chat with other players.
- Walk, jump, swim and interact with blocks, doors and portals.
- Collect items, manage inventory and equip clothing.
- Plant seeds and track how long trees have left to grow.
- Trade with other players.
- See vending machine stock and prices.
- Avoid spikes, lava and other hazards.
- See animated weather, from sunsets and snow to city rain.
- Scroll back through chat and inventory with draggable scrollbars.

### iPhone (experimental)

- Sign in with Google and play using the original on-screen buttons.
- Pinch to zoom.
- Import your own Growtopia files through the Files app.
- Sound is not available on iPhone yet.

## Getting started

On Windows, install the [Rust toolchain](https://rustup.rs/) and locate your Growtopia assets. Use the folder containing `interface`, `game` and `audio`. Game files are supplied separately.

From the repository root, run this in PowerShell with your asset path.

```powershell
cargo run --release --locked --manifest-path .\client\Cargo.toml -- --assets "C:\Path\To\Growtopia"
```

This opens the title screen. See the [client guide](client/README.md) for connection options, the [5.63 C++ private server guide](server/README.md) for local multiplayer and persistent worlds, or the [older TEST fixture guide](docs/private-server.md).

### iPhone

GitHub Actions builds an unsigned app from this branch. From Windows, one script downloads it, signs it with your Apple ID and installs it over USB. See the [iPhone install guide](tools/ios/README.md), then the [iPhone notes](client/README.md#iphone-playability-branch) for importing your game files.

## Project structure

```text
client/    Rust and Bevy client
server/    Windows C++17 private server, ENet, data and older fixture patches
tools/     Launcher and development tools
scripts/   Build and validation scripts
docs/      Guides and research notes
```

[Roadmap](docs/research/next-client-milestones.md) · [Item coverage](docs/research/item-coverage.md) · [Reverse engineering](docs/research/reverse-engineering-workflow.md)

## License

The client source is [MIT licensed](client/LICENSE). See [dependency licenses](client/DEPENDENCIES.md) for third-party code.

Rustopia is an unofficial project independent of Ubisoft. Growtopia and its original assets belong to their respective owners.
