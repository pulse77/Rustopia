# Patched copy of cpal 0.15.3

Unchanged upstream source (<https://github.com/rustaudio/cpal>, Apache-2.0, see `LICENSE`) except:

- `src/host/alsa/mod.rs`: a reported frame count above the device's buffer size resets the stream.
  Upstream sized a buffer from it, which could abort the whole game on Linux.
- Examples and CI files are removed, with their entries and dependencies in `Cargo.toml`.

Bevy 0.18.1 needs this version through rodio 0.20.1. Delete this folder and the `[patch.crates-io]`
entry in `client/Cargo.toml` once Bevy uses a cpal release that checks the count itself.
