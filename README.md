<p align="center"><img src="icon/app-256.png" width="128" alt="AoC Mod Loader"></p>

# AoC Mod Loader

Manage your mods for [Age of Calamity Recomp](https://github.com/eliasm4r/AgeOfCalamityRecomp) on Windows. The current version supports Recomp 0.6.0 and game version 1.3.0.

Import mods from ZIP files or folders, choose which ones to use, and set their priority. The launcher also supports profiles, checks for conflicts, and backs up saves. Press **F2** in game to see active mods. **F1** opens the game settings.

## Screenshots

The mod library lets you manage your mods before starting the game.

![Mod library](docs/screenshots/launcher.png)

The F2 panel shows active mods in priority order.

![In-game F2 panel](docs/screenshots/f2-panel.png)

## Installation

1. Download `AoC-Mod-Loader.exe` from the [latest release](../../releases/latest).
2. Put it next to `AgeOfCalamityRecomp.exe`, or select your game folder in **Settings**.
3. Open the launcher, add your mods, and press **Play**.

Mods are stored in `%APPDATA%\ACRModLauncher`. On the first launch, the loader builds a separate `AgeOfCalamityRecomp-loader.exe` next to the game. This requires a locally built Recomp installation with its build files, Python 3, the MSYS2 UCRT64 Clang toolchain in `C:\msys64`, and around 5 GB of free RAM. Later launches reuse the build until its inputs change.

## Updates

The launcher checks GitHub for new releases. You can update, postpone the update, skip a version, or turn off update checks in **Settings → Updates**. Downloads are checked against the SHA-256 digest published by GitHub.

## Build from source

```sh
cargo build --release
```

The executable is created at `target/release/AoC-Mod-Loader.exe`.

To rebuild the icon from `icon/source.png`, run `python icon/make_icon.py`. This requires Pillow and `llvm-rc` from MSYS2. Copy the contents of `icon/mask.b64` into `LOADER_ICON` in `patch/prepare.py` after changing the icon.

## Making a release

1. Update the version in `Cargo.toml`, `Cargo.lock` and the F2 panel in `patch/prepare.py` and add a `## vX.Y.Z` section to `CHANGELOG.md`.
2. Commit the changes and push a matching tag, such as `v1.0.2`.
3. The Release workflow runs the tests, builds the launcher, and publishes the executable with the changelog notes.

## Game files and mods

The repository does not include game files, recompiled game code, saves, or mod packages. Obtain the game and mods separately.

## License

[GPL-3.0](LICENSE)
