<p align="center"><img src="icon/app-256.png" width="128" alt="AoC Mod Loader"></p>

# AoC Mod Loader

A mod launcher and loader for **Age of Calamity Recomp** (Recomp 0.5.13, game 1.3.0) on Windows.

- Mod library: add mods from ZIP files or folders, turn them on and off, and order them (the first mod wins).
- Profiles, conflict review before playing, and automatic save backups.
- In-game **F2** panel with the active mods in load order. **F1** still opens the game settings.
- Updates itself from the GitHub releases of this repository.

The game files are never modified. Mods are kept in `%APPDATA%\ACRModLauncher`.

## Install

1. Download `AoC-Mod-Loader.exe` from the [latest release](../../releases/latest).
2. Put it in your Age of Calamity Recomp folder, next to `AgeOfCalamityRecomp.exe`. If it is somewhere else, choose the game folder in **Settings**.
3. Start it, add your mods, then press **Play**.

The first **Play** builds `AgeOfCalamityRecomp-loader.exe` next to the game. This needs the same tools as building the Recomp itself: Python 3 and the MSYS2 UCRT64 Clang toolchain in `C:\msys64`. It also needs about 5 GB of free memory. Later starts reuse that build until something changes.

## Updates

At start, the launcher checks the latest release on GitHub. When a newer version exists, it offers **Update**, **Not now** or **Skip this version**. The download must match the SHA-256 digest published by GitHub, or nothing is changed. You can turn the check off in **Settings → Updates**.

## Build from source

```
cargo build --release
```

The exe is `target/release/AoC-Mod-Loader.exe`. The icon comes from `icon/source.png`: run `python icon/make_icon.py` to rebuild it. That needs Pillow and `llvm-rc` from MSYS2. Then copy the content of `icon/mask.b64` into `LOADER_ICON` in `patch/prepare.py`.

## Release

1. Raise `version` in `Cargo.toml` and add a `## vX.Y.Z` section to `CHANGELOG.md`.
2. Commit, then push a tag with the same version: `git tag vX.Y.Z` and `git push origin vX.Y.Z`.
3. The **Release** workflow tests, builds and publishes `AoC-Mod-Loader.exe` with these notes.

## Not included

This repository contains no game files, no recompiled game code and no saves. Mods that contain game data are distributed separately by their authors.

## License

GPL-3.0, see [LICENSE](LICENSE).
