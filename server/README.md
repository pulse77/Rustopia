# Windows private server

This standalone C++17 server runs the private 5.63 protocol over ENet with CRC32 and range coding. It accepts both standard ENet datagrams and the native client's six-byte prefixed datagrams. It runs entirely on loopback. You can build it without the old listener, server binaries or decompiler output.

## Start a game

From the repository root with MinGW-w64, CMake and Ninja on PATH, run

```powershell
cmake -S server -B server/build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build server/build
ctest --test-dir server/build --output-on-failure
.\server\build\growtopia-server.exe --check-items
.\server\build\growtopia-server.exe
```

Start your built client in a second terminal. The CLI spelling `5.62` selects the modern profile which emits version 5.63 and protocol 228.

```powershell
.\client\dist\growtopia-rs.exe --protocol 5.62 --server 127.0.0.1:17236 `
  --assets "$env:LOCALAPPDATA\Growtopia" --items "$env:LOCALAPPDATA\Growtopia\cache\items.dat"
```

Select **TEST** for the example map. The first visitor owns its lock. Type another alphanumeric name of 1 to 24 characters to create a persistent world. Custom worlds start unlocked. The server supports 128 world names and 64 connections.

Guests keep inventory and permissions only for their connection. For a stable identity add `--auth-mode account --auth-server http://127.0.0.1:17237/mock-auth` to the client command. Use the synthetic accounts documented in the [client guide](../client/README.md#growid-registration-and-login). Anyone on the machine can use them. Sign in before placing a persistent lock. A disconnected guest cannot recover ownership. The separate registration dialog creates process-local accounts in memory. **Never enter real credentials or expose these services through a proxy.**

Ctrl+C saves and stops. The default save directory is `%LOCALAPPDATA%\GrowtopiaRewrite\server`. Keep the entire directory together, including `next-id` which prevents guest ID reuse. The server takes an exclusive lock on the directory. TEST resets on restart. Changed custom worlds and connected mock accounts save every five seconds and on clean shutdown. Mock accounts also save on disconnect. Replacements are atomic per file. A crash can lose recent changes or split a trade across files.

| Option | Behavior |
| --- | --- |
| `--port N` | UDP 17236 by default |
| `--http-port N` | TCP 17237 for discovery, media and mock authentication. Zero disables HTTP. |
| `--items FILE` | Reads the installed v27 cache in place by default. Sends the same bytes on a cache miss. |
| `--assets DIR` | Serves local textures and audio under the installed Growtopia directory by default |
| `--data DIR` | Select a separate save directory |
| `--capture-dir DIR` | Optional private logs containing chat, paths, identifiers and packet data. Keep outside Git. |
| `--accept-proto N` | `proto=` value in the login acceptance settings, 228 by default |
| `--discovery-proto N` | `proto` field in the `server_data.php` reply, 0 by default |
| `--self-test` | Run offline tests with synthetic data |

### Play

* Try `/help`, `/inventory`, `/find dirt`, `/give 2 20`, `/drop 2 1` and `/trash 2 1`. All loopback players have sandbox commands.
* Use `/who`, `/msg NAME MESSAGE`, `/warp NAME`, `/respawn` and `/weather 3`. The client controls which weather IDs it can display.
* Wrench players for trade, messages, clothing, ignore and session friends. Both players must confirm the same offer. Travel cancels trades.
* Wrench signs, doors and world locks. Use a destination like `GARDEN:HOME` for a named door or `:HOME` within the same world.
* Plant and splice seeds, harvest trees, and collect drops. Damage, instant fertilizer, rewards and one-hit owner lock removal follow private gameplay rules. The local shop offers a Door and Sign pack.

## Verification

Use Python 3 and the Rust test executable compiled from this checkout. Cargo prints the executable path with the first command. Replace the example path with that output.

```powershell
cargo test --manifest-path client/Cargo.toml --bin growtopia-rs --no-run
python server/integration.py 'path\to\growtopia_rs-TESTHASH.exe'
```

The runner creates separate loopback listeners and temporary storage. Restart pairs share their temporary data. Rust tests explicitly complete the headless media step. They exercise the network session without testing GUI rendering or original asset availability. A C++ peer checks token-only login, inventory and weather across a restart.

