# Changelog

## v1.0.2

- Fixed a Modded Shop bug that could leave a purchase undelivered when Link's first weapon slot was empty.
- The shop now shows zero stock if Link's inventory hasn't loaded or a new weapon can't be numbered.
- If a purchase fails, look for `mod-shop` in `game.log` to see where it stopped.

## v1.0.1

- Updated the F2 panel and the local build for Recomp 0.6.0.

## v1.0.0

- First public release.
- One file: put `AoC-Mod-Loader.exe` in the Age of Calamity Recomp folder (next to `AgeOfCalamityRecomp.exe`) and start it.
- Mod library with profiles, load order, conflict review and save backups.
- In-game **F2** panel showing the active mods in load order.
- Automatic update check at start, with Update / Not now / Skip this version. Downloads are checked with SHA-256 before the launcher replaces itself.
