# bae

[![Check](https://github.com/bae-fm/bae/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/bae-fm/bae/actions/workflows/check.yml?query=branch%3Amain)

bae is a music library and player for a household. It plays the music you
already have, as files on your own disks, and keeps one library on every
device in the household.

> [!WARNING]
> bae is pre-1.0 and under active development. Library and sync formats can
> change without migration.

## What it does

- **Imports folders of audio.** On a desktop, bae watches your music folders
  and looks each folder up on MusicBrainz and Discogs for its album, pressing,
  artists and cover.
- **Leaves your files where they are.** bae reads and plays them; it never
  copies, moves or rewrites them.
- **Plays a release as it was made.** Tracks play directly out of a disc image,
  using its CUE sheet. Tracks join without gaps, hidden pregaps play, and
  playback can pause between the sides of a record or the discs of a box set.
- **Shares the library.** Several people use one library, each with their own
  devices, ratings, listening history and playlists, kept private or shared.
- **Plays on other devices.** Phones browse, stream and pin releases for
  offline play; the apps play on AirPlay, Chromecast and UPnP receivers; a
  desktop can serve the library to Subsonic apps.

## Sync

bae syncs through [coven](https://github.com/bae-fm/coven), using storage you
already have: a Dropbox or OneDrive folder, iCloud on Apple devices, or an
S3-compatible bucket. No bae server has your library or syncs it. Everything is
encrypted on the device before it reaches storage and kept under random names,
so the provider sees no album, artist or file names.

## Platforms

- **macOS:** the desktop app.
- **Android:** the phone app.
- **iOS and Windows:** the apps start, but have no library screens.
- **Linux:** no release.

bae also comes as **baeium**, which syncs only through S3-compatible storage,
sends no telemetry and needs nothing proprietary to build or run.

## Architecture

![How bae is built: the apps, AI agents, Subsonic players and speakers call interfaces in Rust, which work over domains, shared crates, coven and cloud storage.](docs/architecture.svg)

- **Callers:** the apps call the Rust core inside their own process, while AI
  agents, Subsonic players, speakers and TVs connect over the network.
- **Apps' interface:** `bae-bridge` and the `bae-bridge-*` crates give the apps
  the core through generated Swift and Kotlin bindings.
- **Composition roots:** `bae-app-base` opens and closes a library in every
  app, and `bae-app-desktop` adds the MCP and Subsonic servers in the desktop
  apps.
- **Server interfaces:** `bae-cast` plays on speakers and TVs and serves them
  the audio, `bae-mcp` answers AI agents, and `bae-subsonic` answers Subsonic
  players.
- **Domains:** each domain is the only code that writes its part of the
  library's data.
- **Shared crates:** domains and interfaces use these for codecs, pictures,
  catalog clients and other work that writes no library data.
- **coven:** coven stores the library in SQLite and syncs it, encrypted,
  through your cloud storage.
- **Build tools:** these crates run only while bae builds.

## More

[spec/bae.md](spec/bae.md) describes what bae does in detail. Downloads are at
[bae.fm](https://bae.fm).

## License

Unlicensed: all rights reserved while licensing is decided. See
[LICENSE](LICENSE).
