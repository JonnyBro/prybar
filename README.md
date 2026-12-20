# Prybar

[![CI](https://github.com/JonnyBro/prybar/actions/workflows/ci.yml/badge.svg)](https://github.com/JonnyBro/prybar/actions/workflows/ci.yml)
[![GitHub Release](https://img.shields.io/github/v/release/JonnyBro/prybar)](https://github.com/JonnyBro/prybar/releases/latest)

Linux tool for Source engine modding, inspired by
[Crowbar](https://github.com/ZeqMacaw/Crowbar). Works with native games and with
games under Proton. Available in English and Russian.

Written in Rust with [gpui](https://gpui.rs) and
[GPUI Kit](https://gpui-kit.com). The last C++/Qt version (crowbar-qt 1.2.1) is
on the `backup-qt` branch.

## Features

- Compile models with the game's studiomdl, and again when their files change.
- Decompile models into QC and SMD files, also from inside a VPK or GMA.
- Check a model for missing files, materials and textures.
- Open models in HLMV, start Hammer or the game itself.
- Browse and unpack VPK, GMA and old workshop `.bin` files.
- Pack VPK and GMA without the game's tools.
- Find every copy of a file the game has and see which one it loads.
- Download workshop items and collections.
- Publish Garry's Mod addons to the workshop.
- Work from the command line.

## Requirements

- Steam and a Source game
- The game's modding tools (`studiomdl`, `hlmv`, Hammer) to compile and view
  models. Windows tools run through Proton
- `steamcmd` for workshop items that have no direct link, if you aren't
  subscribed to them

## Installing

1. Download `prybar-vX.Y.Z-linux-x86_64.tar.gz` from the
   [latest release](https://github.com/JonnyBro/prybar/releases/latest). For ARM
   take `-linux-aarch64`.
1. Unpack it into a folder you own, for example `~/Apps/prybar`.
1. Start `prybar`.

If you use Nix, run it with `nix run github:JonnyBro/prybar`.

Notes:

- To open `.qc`, `.mdl`, `.vpk` and `.gma` files from the file manager, open
  **Settings**, **Application** and press **Add to Menu**.
- Prybar checks for updates when it starts, you can turn this off in the
  settings.
- Settings, logs and caches are in `~/.config/prybar`, `~/.local/share/prybar`
  and `~/.cache/prybar`. To keep them in one place, put an empty `portable.txt`
  next to the binary, and they'll go to `prybar-data` beside it.

## Compiling a model

1. Open **Games**, choose your game and press **Work With This Game**.
1. Open **Compile** and drop your `.qc` files there, or press **Add QC...**
1. Choose where to put the compiled files in **Output to**.
1. Press **Compile All**.
1. Double-click a file to open its model in HLMV.

Notes:

- The game has no tools? Press **Tools Folder** on the **Games** page and choose
  the `bin` folder of its Windows build or of another game.
- If Prybar doesn't see your mod, press **Add Game Folder...** on the same page
  and choose the folder with its `gameinfo.txt`.
- If the QC has no `$modelname`, the compiled files stay in the game's `models`
  folder.

## Command line

It uses the same games, tools and Proton as the window. `<app id>` and
`<game dir>` are in the output of `prybar games`.

- List the games - `prybar games`.
- Compile a model - `prybar compile <app id> <game dir> <qc> [output dir]`.
- Open HLMV - `prybar view <app id> <game dir> [mdl]`.
- Open Hammer - `prybar hammer <app id> <game dir>`.
- Start the game - `prybar run <app id> <game dir> [options]`.
- Check a model - `prybar inspect <app id> <game dir> <model>`.
- Decompile a model - `prybar decompile <model> <output dir>`.
- See what's in a package - `prybar package list <file>`.
- Unpack it - `prybar package unpack <file> <output dir>`.
- Pack a folder -
  `prybar package pack <app id> <vpk|gma> <folder> <output>`.
- See where the game looks for files -
  `prybar package mounts <app id> <game dir>`.
- Find every copy of a file -
  `prybar package which <app id> <game dir> <path>`.
- List your workshop items - `prybar workshop list <app id>`.
- Publish an addon -
  `prybar workshop publish <app id> --addon <gma> --icon <image>`.
- Download from the workshop -
  `prybar download -o <output dir> <links or IDs...>`.

Notes:

- Add `--help` to any command to see all its options.
- A model can be a file or a path in the game, like
  `models/props_c17/oildrum001.mdl`. To decompile by a game path, add
  `--appid` and `--game-dir`.
- `--multi` splits a VPK into parts, `-- -c <MB>` sets their size.
- `-- -warninvalid` skips files that aren't on `gmad`'s whitelist. Only for GMA.
- `--game-tool` packs with the game's own `vpk` or `gmad`.
- The native Garry's Mod has its own `gmad_linux` and `gmpublish_linux`, so you
  don't need the Windows tools to publish.
- `prybar download` takes items from Steam's cache or their direct link. Only the
  window uses `steamcmd`.
- Ctrl+C stops any tool.

## Compared with Crowbar

Prybar decompiles 8 models from Garry's Mod in 1.5 seconds, Crowbar 0.74 under
Wine in 5.4. That's without the time Crowbar spends reading the model.

Only Prybar can:

- Decompile straight from a VPK or GMA.
- Recompile when files change.
- Pack VPK and GMA without the game's tools.
- Check models, preview VTF and show every copy of a file.
- Find Proton for the game's tools.
- Work from the command line.

Only Crowbar can:

- Decompile GoldSrc models and Source models up to v53. Prybar reads v44 to v49.
- Decompile a whole folder at once.
- Decompile `$bonecontroller` and axisinterp bones.
- Publish to the workshop for games other than Garry's Mod.
- Unpack a few other package formats.

## Building

You'll need:

- [Git](https://git-scm.com)
- [Rust](https://rustup.rs) 1.95+
- `clang`, [mold](https://github.com/rui314/mold) and the dev packages for
  fontconfig, freetype, Wayland, xkbcommon, xcb and Vulkan

1. Clone the repository - `git clone https://github.com/JonnyBro/prybar.git`.
1. Open its folder - `cd prybar`.
1. Build it - `cargo build --release`.
1. Start it - `./target/release/prybar`.

Notes:

- With Nix, `nix develop` gives you everything from the list.
- `cargo run` starts a debug build. It's always portable and never changes the
  application menu.
- Run the tests with `cargo test`.
- `crates/core` does all the work, `crates/app` is the window and the command
  line.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). Prybar doesn't use Crowbar's code.
