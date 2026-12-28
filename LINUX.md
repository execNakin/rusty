# Rusty for Linux

## Building from source

You need Rust (edition 2021), `pkg-config`, and the development packages:

```sh
sudo apt install build-essential pkg-config libasound2-dev libssl-dev \
  libxkbcommon-dev libwayland-dev libx11-dev libvulkan-dev libzstd-dev zlib1g-dev
cargo build --locked --release --workspace
./target/release/Rusty
```

To build local packages, run `bash scripts/package-linux.sh` on Linux.
For a local Flatpak, see [the Flatpak guide](packaging/flatpak/README.md).

## Runtime dependencies (Ubuntu/Debian)

```sh
sudo apt install libasound2t64 libssl3t64 libxkbcommon0 libwayland-client0 \
  libx11-6 libvulkan1 libzstd1 zlib1g zenity xdg-utils
```

## Data

Settings, session, and cache: `~/.local/share/rusty` (`$XDG_DATA_HOME/rusty`).
Login uses the in-app OAuth device flow; the Windows Spotify session and
`dbrts` are not used on Linux.

## What works

- catalog, search, library, playlists, likes, queue, autoplay, and lyrics;
- Spotify Connect (beta): control playback and switch devices from the player bar;
- Ogg/FLAC/local file playback through PipeWire or PulseAudio, and straight through ALSA (`cpal`) where neither runs.
  Mixers and visualizers find the stream by `application.name` and `node.name` (`Rusty`) and `media.role` (`music`);
  `media.name` is the song;
- Basic/Pro equalizer and effects Underwater, Underwater Wave, Lo-Fi, Telephone, Echo, Chorus, Reverb;
- glass UI (Vulkan via wgpu, Wayland/X11 via winit);
- media keys and headphone controls via MPRIS2 (`org.mpris.MediaPlayer2.rusty`):
  Play/Pause/Next/Previous/Stop/Seek and track metadata for desktop widgets and panels;
- shortcuts in other windows, off until you turn them on in **Settings → Keyboard**. On X11 Rusty holds the keys
  itself. On Wayland the desktop does, through the GlobalShortcuts portal (KDE Plasma, GNOME 48 and later, Hyprland):
  it asks once, and a press on a line in the settings opens its own window for the keys where it has one;
- closing to the tray, on any bar with a StatusNotifier tray. Without one, closing quits. Starting Rusty again
  brings a hidden window back. A few seconds after closing, everything that only a window needs leaves the memory.
  The app id and X11 class for window rules are `io.github.execnakin.Rusty`;
- opening links via `xdg-open` and folder picking via `zenity`/`kdialog`;
- Discord Rich Presence via Unix sockets (`$XDG_RUNTIME_DIR`/`$TMPDIR`/`/tmp`).

## If the sound crackles

PipeWire needs realtime priority to deliver sound on time. Without it, any load on the CPU tears holes into the
sound of every app, not only of Rusty. Check with `journalctl --user -b -u pipewire | grep mod.rt`: if it says
`Realtime scheduling disabled`, install `rtkit` and log in again.

## Limitations

- Canvas video (MP4) is not decoded yet (stub instead of Windows Media Foundation);
- Widevine / MP4 video tracks are not supported;
- CI packages are built on Ubuntu 24.04 (glibc ≥ 2.39); local builds require the glibc of the build distribution.