The installed Windows 5.63 catalog used for validation was `%LOCALAPPDATA%\Growtopia\cache\items.dat`, v27, SHA-256 `19D38A61529FE774EBD31355EC2C7459E9B76F830DD9AA4F833C276503EA8625`. It contained 16,622 records and matched 748 community recipes. The private wire checksum was 320731004.

## Native-client compatibility

**The server was first built and tested against the Rust client, which is itself a reconstruction. No original 5.63 client has connected to it.** Passing integration tests show that the two reconstructions agree with each other. They do not show native parity. The authority order for future work is the 5.63 runtime dump and live captures, then the 5.43 PDB decompile for names and control flow, then the historical server export for server-side rules, with the Rust client as an interoperability target only.

A static pass against the 5.43 decompile, checked against the 5.63 dump audits, aligned these exchanges. Evidence and remaining assumptions are in [gameplay-evidence.md](gameplay-evidence.md), [state-evidence.md](state-evidence.md) and [rust-gameplay-evidence.md](rust-gameplay-evidence.md).

| Exchange | State |
| --- | --- |
| Client datagram prefix | Accepted and checksum-verified in `native_enet.hpp`. The Rust client sends it with `--native-enet`. |
| Map entry (update 4) | Version 28 layout, server clock in the X field, invite setting in the integer field |
| Character state (updates 20 and 45) | Sent after every appearance refresh, 45 always after 20. Neutral values only; no item grants abilities yet. |
| Doors (update 29) | Same-world doors and portals send one update 29 with the door or teleport sound selector |
| Inventory (update 13) | Actor-only deltas replace full snapshots after tile replacements |
| Water Bucket (item 822) | Accepted on occupied tiles; the toggle and bucket cost are private policy |
| Trade | `trade_lock`, `trade_check_price` and ordered partner rows on `trade_accept` |
| Application ping (updates 22 and 21) | Request every five seconds in a world, reply hash checked |

Still unverified or missing: a native client run against this server, production discovery and web login, `OnSendToServer` redirects and transfer login (this server is one process and never redirects), equipment-derived movement abilities, exact server response timing, and every server-side rule the client code cannot reveal, such as damage, drop rates and rewards.

## Architecture and limits

The supplied `references/server-binaries/ghidra_srv/out_server/functions.tsv` identifies these historical responsibilities. Addresses refer to the export only. The private source and revised client tests supply the wire behavior.

| Historical functions | Current implementation |
| --- | --- |
| GameServer UpdateUDPListener 004ebe70, UpdateWorlds 004f3500 and UpdateAutoSave 004f3eb0 | `main.cpp` runs the game loop and HTTP thread. `world_registry.hpp` selects each room before dispatch. |
| GameClient ProcessTankPacket 00513280 and SendAllItemsToClient 005161b0 | `session.hpp`, `protocol.hpp` and `items.hpp` handle phases, packets and the v27 catalog. |
| GameWorld SendFullMapState 00585f60, HandleTileChangeRequest 005afa70 and HandleObjectActivateRequest 0059a530 | `gameplay.hpp`, `modern_special.hpp` and `world_store.hpp` own layers, tile extras, locks, drops and snapshots. |
| PlayerItems AddItem 0079a0d0 and RemoveItem 0079a430 | Inventory in `gameplay.hpp` and mock account saves in `player_store.hpp` |
| TradeManager StartTradingWith 006007e0 and HandleTradeAccept 00605380 | `modern_trade.hpp` tracks offers, revisions and transfers. |
| GameServer SendPrivateMsg 004f63a0 and GameWorld SendBaseWeatherUpdate 005a4e00 | `commands.hpp` and `modern_social.hpp` implement local commands and interactions. |

Movement is client-reported. Ordinary edits and pickups lack general reach checks. Several containers support empty placement only. Categories, shop, social and event interfaces are partial. Production accounts, distributed routing, anti-cheat, moderation, a real economy, guilds, full progression, fishing, surgery, tournaments, pet battles, seasonal systems and complete item behavior remain outside this implementation.

The code adapts the supplied `GrowtopiaServer/server` source and the repository's fixture patches and support headers. No separate redistribution license was found for the private server source. Confirm rights before publishing derived files. New code follows the project MIT policy. ENet 1.3.13 includes [provenance](enet/PROVENANCE.md) and its [MIT license](enet/LICENSE). See the [recipe attribution](../docs/research/splicing-recipes/README.md). The historical pseudocode, configuration, binaries, assets and catalog are excluded.
