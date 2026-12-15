# larp-Zer0-AMD — source of the 1.1.0 release candidates

This tree is the **complete source of `bin\larp.exe`** in the `larp-Zer0-AMD` package
releases `1.1.0-rc1`/`1.1.0-rc2`. It is `SASKOMANDO`'s **SAS CNF LARP launcher** source
(branch `sas`, on larp-amd 4.7.3, built 15.12.2026 — see that project's `BUILD.txt`),
taken as it was published and changed in exactly the places listed below. Everything
else is upstream code.

## Build

Requirements: Windows 10/11 x64, Rust stable (`rust-toolchain.toml` pins 1.98.1),
Visual Studio 2022 C++ build tools, Windows 10/11 SDK (`dxc.exe`).

```powershell
$env:LARP_RELEASE_VERSION = "1.1.0-rc2"   # the version the layer reports
$env:VODKA_BUILD_ID      = "1.1.0-rc2"
cargo build --release -p larp              # -> target\release\larp.exe
```

`LARP_RELEASE_VERSION` is not optional: without it `apps/larp/build.rs` finds neither a
git tag nor the variable and the build stops at
`error: environment variable LARP_VERSION not defined at compile time`
(`apps/larp/src/run.rs:262`).

The build also compiles the replacement shaders from `shaders/replace/` into
`target/shader-replace/` (156 shaders), which the package ships as `bin\shader-replace\`.
Binary and shader set belong together.

## What was changed for this package

1. `crates/larp-gpu/src/overlay.rs`
   - the corner (performance) panel's **violet design** replaced the flat blue one:
     `Palette` with `MENU_PALETTE`/`PERF_PALETTE`, `palette()`, `tone(tone, palette)`,
     `bar_colour()`, `banner_gap()`, `glyph_height()`, separators, banner spacing
   - `with_banner()` and its application to `Place::Corner` — the `LARP-ZER0` banner with
     the F9 key at its right, which the upstream tree does not have
   - `corner_scale()`: `AT_96_DPI` 0.75 → 1.25 (the panel's size with the thin font)
   - SAS' own features stay untouched: `Panel::fit`, `Content`/`show_painted`, `panels`,
     `show_notice`, `Picture.rgba`
2. `crates/larp-gpu/src/overlay/font.rs` — the thin cell set (`thin()`, `HEIGHT = 9`),
   used by the corner look; the smoothed set is unchanged.
3. `crates/larp-gpu/src/overlay/panels.rs` — `place_corner()` moves the corner panel a
   quarter of the output's height below its corner (`COME_DOWN = 0.25`, 540 px at 2160
   lines) so the title's health bar stays visible.
4. `crates/larp-hle/src/phone/hooks.rs` — the **TikTok tile** is out of the phone's home
   screen list (`TILES` 4 → 3): YouTube, DuckDuckGo and this package's own tile remain.
5. `crates/larp-hle/src/phone/sas-icon.rgba` — this package's phone tile picture
   (256×256 RGBA8, LightCraft "GateZer0").

Nothing else was touched. The performance paths of the 4.7.3 line (deferred command lists,
join wake, residency priorities, asynchronous residency, fed-heap upload by the CPU,
narrowed heap search, 16 MB texture blocks, the RDNA 2 heap forms) are upstream code as
published, not added here.

## Package-side switches (not in this tree)

`config\options.ini` of the package drives three environment variables through its
`start.ps1`:

| key | values | effect |
|---|---|---|
| `frame_rate` | 30, 40, 60, 120, 240 | `LARP_FRAME_RATE`; 240 = as fast as the card draws |
| `hdr` | off, on | `LARP_HDR=1`; needs Windows in HDR mode for the display (`crates/larp-gpu/src/hdr.rs` reads the environment only — there is no settings.ini key and no F10 row) |
| `controls` | sas, mnk, off | `sas` = SAS' own input; `mnk` = `SAS_KBM=0` + `LARP_CONTROLS=mnk` (the layer's own mouse and keyboard, the F10 "controls" row); `off` = `SAS_KBM=0` + `LARP_CONTROLS=pad`. Without `SAS_KBM=0` the layer's implementation stays off (`mouse::mnk_enabled()` returns false while SAS' is on), which is why that F10 row switches back to off on its own. |

`config\user.env` additionally sets `LARP_DEFER_LISTS=1` and `LARP_JOIN_WAKE=1`.

## Credits

The layer is the work of **larp** (*gamingwithhomie* and contributors) on **VIctory** by
*Marvisak*, with **Darner**'s controller and HDR work, two shadow shader fixes and the
XeSS frame-generation swap-chain path from **SousaTrashBin**'s larp, the shadow shader
fixes from **VODKA** (*skuza-oss*), and this tree from **SAS CNF LARP LAUNCHER**
(*SASKOMANDO*). Licensed `GPL-3.0-or-later` (`LICENSE`).

This tree contains no game files, no game code and no game assets, and is in no way
affiliated with the game's manufacturer or publisher. Use requires your own copy of the
game.
