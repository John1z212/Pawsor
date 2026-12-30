<div align="center">

<img src="src-tauri/icons/icon.png" alt="Pawsor icon" width="84">

# Pawsor

Real-time 3D desktop pet cursor for Windows, compiled into a single portable Rust binary.

[![Release](https://img.shields.io/github/v/release/John1z212/Pawsor?label=Download&style=flat-square&color=0c0c0e)](https://github.com/John1z212/Pawsor/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0c0c0e?style=flat-square)](https://github.com/John1z212/Pawsor/releases/latest)
[![License](https://img.shields.io/github/license/John1z212/Pawsor?style=flat-square&color=4d585e)](LICENSE)

<br>

<img src="docs/assets/demo.gif" alt="Pawsor live demo: walking, clicking, sprinting, I-beam dodge, and pet VFX" width="760">

</div>

Pawsor replaces (or chases!) your Windows mouse cursor with a real-time 3D desktop pet rendered directly on the GPU (`Win32` + `OpenGL 3.3` + `egui`). No Electron, no WebView2, no installer, and no external DLLs.

## 11 Built-in 3D Pets

<div align="center">
  <img src="docs/assets/models-showcase.png" alt="11 built-in 3D pets: Gau, Orange Cat, Chinese Tom, Draco Ferret, Capybara, Corgi, Lop Bunny, Red Panda, Axolotl, Gojo Cat, and Cinnamoroll" width="760">
</div>

- **Gau** (Black Cat), **Orange Cat**, **Chinese Tom** (conical hat & silk-ball VFX)
- **Draco Ferret** (long ferret body, spring-physics scarf, Golden Snitch & clovers)
- **Capybara** (chill zen face, bouncing 3D tangerine on head, Onsen hot-spring vortex)
- **Corgi** (heart-shaped bread-loaf butt wiggle, red polka-dot bandana, sploot sleep, skateboard kick-spin)
- **Lop Bunny** (springy bunny hop gait, floppy Bezier ears with 4-spring physics, face wash, strawberries)
- **Red Panda** (fluffy 5-ringed tail, iconic upright two-paw threat stand `RAWR!`, autumn maple leaves)
- **Axolotl** (floating S-curve air swim, 6 feathery rippling gills, translucent sleeping bubble)
- **Gojo Cat** (round shades & glowing Six Eyes, 3D articulated kitchen knife combos, waist-split 360-degree counter-spin)
- **Cinnamoroll** (gravity-drooped floppy wing-ears, left/right ear-bonk clicks, 3D Baby Milk riding on head, sky barrel roll)

## Highlights

- **Real-time GPU 3D SDF & liquid physics:** rendered via preprocessor-specialized GLSL raymarching (`#if SKIN_ID`) with disk binary shader caching, 4-segment delayed spine turning, 6-joint length-preserving FK tail streamlining, Quintic C2 pose blending, and 2nd-order damped-spring secondary motion (ears, tails, scarf, tangerine, gills). Syncs to monitor refresh rate when moving and drops to 20-30 FPS when resting.
- **32 cause-and-effect mouse & system reactions:** walks/hops/swims, sprints, skids on sudden stops, taps on left/right/double-right clicks, pounces on double click or L+R chord, tugs custom toys on left-drag, braces against a taut tether on right-drag, carries documents on file drag, rolls 360 degrees on both vertical and horizontal scroll, nods `YES!` on vertical shake, peeks `?` from screen corners, plays autonomously when idle, purrs, gets dizzy, bonks screen edges, sits, lies down, and sleeps.
- **Free Chase Mode & Laser Dot:** let your pet roam independently and chase your cursor with a 0 ms native pointer — plus a glowing red laser dot with active head gaze tracking!
- **Personalization:** independent Left/Right eye colors (heterochromia), custom sticker outline colors, floating pet name tag, and **8 aiming pointer styles** (Cat arrow, Laser dot, Sparkle, Pink paw, Crosshair, Ring pin, Dot, or your own custom `.cur`/`.ani`/`.png`/`.webp`/`.gif` with interactive hotspot editor).
- **Desktop friendly & safe:** dodges aside over text inputs (`I-beam`) and resize handles, uses a hardware `HCURSOR` over Start Menu / UAC / Admin windows so the cursor never disappears, auto-hides in fullscreen apps, supports 1-click in-app updates from GitHub Releases, and includes a `--watchdog` process that restores the default Windows cursors on any unexpected exit.
- **Tray-first and lightweight:** closing Settings exits the UI process completely (0 MB UI RAM). Press `Ctrl + Alt + M` anywhere to toggle.

## Interface & Pointers

<div align="center">
  <img src="docs/assets/settings-ui.png" alt="Pawsor Settings window" width="840">
</div>

<br>

<div align="center">
  <img src="docs/assets/pointers.png" alt="Built-in pointer styles" width="840">
</div>

## Install

1. Download **`Pawsor.exe`** from the [latest release](https://github.com/John1z212/Pawsor/releases/latest).
2. Run `Pawsor.exe` directly.
3. Pick your favorite pet, click **Use as cursor** (or press `Ctrl + Alt + M`), and close Settings when finished.

Settings and custom packs are saved in `%APPDATA%\vn.pawsor.app`. Right-click the tray icon anytime to reopen Settings or Quit.

<details>
<summary><strong>All 32 actions & triggers</strong></summary>

| Trigger | Reaction |
| :--- | :--- |
| Move slowly / swipe fast | Walk/hop/swim, sprint with streamlined tail, and brake skid on sudden stop |
| Left / Right / Double-right click | Species-specific left tap, right tap, and 2-beat double-right interaction |
| Middle click / Left+Right chord / Double click | Two-paw slam, pounce, or signature combo |
| Rapid spam clicks | Unique angry / threat reaction (e.g., Red Panda upright `RAWR!`, Bunny `THUMP!`, Capybara `CHILL!`, Gojo `MURASAKI!`) |
| Hold / Left-drag / Right-drag / Drag file | Crouch & wiggle, tug pet toy, brace against right-drag tether, carry document |
| Vertical scroll / Horizontal scroll | Unique 360-degree vertical roll trick & orthogonal 360-degree sideways drift/spin |
| Back / Forward buttons | Happy hop / binky |
| Horizontal wiggle / Hard shake / Vertical shake / Circles | Happy purr hearts, dizzy tumble, enthusiastic `YES!` nod, spin chase |
| Push screen edge / Tuck into screen corner / Change volume | Head bonk, curious `?` corner peek, voice bubble |
| Hover link / Busy / Disabled | Point paw, waiting, shake head |
| Idle 6s / 13s / 25s / longer | Sit / chill, autonomous play with toy, lie down, fall asleep, stretch on wake |

</details>

<details>
<summary><strong>Custom models (.png, .webp, .gif, .zip)</strong></summary>

Drop any transparent `.png`, `.webp`, or animated `.gif` directly onto the Settings window for a quick single-image pet.

For a full multi-animation `.zip` pack, include `pack.json` with your sprite sheets and optional `.wav` sounds:

```json
{
  "format": 1,
  "id": "my-pet",
  "name": "My Pet",
  "author": "your-name",
  "frame": 320,
  "anchor": [160, 262],
  "reach": [90.8, 26.8],
  "directions": 8,
  "clips": {
    "idle": { "sheet": "idle.png", "frames": 24, "ms": 3200, "loop": true },
    "left": { "sheet": "left.png", "frames": 18, "ms": 340 }
  },
  "sounds": { "meow": "meow.wav", "purr": "purr.wav", "rage": "hiss.wav" }
}
```

- `frame`: square frame size in pixels. `anchor`: standing center. `reach` (optional, 8-direction packs): forward hotspot offset `[rx, ry]`.
- Sheet dimensions: width = `frame * frames`, height = `frame * directions` (order: S, SE, E, NE, N, NW, W, SW; or `"directions": 1`).
- Only `idle` is required; missing clips fall back to the nearest animation.
- Supported clip names: `idle walk run skid left right double_right both double hold rage drag right_drag file roll hroll hop purr nod dizzy chase bump hand no loading meow sit play lie sleep wake corner`.

</details>

## Windows SmartScreen

Because `Pawsor.exe` is an unsigned indie binary, Windows Defender SmartScreen may show "Windows protected your PC" on first launch. Click **More info** and then **Run anyway** (or build directly from this repository using the steps below).

## Uninstall

1. Right-click the Pawsor icon in the system tray and choose **Quit** (or turn off **Launch on Windows startup** in Settings first).
2. Delete `Pawsor.exe`.
3. Optionally remove saved settings and imported models at `%APPDATA%\vn.pawsor.app`, and verify the `Pawsor-<PC>-<User>` logon task is removed from **Task Scheduler** (or `Pawsor` from `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` if the registry fallback was used).

## Build from Source

Requires Rust (`x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu`) on Windows:

```powershell
cd src-tauri
cargo test -- --test-threads=1
cargo build --release
```

The standalone executable is written to `src-tauri\target\release\pawsor.exe`.

## License

[MIT](LICENSE)
