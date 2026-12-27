<div align="center">

<img src="src-tauri/icons/icon.png" alt="Pawsor icon" width="84">

# Pawsor

**English** | [Tiếng Việt](README.vi.md)

Animated cat cursor for Windows, compiled into a single ~6.6 MB Rust binary.

[![Release](https://img.shields.io/github/v/release/John1z212/Pawsor?label=Download&style=flat-square&color=0c0c0e)](https://github.com/John1z212/Pawsor/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0c0c0e?style=flat-square)](https://github.com/John1z212/Pawsor/releases/latest)
[![License](https://img.shields.io/github/license/John1z212/Pawsor?style=flat-square&color=4d585e)](LICENSE)

<br>

<img src="docs/assets/demo.gif" alt="Pawsor live demo: walking, clicking, sprinting, I-beam dodge, and Chinese Tom VFX" width="760">

</div>

Pawsor replaces the Windows mouse cursor with a real-time 3D cat rendered directly on the GPU (`Win32` + `OpenGL 3.3` + `egui`). No Electron, no WebView2, no installer, and no external DLLs.

## Built-in Models

<div align="center">
  <img src="docs/assets/models-showcase.png" alt="Built-in models: Gấu, Orange Cat, and Chinese Tom" width="840">
</div>

## Highlights

- **4 built-in GPU models:** Gấu, Orange Cat, Chinese Tom, and Draco Ferret (with its own 26 real-life ferret animations and spring-physics Slytherin scarf), rendered via GLSL SDF raymarching with continuous 360° turning and Quintic C2 pose blending. Syncs to your monitor refresh rate while moving and drops to 20-30 FPS when idle or asleep.
- **26 mouse and system reactions:** walks, sprints on fast swipes, skids on sudden stops, taps on left/right click, pounces on double click, rolls a yarn ball (or silk ball for Tom) while dragging, carries a document on file drag, curls up on scroll wheel, purrs, gets dizzy, bonks screen edges, sits, lies down, and sleeps.
- **6 aiming pointer styles:** Cat arrow, Sparkle, Pink paw, Crosshair, Ring pin, and Dot with a 50%-150% size slider. The pointer tip stays locked to the exact OS click pixel.
- **Desktop friendly:** dodges aside when hovering text inputs (`I-beam`) or resize handles, switches to a hardware `HCURSOR` over Start Menu / UAC / elevated Admin windows so the cursor never vanishes, and can auto-hide in fullscreen apps.
- **Tray-first and lightweight:** closing Settings exits the UI process completely (0 MB UI RAM). Windows startup (`--autostart`) launches directly into the system tray. Press `Ctrl + Alt + M` anywhere to toggle.
- **Offline and safe by default:** no network access, no telemetry, no admin privileges required, and a background watchdog restores the default Windows cursors if the process ever exits unexpectedly.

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
3. Choose a model, click **Use as cursor** (or press `Ctrl + Alt + M`), and close the Settings window when finished.

Settings and custom packs are saved in `%APPDATA%\vn.pawsor.app`. Right-click the tray icon anytime to reopen Settings or Quit.

<details>
<summary><strong>All 26 actions & triggers</strong></summary>

| Trigger | Reaction |
| :--- | :--- |
| Move slowly / swipe fast | Walk, sprint, and brake skid on sudden stop |
| Left / Right / Middle / Double click | Left tap, right tap, both-paw slam, pounce |
| Rapid spam clicks | Arch back and hiss (`CAO NI MA!` on Chinese Tom) |
| Hold / Drag / Drag file | Crouch and wiggle, roll yarn or silk ball, carry paper |
| Scroll wheel / Back-Forward | Curl and roll, side hop |
| Gentle wiggle / Hard shake / Circles | Purr, dizzy tumble, chase tail |
| Push screen edge / Change volume | Head bonk, meow (`CHING CHENG!` on Chinese Tom) |
| Hover link / Busy / Disabled | Point paw, wait (`☯` on Tom), shake head (`-999!` on Tom) |
| Idle 6s / 25s / longer | Sit, lie down, fall asleep, stretch on wake |

</details>

<details>
<summary><strong>Custom models (.png, .webp, .gif, .zip)</strong></summary>

Drop any transparent `.png`, `.webp`, or animated `.gif` directly onto the Settings window for a quick single-image model.

For a full multi-animation `.zip` pack, include `pack.json` with your sprite sheets and optional `.wav` sounds:

```json
{
  "format": 1,
  "id": "gray-cat",
  "name": "Gray Cat",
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
- Supported clip names: `idle walk run skid left right both double hold rage drag file roll hop purr dizzy chase bump hand no loading meow sit lie sleep wake`.

</details>

## Windows SmartScreen

Because `Pawsor.exe` is an unsigned indie binary, Windows Defender SmartScreen may show "Windows protected your PC" on first launch. Click **More info** and then **Run anyway** (or build directly from this repository using the steps below).

## Uninstall

1. Right-click the Pawsor icon in the system tray and choose **Quit** (or turn off **Start with Windows** in Settings first).
2. Delete `Pawsor.exe`.
3. Optionally remove saved settings and imported models at `%APPDATA%\vn.pawsor.app`, and verify `Pawsor` is removed from Task Manager -> Startup apps (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).

## Build from Source

Requires Rust (`x86_64-pc-windows-gnu` or `x86_64-pc-windows-msvc`) on Windows:

```powershell
cd src-tauri
cargo test
cargo build --release
```

The standalone executable is written to `src-tauri\target\release\pawsor.exe`.

## License

[MIT](LICENSE)
