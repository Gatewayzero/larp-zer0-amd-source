# larp-Zer0-AMD — source

Source code of the `larp-Zer0-AMD` package: the **larp** translation layer that runs an
Xbox Series title natively on Windows, AMD branch (FSR + XeSS), built in Rust on
Direct3D 12.

This repository is the tree that `bin\larp.exe` of the package releases is built from.
`ZER0-CHANGES.md` lists every change this package makes to it, the exact build command,
and the credits.

```powershell
$env:LARP_RELEASE_VERSION = "1.1.0-rc2"   # the version the layer reports
$env:VODKA_BUILD_ID      = "1.1.0-rc2"
cargo build --release -p larp              # -> target\release\larp.exe
```

`LARP_RELEASE_VERSION` is required: without it the build stops at
`error: environment variable LARP_VERSION not defined at compile time`.

Requirements: Windows 10/11 x64, Rust stable (`rust-toolchain.toml` pins 1.98.1),
Visual Studio 2022 C++ build tools, Windows 10/11 SDK (`dxc.exe` compiles the replacement
shaders under `shaders/replace/`).

## What is here

| Path | Contents |
|---|---|
| `apps/larp` | the layer's entry point (CLI: `run`, `config`, `zip-logs`, …) and the native mod loader |
| `crates/larp-gpu` | D3D12 on the host: device, heaps, descriptors, frame pacing, frame generation, overlay |
| `crates/larp-shader` | shader translation and the DXIL lowering |
| `crates/larp-hle` | the Xbox side of the API surface: input, audio, storage, settings |
| `crates/larp-game` | the title's settings and its prompts |
| `shaders/replace` | the replacement HLSL sources (compiled at build time) |
| `docs` | environment variables, controls, setup, troubleshooting |
| `locales` | the layer's UI languages |
| `patches`, `third-party`, `tools` | vendored dependencies and helper scripts |

## What this package changed

Only four files and one asset; the full list with reasons is in `ZER0-CHANGES.md`:

- the corner performance panel's violet design, its `LARP-ZER0` banner, its scale and its
  drop below the corner (`crates/larp-gpu/src/overlay.rs`, `overlay/panels.rs`)
- the thin font cell set it uses (`crates/larp-gpu/src/overlay/font.rs`)
- the TikTok tile out of the phone's home screen (`crates/larp-hle/src/phone/hooks.rs`)
- this package's phone tile picture (`crates/larp-hle/src/phone/sas-icon.rgba`)

Everything else is upstream code as published.

## Credits

The layer is built on **larp** (*gamingwithhomie* and contributors) which itself builds on
**VIctory** by *Marvisak*, with **Darner**'s controller and HDR work, two shadow shader
fixes and the XeSS frame-generation swap-chain path from **SousaTrashBin**'s larp, the
shadow shader fixes from **VODKA** (*skuza-oss*), and the 4.7.3 line from **SAS CNF LARP
LAUNCHER** (*SASKOMANDO*). Licensed `GPL-3.0-or-later` — see `LICENSE`.

No game files, no game code and no game assets are part of this repository. It is not
affiliated with, endorsed or supported by the game's manufacturer or publisher. Use
requires your own legitimate copy of the game.
