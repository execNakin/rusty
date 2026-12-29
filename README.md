# Rusty

[Русский](README_RU.md)

Rusty is a native Spotify client based on [Rustify](https://github.com/Davidonchik/rustify) by Davidonchik and the Rustify contributors. The original copyright notice is preserved in the [MIT license](LICENSE).

## Run from source

```sh
git clone https://github.com/execNakin/rusty.git
cd rusty
cargo run --locked --release -p rusty
```

Play a track and expand the player from the playback bar to open Vinyl. You can switch between windowed and full-screen playback from the player menu. Rusty uses Liquid Glass for its interface. Rusty stores its own settings and sign-in data and skips Rustify’s automatic update check.

## Windows download

Open the latest successful **Test** run and download **Rusty-Windows-x86_64** under **Artifacts**. Extract the ZIP and run the portable executable or the executable ending in `-Setup.exe` to install it for your Windows account. [GitHub Actions](https://github.com/execNakin/rusty/actions/workflows/test.yml)

## Playback controls

- **Vinyl**. Expand the playback bar. In larger layouts, use the buttons next to the record to cycle through five finishes and seven visualization modes. Drag the tonearm left or right to seek. Save one timestamp per track with **Save**, click the timestamp to return, and use the unpin button to remove it.
- **Home**. The Now Playing card shows your current track and lets you resume playback or open Vinyl.
- **Mini Player**. Open the compact, always-on-top player from the playback menu. Local playback shows stereo levels when visualization is enabled.
- **Equalizer**. Edit one slot, switch between **A** and **B** to compare settings for the current output, and watch the left and right output levels during local playback. The comparison is available during the current app session.
- **Lyrics**. Click a timed word to seek to it. Lines without word timing seek to the beginning of the line.

## Features

- OAuth device-flow login;
- Home with filters, search, library, playlists, albums, artists, and podcasts;
- Podcasts at half to three times their speed, which go on where you stopped;
- queue, shuffle, Smart Shuffle with similar songs, repeat, autoplay, and smooth track transitions;
- Incremental playback of Ogg Vorbis, FLAC, and local files with a small audio buffer and a disk cache;
- all songs equally loud, like in Spotify, with the levels Loud, Normal and Quiet;
- Basic/Pro equalizer (6/12 bands), presets, auto preamp, limiter, spectrum, and effects: Underwater, Underwater Wave, Lo-Fi, Telephone, Echo, Chorus, Reverb, and Warmth;
- 39 languages, and the first start picks the one your system is in;
- Mix: songs of a playlist or an album blend into each other on the beat, with tempo, key and an editor for every transition;
- Songs in another key or at another tempo, each without changing the other: press the BPM or the key on the player;
- Lyrics from Spotify and LRCLIB, highlighted by word, by line, or as a fill;
- Furigana above kanji, and Japanese, Korean and Chinese lyrics in Latin letters, worked out offline;
- Canvas and Discord Rich Presence with a built-in application;
- system media keys and headphone controls: SMTC on Windows, MPRIS2 on Linux, Now Playing on macOS;
- shortcuts of your choice, in Rusty and in other windows: turn on **Settings → Keyboard → Shortcuts in other windows**;
- Spotify DJ for eligible Premium accounts: open DJ beside the volume slider, then type a request, pick a suggestion, or let DJ choose. The button that sends a request also stops it while DJ is still thinking. DJ's spoken introductions bypass the music equalizer. Use **Skip speech** to skip one introduction or **Auto-skip voice** to skip all of them;
- [Spotify Connect (beta)](#spotify-connect-beta) for two-way playback control and device switching;
- one running copy: launching Rusty again brings the open window forward, and reinstalling closes it automatically;
- Windows: per-user installer and portable `.exe`; Linux: `.deb`, `.rpm`, `.pkg.tar.zst`, AppImage, `.tar.gz`, Flatpak, Snap, AUR, and NixOS/Nix flake; macOS: universal `.dmg` and `.zip`.

## Appearance

Rusty uses Liquid Glass. Open **Themes** in the sidebar to adjust the glass, fonts, shapes, and colors. Appearance settings also include zoom and reduced motion.

## Discord Rich Presence

Open the Discord desktop app and enable **Settings → Discord Rich Presence → Share listening activity** in Rusty. Rusty uses its registered Discord application (`1583970475883626640`) through [Discord's desktop RPC](https://docs.discord.com/developers/discord-social-sdk/development-guides/setting-rich-presence#rich-presence-without-authentication). No bot token or separate launcher is needed.

The activity shows the title, artist, and playback progress. For public Spotify tracks and episodes, click the title or cover art to open Spotify. Pausing or stopping playback clears the activity. Resuming restores it at the current track position. Discord's Activity Privacy settings control who can see it.

**Show in Discord as** chooses whose activity Discord shows:

- **Rusty** (default): the activity described above. Spotify Connect uses a private session then, so Spotify's own card does not appear next to it.
- **Spotify**: the usual Spotify activity, which services like Lanyard read too. Rusty sends nothing to Discord itself. Link Spotify in Discord under **Connections**, turn on showing it as your status there, and keep Spotify Connect (beta) on in Rusty.

Completed plays can appear in Spotify listening history, Last.fm, and Wrapped with either choice.

## Spotify Connect (beta)

Sign in to the same Spotify account on both devices and enable **Settings → Playback → Spotify Connect (beta)** in Rusty.

- To control Rusty from your phone, select **Rusty** in Spotify’s device picker.
- To control another device from Rusty, start playback on that device and use Rusty’s player bar.
- To move playback, open **Devices** in the player bar and choose a device.
- To play something else in Rusty than in the Spotify app, turn off **Sync with Connect** at the bottom of the same panel. It is the same switch as in the settings.

Remote volume control depends on the device. If the slider is disabled, adjust the volume on the device playing the music.

## Proxy

Choose the proxy in **Settings → Proxy**, or with **Proxy settings** on the sign-in screen:

- **Auto** (default) uses the system proxy on Windows and macOS, and the `HTTPS_PROXY` and `ALL_PROXY` variables on every system. It does not read PAC scripts or a system proxy that is SOCKS only.
- **No proxy** always connects directly.
- **HTTP**, **SOCKS4**, and **SOCKS5** need a host and a port. HTTP and SOCKS5 also take a username and password. A SOCKS5 proxy looks up host names itself; with SOCKS4 your system does.

**Apply and reconnect** stops playback and running downloads, and connects to Spotify again. The choice covers everything Rusty loads, including Spotify Connect. The password is stored like your sign-in: encrypted on Windows and macOS, in a file only you can read on Linux.

## Platforms

| OS | Build / run |
| --- | --- |
| Windows | `cargo build --locked --release --workspace`, then run `target\release\Rusty.exe`. Run `.\scripts\package-windows.ps1` to create both downloads in `dist\windows`. |
| Linux | Build from source with `cargo build --release --workspace`; dependencies and run notes are in [LINUX.md](LINUX.md) |
| macOS | The GitHub Actions workflow `.github/workflows/release.yml` builds universal `.app`/`.dmg`/`.zip` bundles; see [MACOS.md](MACOS.md) |

## Building from source

You need Rust (edition 2021) and the system audio/graphics libraries:

- Linux: `libasound2-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libvulkan-dev`, `libssl-dev`, `build-essential`, `pkg-config`;
- macOS: Xcode Command Line Tools (CI uses `macos-15-intel`);
- Windows: MSVC toolchain and Windows SDK.

```sh
cargo build --locked --release --workspace
cargo test --locked --workspace
```

## Data and privacy

Spotify Connect is enabled by default. It registers this installation with Spotify and shares playback state, including the current Spotify track, position, volume, and upcoming tracks. Local files are excluded. You can turn it off in **Settings → Playback** or under the devices.

When Connect is enabled, Rusty also reports completed plays to Spotify (recently played / play history, stream summaries, and listening-activity presence) so Recents, Last.fm and stats match the official client. It sends two playback events plus resume-point and presence updates per play, not the full desktop telemetry stream.

Rusty keeps a local `connect.log` in its data directory for troubleshooting. It records timestamps, connection and playback events, status codes, and retry delays. It resets at 64 KiB and excludes tokens, device IDs, and track details.

Tokens and settings are stored locally:

- Windows: `%LOCALAPPDATA%\rusty`
- Linux: `~/.local/share/rusty` (`$XDG_DATA_HOME/rusty`)
- macOS: `~/Library/Application Support/Rusty`

Tokens, keys, and `session.json` are never committed to the repository.

## Limitations

- Widevine / MP4 video tracks (music videos, video podcasts) are not supported;
- audiobooks on a free account may require Premium (PlayPlay license 403);
- Connect is experimental. Remote queue reordering, local network pairing, and Jam are unavailable;
- Spotify DJ plays spoken introductions between tracks.

## License and third-party resources

The project code is licensed under [MIT](LICENSE). The binary embeds clean-room PlayPlay resources from [SpotiRip-Lossless](https://github.com/mcbabel/SpotiRip-Lossless), licensed under CC BY-NC-SA 4.0; see `crates/rusty-core/src/playplay/data/NOTICE.md` for details.

Readings of lyrics come from IPADIC (Nara Institute of Science and Technology) and the Unihan database (Unicode, Inc.); their terms are in `crates/rusty-core/src/readings/data/NOTICE.md`.
