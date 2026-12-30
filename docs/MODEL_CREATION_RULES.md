# Mandatory Model Creation & Animation Guidelines for Pawsor

This document captures the engineering, physics, visual, and QA rules established while building Pawsor. **Every new built-in model, animation/physics upgrade, or custom pack refactor MUST pass all 7 sections below before completion or release.**

---

## 1. Zero Reskin Rule (True Per-Species Identity)

- **Distinct 3D SDF silhouette per species**:
  - Design head, snout, cheeks, ears, neck, torso, limbs, and tail proportions true to the species' silhouette and chibi appeal.
  - Avoid overly pointy rat-like snouts; every transition between head, torso, limbs, and tail must read cleanly and organically.
- **Dedicated animation evaluator (`eval_<species>_clip` in `src-tauri/src/rig.rs`)**:
  - Never copy cat animations wholesale onto a different species.
  - Express species-specific behaviors across all clips (e.g., ferret *Weasel War Dance* & *periscope* sit; capybara zen tangerine balance & Onsen whirlpool; corgi loaf-butt wiggle & skateboard kick-spin; lop bunny springy hops, ear helicopter & hind-foot *thump*; red panda upright T-pose threat `RAWR!` & tucked ringed-tail ball roll; axolotl S-curve air swim & bubble sleep; Gojo Cat articulated knife combos & Go/Jo waist-split; Cinnamoroll gravity-drooped wing-ears, ear-bonk slaps & Baby Milk head ride).
- **Preserve signature features when refactoring external packs**:
  - Inspect all original assets before refactoring.
  - Never remove signature features; enhance smoothness, readability, and proportions instead.
  - Never include private/unapproved external packs in `BUILTINS`, git commits, or GitHub Releases.

---

## 2. Per-Species Soft-Body & Multi-Link Physics (`rig_gl.rs`)

- **Dedicated spring profiles per species**:
  - Give each species its own spine curvature (`max_pelv`), soft-body jiggle (`jiggle_pos[3]`, `uKOff[9]`), head follow-through (`head_bob_pos[2]`), and multi-link tail chain (`tail_chain_pos[6]`).
- **Natural spine flex on sharp turns**:
  - Long-bodied pets (ferret, axolotl, red panda, etc.) must bend smoothly into turns rather than staying rigid.
- **Length-preserving fluid tail chains**:
  - Long tails must preserve exact bone segment lengths under motion so they never stretch unnaturally or kink on rapid flicks, while streamlining smoothly behind the body (`-Z`) at high running speeds and whipping in a smooth C/S-curve on 180-degree turns.
  - Multi-tail or multi-frill assemblies (e.g., axolotl gills, lop ears, wing-ears) must ripple with staggered phase delay.
- **Clean spring resets**:
  - Always reset all springs cleanly in `reset_springs()` on model switch or `snap_yaw()`.

---

## 3. Continuous Scroll-Wheel Roll Rules (`roll` & `hroll`)

- **Clear, unmistakable continuous 360-degree motion**:
  - Every model's vertical scroll (`roll`) and horizontal scroll (`hroll`) must reflect the real scroll direction continuously without stalling or wobbling in place.
- **Never put wind-up jump or landing phases inside a `looped: true` clip**:
  - Placing jump-in/land-out phases inside a loop causes repetitive vertical hopping during continuous scrolling; let `PoseBlender` handle entry/exit transitions smoothly.
- **Zero seam jumps or 350-degree reversals**:
  - In `cat.rs`, integrate scroll phase continuously (`phase_ms = (phase_ms + dir * dt * 1000.0).rem_euclid(ms)`) instead of flipping `1.0 - t`.
  - In `rig.rs`, always interpolate `rx`, `ry`, `rz` along the shortest angular arc (`lerp_ang` / `wrap_ang`).
- **Mandatory automated regression checks**:
  - `t = 0` and `t = 1` seam delta `< 0.02`.
  - Vertical bob range `max(lift) - min(lift) < 0.18`.
  - Every 360-degree spin advances at least `0.40 rad` per 10% step with no mid-loop stall.
  - Entering reverse scroll (`t = 0.97`) and exiting from `270 deg -> 0 deg` always take the shortest arc.

---

## 4. High-DPI Anti-Aliasing & `+-90 deg` Viewport Bounds

- **Smooth outlines on 150%-200%+ DPI screens**:
  - Keep analytic SDF anti-aliasing smooth across all built-in models and custom packs with zero jagged dark fringes.
- **Zero border clipping at `yaw = +-90 deg`**:
  - All geometry (tails, ears, snouts, props) must stay inside `HALF` and the shader bounding sphere at every angle, verified automatically by `gpu_shaders_compile_and_render_all_11_skins`.

---

## 5. Layered 2D Comic FX & Props (`Painter` in `rig_gl.rs`)

- **Always use `p.draw_behind(|u| ...)` for multi-layer background props**:
  - Never set `p.behind = true` directly across stacked drawing calls (the first outline layer fills alpha=255 and blocks subsequent inner color layers).
- **Clear visibility across all models**:
  - Keep `"file"`, `"drag"`, `"right_drag"`, `"dizzy"`, `"rage"`, `"loading"`, `"hand"`, `"hold"`, `"nod"`, `"r2"`, `"hroll"`, and `"corner"` clearly visible without getting buried behind the head or torso.
  - Keep `"play"` completely distinct from `"drag"` / `"file"`.
  - Pass the full FX visibility matrix test (`diff >= 20 px` across all built-in models x all FX).

---

## 6. Custom Pack Parity & UI Consistency

- Imported custom packs (`.zip`, `.png`, `.gif`, `.webp`, or `gpu_skin`) must work cleanly across live preview, pointer aiming, fallback animations, and interactions.
- Long model names must truncate cleanly (`fit_text` + ellipsis) with full-name hover tooltips so cards never overflow.
- Keep user-facing terminology consistent (`pet` rather than hardcoding `cat`).

---

## 7. Mandatory Pre-Completion Live QA Gate (Zero-Shortcut Verification)

Never rely exclusively on static `snap_yaw` renders before reporting completion:

1. **Full automated tests & live-motion simulation**:
   - Pass `cargo test -- --test-threads=1` 100% (including per-species soft-body physics, continuous `roll`/`hroll`, `+-90 deg` bounds, FX matrix, updater, and connected-component checks `components == 1` under aggressive simulated motion).
2. **Zero Clippy warnings**:
   - Pass `cargo clippy --all-targets -- -D warnings`.
3. **High-resolution audit sheet inspection**:
   - Inspect rendered multi-angle, 32-clip, `roll`, and `"file"` sheets visually for outline smoothness, tail/limb connectivity, and prop layering.
4. **Mandatory live desktop mouse testing on the built `Pawsor.exe`**:
   - Build `cargo build --release`, stop the previous `Pawsor.exe`, restore Windows cursors (`SPI_SETCURSORS`), update `Pawsor.exe`, launch it detached via `explorer.exe`, exercise real desktop cursor movements/flicks/U-turns/scrolls/clicks/triggers, capture physical-DPI `CAPTUREBLT` screenshots, and visually inspect them before reporting done.
5. **Release hygiene**:
   - Keep versions synchronized in `src-tauri/Cargo.toml` and `src-tauri/app.manifest`.
   - Keep all GitHub repository content, docs, commit messages, and release notes strictly in clean English with zero mojibake, and never push private packs.
