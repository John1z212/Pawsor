//! Dedicated 32-clip mouse-coupled animation evaluators for built-in cute species 13..=21:
//! 13 = Pompompurin, 14 = Kuromi, 15 = Mochi Hamster, 16 = Derpy Frog,
//! 17 = Reversible Plush Octopus, 18 = Harp Seal, 19 = Baby Night Fury,
//! 20 = Shiba Bonk, 21 = Chubby Duck.
//!
//! Every single one of all 32 Windows cursor actions is individually choreographed to match
//! both the mouse function (click, double-click, middle-click, hold, drag, file-carry, scroll,
//! skid, bump, hover-link, busy-loading, corner-peek, wake-stretch...) and each species' personality.

use crate::rig::Pose3D;
use std::f32::consts::TAU;

fn sm(a: f32, b: f32, x: f32) -> f32 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn bump(a: f32, b: f32, t: f32) -> f32 {
    let m = (a + b) * 0.5;
    sm(a, m, t) * (1.0 - sm(m, b, t))
}
fn pulse(a: f32, b: f32, t: f32) -> f32 {
    let w = (b - a) * 0.25;
    sm(a, a + w, t) * (1.0 - sm(b - w, b, t))
}
fn blink_at(t: f32) -> f32 {
    bump(0.82, 0.90, t)
}
fn zero_tail(p: [f32; 3]) -> [[f32; 3]; 7] {
    let mut out = [[0.0; 3]; 7];
    for (i, slot) in out.iter_mut().enumerate() {
        let f = i as f32 / 6.0;
        *slot = [p[0], p[1] + 0.04 * f, p[2] - 0.08 - 0.42 * f];
    }
    out
}
/// Smoothly lunges the whole 3D body forward along +Z so clicks physically touch the cursor tip (CONTACT_Z = 0.84)!
fn shift_z(p: &mut Pose3D, dz: f32) {
    p.p[2] += dz;
    p.c[2] += dz;
    p.h[2] += dz;
    for l in &mut p.legs {
        l[0][2] += dz;
        l[1][2] += dz;
    }
    for q in &mut p.tail {
        q[2] += dz;
    }
}

fn base_pose(
    p: [f32; 3],
    c: [f32; 3],
    r: [f32; 2],
    h: [f32; 3],
    legs: [[[f32; 3]; 2]; 4],
    rl: [f32; 4],
    tail: [[f32; 3]; 7],
) -> Pose3D {
    Pose3D {
        p, c, r, h, hy: 0.0, hp: 0.0, hr: 0.0, legs, rl, tail,
        grump: 0.0, blink: 0.0, eye: 0.0, open: 0.0, blush: 0.0, ear: 0.0,
        rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.44, lift: 0.0, shadow: 1.0, morph: 0.0, fan: 0.0,
    }
}

pub fn eval_extra_skin_clip(sk_i: i32, name: &str, t: f32) -> Option<Pose3D> {
    let t = t.clamp(0.0, 1.0);
    Some(match sk_i {
        13 => eval_pompompurin_clip(name, t),
        14 => eval_kuromi_clip(name, t),
        15 => eval_hamster_clip(name, t),
        16 => eval_frog_clip(name, t),
        17 => eval_octopus_clip(name, t),
        18 => eval_seal_clip(name, t),
        19 => eval_dragon_clip(name, t),
        20 => eval_shiba_clip(name, t),
        21 => eval_duck_clip(name, t),
        _ => return None,
    })
}

// ============================================================================
// 13. POMPOMPURIN — Golden pudding pup, ear slaps, beret bounce & caramel flan spin!
// ============================================================================
fn eval_pompompurin_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.34, -0.06];
        let c = [0.0, 0.56, 0.04];
        let h = [0.0, 0.86, 0.08];
        let legs = [
            [[-0.24, 0.50, 0.14], [-0.26, 0.38, 0.24]],
            [[ 0.24, 0.50, 0.14], [ 0.26, 0.38, 0.24]],
            [[-0.20, 0.28, -0.06], [-0.22, 0.08, -0.02]],
            [[ 0.20, 0.28, -0.06], [ 0.22, 0.08, -0.02]],
        ];
        base_pose(p, c, [0.30, 0.26], h, legs, [0.09, 0.09, 0.10, 0.10], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.13 * w.sin();
        p.lift = 0.055 * w.sin().abs();
        p.legs[2][1][2] = -0.02 + 0.15 * w.sin();
        p.legs[3][1][2] = -0.02 - 0.15 * w.sin();
        p.legs[0][1][1] = 0.42 + 0.09 * w.cos();
        p.legs[1][1][1] = 0.42 - 0.09 * w.cos();
        p.fan = 0.28 + 0.24 * w.sin().abs();
        p.hp = -0.06;
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let br = a.sin();
            p.h[1] += 0.018 * br; p.c[1] += 0.012 * br; p.hr = 0.05 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            let mut p = waddle(2.0);
            p.rx = 0.16; p.lift += 0.04; p.fan = 0.72; p.eye = 2.0; p.blush = 0.6;
            p
        }
        "skid" => {
            // Sudden brake: leans far back, chubby feet skidding forward, ears & beret fly up!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.fan = 1.0 * k; p.open = 0.55 * k; p.blush = 0.85 * k;
            p.legs[2][1][2] = 0.16 * k; p.legs[3][1][2] = 0.16 * k;
            p
        }
        "left" => {
            // Left click: lunges forward & slaps LEFT ear + paw directly onto the cursor tip!
            let mut p = stand();
            let wu = bump(0.0, 0.30, t);
            let sl = bump(0.28, 0.74, t);
            p.grump = 0.68 * wu - 0.98 * sl;
            p.rx = -0.10 * wu + 0.24 * sl; p.hr = -0.18 * sl; p.hp = 0.22 * sl; p.fan = 0.45 * sl;
            p.legs[0][1] = [-0.20 + 0.14 * sl, 0.44 + 0.16 * wu - 0.32 * sl, 0.24 + 0.18 * sl];
            shift_z(&mut p, -0.06 * wu + 0.42 * sl);
            p
        }
        "right" => {
            // Right click: lunges forward & slaps RIGHT ear + paw directly onto the cursor tip!
            let mut p = stand();
            let wu = bump(0.0, 0.30, t);
            let sl = bump(0.28, 0.74, t);
            p.ear = 0.68 * wu - 0.98 * sl;
            p.rx = -0.10 * wu + 0.24 * sl; p.hr = 0.18 * sl; p.hp = 0.22 * sl; p.fan = 0.45 * sl;
            p.legs[1][1] = [0.20 - 0.14 * sl, 0.44 + 0.16 * wu - 0.32 * sl, 0.24 + 0.18 * sl];
            shift_z(&mut p, -0.06 * wu + 0.42 * sl);
            p
        }
        "both" => {
            // Middle click: big chubby pudding jump -> BOTH ears & paws slam right onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.60, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.24 * up; p.fan = 1.0 * up; p.morph = 0.85 * slam;
            p.grump = 0.6 * up - 0.95 * slam; p.ear = 0.6 * up - 0.95 * slam;
            p.rx = 0.22 * slam; p.hp = 0.22 * slam; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.40 * slam);
            p
        }
        "double" => {
            // Double left-click: snappy 1-2 LEFT then RIGHT ear bop directly onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.grump = -0.95 * b1; p.ear = -0.95 * b2;
            p.hr = 0.16 * (b2 - b1); p.rx = 0.20 * k; p.lift = 0.12 * k; p.eye = 2.0; p.blush = 0.95;
            shift_z(&mut p, 0.40 * k);
            p
        }
        "double_right" => {
            // Double right-click: playful double beret-pop bounce tapping the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.ear = -0.90 * k; p.fan = 0.90 * k; p.morph = 0.70 * k;
            p.ry = 0.24 * (b1 - b2); p.rx = 0.18 * k; p.eye = 2.0; p.blush = 0.9;
            shift_z(&mut p, 0.38 * k);
            p
        }
        "hold" => {
            // Holding mouse still: squishy pudding crouch wiggling excitedly ready to pounce!
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.46; p.h[1] = 0.74;
            p.rz = 0.08 * (a * 6.0).sin(); p.fan = 0.45; p.hp = 0.12; p.blush = 0.75;
            p
        }
        "drag" => {
            // Left-drag: leaning backward bracing stubby legs tugging the dragged item!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.22 - 0.06 * tug; p.legs[0][1] = [-0.20, 0.44, 0.38]; p.legs[1][1] = [0.20, 0.44, 0.38];
            p.fan = 0.50; p.blush = 0.7;
            p
        }
        "right_drag" => {
            // Right-drag: braced sideways tugging diagonal tether!
            let mut p = stand();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.legs[1][1] = [0.24, 0.48, 0.38]; p.fan = 0.55;
            p
        }
        "file" => {
            // Dragging file: proudly waddling while cradling document in both chubby paws!
            let mut p = waddle(1.0);
            p.legs[0][1] = [-0.14, 0.48, 0.40]; p.legs[1][1] = [0.14, 0.48, 0.40];
            p.eye = 2.0; p.blush = 0.9; p.hp = -0.08;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Caramel Flan pudding spin!
            let mut p = stand();
            p.ry = a; p.morph = 1.0; p.lift = 0.08 + 0.02 * (a * 2.0).sin(); p.fan = 0.55; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° sideways custard cartwheel!
            let mut p = stand();
            p.rz = a; p.morph = 0.85; p.lift = 0.12 + 0.02 * (a * 2.0).sin(); p.fan = 0.55; p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.fan = 1.0 * k; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "purr" => {
            // Gentle petting: melting happy pudding swaying cheeks into hand!
            let mut p = stand();
            p.hr = 0.20 * (a * 2.0).sin(); p.rz = 0.10 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.fan = 0.35 * (a * 2.0).sin().abs();
            p
        }
        "nod" => {
            // Vertical shake: enthusiastic UP-DOWN nod bouncing beret!
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.fan = 0.50 * b; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "dizzy" => {
            // Hard shake: wobbly stumbling pudding with X_X eyes!
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.26 * (a * 2.0).cos(); p.eye = 3.0; p.fan = 0.85;
            p
        }
        "chase" => {
            let mut p = waddle(2.0);
            p.ry = a; p.rz = 0.18; p.eye = 2.0;
            p
        }
        "bump" => {
            // Screen edge bonk: nose hits wall -> recoils back holding beret!
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.28 * rec; p.fan = 0.95 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p.legs[0][1] = [-0.18, 0.72 * rec + 0.38 * (1.0 - rec), 0.26];
            p
        }
        "hand" => {
            // Hovering link: leans eagerly forward pointing right paw at link!
            let mut p = stand();
            p.rx = 0.10; p.legs[1][1] = [0.20, 0.68 + 0.06 * (a * 2.0).sin(), 0.38]; p.eye = 2.0; p.fan = 0.45;
            p
        }
        "no" => {
            // Forbidden cursor: shakes head firmly LEFT-RIGHT refusing!
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.rx = -0.10; p.blush = 0.75;
            p
        }
        "loading" => {
            // System busy: looks straight UP at spinner impatiently tapping foot!
            let mut p = stand();
            p.hp = -0.34; p.legs[3][1][1] = 0.08 + 0.08 * (a * 3.0).sin().max(0.0);
            p.fan = 0.30 * (a * 2.0).sin().abs();
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.22 * k; p.open = 0.90 * k; p.fan = 0.70 * k; p.blush = 0.85;
            p
        }
        "rage" => {
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.hr = 0.22 * sh; p.lift = 0.10 * sh.abs(); p.fan = 1.0; p.open = 0.90; p.blush = 1.0; p.eye = 3.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.26; p.h[1] = 0.80 + 0.015 * a.sin(); p.morph = 0.45; p.blink = blink_at(t);
            p
        }
        "play" => {
            // Happy beret juggle & caramel flan bounce!
            let mut p = stand();
            let b = (a * 2.0).sin().abs();
            p.lift = 0.16 * b; p.fan = 0.95 * b; p.morph = 1.0; p.rz = 0.14 * a.sin(); p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.42; p.h[1] = 0.66; p.morph = 0.85; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.38 + 0.014 * a.sin(); p.h[1] = 0.62 + 0.016 * a.sin();
            p.hp = 0.20; p.morph = 1.0; p.eye = 1.0; p.blush = 0.7;
            p
        }
        "wake" => {
            // Morning arm stretch + wide yawn!
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.legs[0][1] = [-0.26, 0.38 + 0.38 * st, 0.20]; p.legs[1][1] = [0.26, 0.38 + 0.38 * st, 0.20];
            p.open = 0.88 * bump(0.14, 0.52, t); p.fan = 0.75 * st; p.eye = if st > 0.2 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            // Shyly tucked low peeking sideways from screen corner!
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.78; p.hy = 0.42 * a.sin(); p.fan = 0.35; p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 14. KUROMI — Sassy goth-cute jester bunny, pom-pom ear whips & helicopter spin!
// ============================================================================
fn eval_kuromi_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.32, -0.04];
        let c = [0.0, 0.54, 0.02];
        let h = [0.0, 0.86, 0.04];
        let legs = [
            [[-0.20, 0.50, 0.12], [-0.24, 0.36, 0.22]],
            [[ 0.20, 0.50, 0.12], [ 0.24, 0.36, 0.22]],
            [[-0.16, 0.26, -0.04], [-0.18, 0.07, 0.00]],
            [[ 0.16, 0.26, -0.04], [ 0.18, 0.07, 0.00]],
        ];
        base_pose(p, c, [0.24, 0.22], h, legs, [0.08, 0.08, 0.09, 0.09], zero_tail(p))
    };
    let strut = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.11 * w.sin();
        p.lift = 0.06 * w.sin().abs();
        p.legs[2][1][2] = 0.16 * w.sin();
        p.legs[3][1][2] = -0.16 * w.sin();
        p.legs[0][1][1] = 0.42 + 0.09 * w.cos();
        p.legs[1][1][1] = 0.42 - 0.09 * w.cos();
        p.fan = 0.35 + 0.22 * w.sin().abs();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.016 * a.sin(); p.hr = 0.06 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => strut(1.0),
        "run" => {
            let mut p = strut(2.0);
            p.rx = 0.16; p.fan = 0.78; p.blush = 0.45;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.fan = 1.0 * k; p.morph = 0.85 * k;
            p.legs[2][1][2] = 0.18 * k; p.legs[3][1][2] = 0.18 * k;
            p
        }
        "left" => {
            // Left click: lunges forward & whips LEFT jester ear + paw directly onto the cursor tip!
            let mut p = stand();
            let wu = bump(0.0, 0.30, t);
            let sl = bump(0.28, 0.74, t);
            p.grump = 0.65 * wu - 0.98 * sl;
            p.rx = -0.10 * wu + 0.24 * sl; p.hr = -0.20 * sl; p.hp = 0.20 * sl;
            p.legs[0][1] = [-0.20 + 0.14 * sl, 0.42 + 0.16 * wu - 0.30 * sl, 0.22 + 0.20 * sl];
            shift_z(&mut p, -0.06 * wu + 0.42 * sl);
            p
        }
        "right" => {
            // Right click: lunges forward & whips RIGHT jester ear + paw directly onto the cursor tip!
            let mut p = stand();
            let wu = bump(0.0, 0.30, t);
            let sl = bump(0.28, 0.74, t);
            p.ear = 0.65 * wu - 0.98 * sl;
            p.rx = -0.10 * wu + 0.24 * sl; p.hr = 0.20 * sl; p.hp = 0.20 * sl;
            p.legs[1][1] = [0.20 - 0.14 * sl, 0.42 + 0.16 * wu - 0.30 * sl, 0.22 + 0.20 * sl];
            shift_z(&mut p, -0.06 * wu + 0.42 * sl);
            p
        }
        "both" => {
            // Middle click: jump + BOTH pom-pom jester ears slam forward onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.60, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.24 * up; p.grump = 0.6 * up - 0.98 * slam; p.ear = 0.6 * up - 0.98 * slam;
            p.rx = 0.22 * slam; p.morph = 0.9 * slam; p.blush = 0.9;
            shift_z(&mut p, 0.40 * slam);
            p
        }
        "double" => {
            // Double left-click: sassy 1-2 LEFT then RIGHT pom-pom ear whip onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.grump = -0.95 * b1; p.ear = -0.95 * b2; p.hr = 0.18 * (b2 - b1);
            p.rx = 0.20 * k; p.lift = 0.14 * k; p.morph = 0.75 * k;
            shift_z(&mut p, 0.40 * k);
            p
        }
        "double_right" => {
            // Double right-click: cheeky punk skull flash + double ear flare onto cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.ear = -0.92 * k; p.fan = 0.95 * k; p.morph = 1.0 * k;
            p.ry = 0.26 * (b1 - b2); p.rx = 0.18 * k;
            shift_z(&mut p, 0.38 * k);
            p
        }
        "hold" => {
            // Holding mouse still: mischievous crouching stance plotting a prank!
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.46; p.h[1] = 0.76;
            p.rz = 0.08 * (a * 6.0).sin(); p.fan = 0.55; p.morph = 0.55;
            p
        }
        "drag" => {
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.legs[0][1] = [-0.18, 0.46, 0.38]; p.legs[1][1] = [0.18, 0.46, 0.38];
            p.fan = 0.60;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.legs[1][1] = [0.22, 0.50, 0.38]; p.morph = 0.7;
            p
        }
        "file" => {
            // Dragging file: sassy strut carrying document proudly in both paws!
            let mut p = strut(1.0);
            p.legs[0][1] = [-0.14, 0.48, 0.40]; p.legs[1][1] = [0.14, 0.48, 0.40]; p.eye = 2.0;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Helicopter Jester Spin!
            let mut p = stand();
            p.ry = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.fan = 1.0; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rz = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.fan = 0.95; p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.fan = 0.95 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            // Tsundere blush melting happily when petted!
            let mut p = stand();
            p.hr = 0.20 * (a * 2.0).sin(); p.rz = 0.10 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.fan = 0.35;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.eye = 2.0; p.blush = 0.7;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.28 * (a * 2.0).cos(); p.eye = 3.0; p.fan = 0.95;
            p
        }
        "chase" => {
            let mut p = strut(2.0);
            p.ry = a; p.rz = 0.20; p.fan = 0.85;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.30 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 }; p.morph = 1.0 * rec; p.fan = 0.9 * rec;
            p
        }
        "hand" => {
            let mut p = stand();
            p.rx = 0.10; p.legs[1][1] = [0.20, 0.68 + 0.06 * (a * 2.0).sin(), 0.38]; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.morph = 0.9; p.rx = -0.10;
            p
        }
        "loading" => {
            // System busy: looks straight UP tapping foot impatiently!
            let mut p = stand();
            p.hp = -0.36; p.morph = 0.6; p.legs[3][1][1] = 0.07 + 0.09 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.22 * k; p.open = 0.90 * k; p.fan = 0.65 * k; p.morph = 0.7 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.hr = 0.24 * sh; p.lift = 0.12 * sh.abs(); p.morph = 1.0; p.fan = 1.0; p.open = 0.95; p.eye = 3.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.24; p.h[1] = 0.80 + 0.015 * a.sin(); p.blink = blink_at(t);
            p
        }
        "play" => {
            let mut p = stand();
            p.rz = 0.16 * (a * 2.0).sin(); p.lift = 0.12 * (a * 2.0).sin().abs();
            p.fan = 0.90; p.morph = 0.75; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.40; p.h[1] = 0.66; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.20; p.c[1] = 0.36 + 0.014 * a.sin(); p.h[1] = 0.62 + 0.015 * a.sin(); p.hp = 0.22; p.eye = 1.0;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.legs[0][1] = [-0.24, 0.36 + 0.38 * st, 0.18]; p.legs[1][1] = [0.24, 0.36 + 0.38 * st, 0.18];
            p.open = 0.80 * bump(0.14, 0.52, t); p.fan = 0.7 * st;
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.26; p.h[1] = 0.78; p.hy = 0.42 * a.sin(); p.morph = 0.5; p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 15. MOCHI HAMSTER — Stuffed cheeks, sunflower seed nibble & HAMSTER WHEEL 360°!
// ============================================================================
fn eval_hamster_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.34, -0.06];
        let c = [0.0, 0.48, 0.06];
        let h = [0.0, 0.76, 0.12];
        let legs = [
            [[-0.18, 0.46, 0.22], [-0.14, 0.42, 0.34]],
            [[ 0.18, 0.46, 0.22], [ 0.14, 0.42, 0.34]],
            [[-0.20, 0.24, -0.02], [-0.22, 0.07, 0.04]],
            [[ 0.20, 0.24, -0.02], [ 0.22, 0.07, 0.04]],
        ];
        base_pose(p, c, [0.32, 0.30], h, legs, [0.07, 0.07, 0.08, 0.08], zero_tail(p))
    };
    let scurry = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.lift = 0.06 * w.sin().abs();
        p.rz = 0.12 * w.sin();
        p.legs[2][1][2] = 0.04 + 0.16 * w.sin();
        p.legs[3][1][2] = 0.04 - 0.16 * w.sin();
        p.legs[0][1][2] = 0.32 - 0.12 * w.sin();
        p.legs[1][1][2] = 0.32 + 0.12 * w.sin();
        p.fan = 0.25 + 0.22 * w.sin().abs();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.016 * a.sin(); p.morph = 1.0; p.fan = 0.24 + 0.10 * (a * 3.0).sin().abs(); p.blink = blink_at(t);
            p
        }
        "walk" => scurry(1.0),
        "run" => {
            let mut p = scurry(2.0);
            p.rx = 0.18; p.fan = 0.65; p.blush = 0.65;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.fan = 1.0 * k; p.blush = 0.95; p.legs[2][1][2] = 0.18 * k; p.legs[3][1][2] = 0.18 * k;
            p
        }
        "left" => {
            // Left click: hops forward & pokes LEFT pink paw right onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.82, t);
            p.legs[0][1] = [-0.14 + 0.08 * k, 0.44 - 0.30 * k, 0.26 + 0.18 * k];
            p.fan = 0.75 * k; p.rx = 0.22 * k; p.hr = -0.14 * k;
            shift_z(&mut p, 0.42 * k);
            p
        }
        "right" => {
            // Right click: hops forward & pokes RIGHT pink paw right onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.82, t);
            p.legs[1][1] = [0.14 - 0.08 * k, 0.44 - 0.30 * k, 0.26 + 0.18 * k];
            p.fan = 0.75 * k; p.rx = 0.22 * k; p.hr = 0.14 * k;
            shift_z(&mut p, 0.42 * k);
            p
        }
        "both" => {
            // Middle click: puffy-cheek jump-thump directly onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.24 * up; p.fan = 1.0 * up.max(slam); p.eye = 2.0; p.blush = 1.0; p.rx = 0.22 * slam; p.hp = 0.18 * slam;
            shift_z(&mut p, 0.40 * slam);
            p
        }
        "double" => {
            // Double click: 1-2 speedy left-right hamster paw pat directly on the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.legs[0][1] = [-0.10, 0.44 - 0.28 * b1, 0.32 + 0.16 * b1];
            p.legs[1][1] = [ 0.10, 0.44 - 0.28 * b2, 0.32 + 0.16 * b2];
            p.fan = 0.85 * k; p.rx = 0.20 * k; p.eye = 2.0; p.blush = 0.95;
            shift_z(&mut p, 0.40 * k);
            p
        }
        "double_right" => {
            // Double right-click: rapid cheek-stuff double crunch leaning onto cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.morph = 1.0; p.fan = 0.4 + 0.6 * k; p.rx = 0.18 * k; p.hr = 0.16 * (a * 2.0).sin(); p.eye = 2.0;
            shift_z(&mut p, 0.36 * k);
            p
        }
        "hold" => {
            // Holding mouse still: crouches clutching sunflower seed trembling!
            let mut p = stand();
            p.p[1] = 0.26; p.h[1] = 0.68; p.morph = 1.0;
            p.fan = 0.60 + 0.25 * (a * 5.0).sin().abs(); p.rz = 0.06 * (a * 6.0).sin();
            p
        }
        "drag" => {
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.legs[0][1][2] = 0.44; p.legs[1][1][2] = 0.44; p.fan = 0.80;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.fan = 0.70;
            p
        }
        "file" => {
            // Dragging file: proudly scurrying holding paper in tiny paws!
            let mut p = scurry(2.0);
            p.legs[0][1] = [-0.14, 0.48, 0.42]; p.legs[1][1] = [0.14, 0.48, 0.42]; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° HAMSTER WHEEL SPRINT!
            let mut p = stand();
            p.rx = a; p.lift = 0.12 + 0.02 * (a * 2.0).sin(); p.fan = 0.65; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rz = a; p.lift = 0.12 + 0.02 * (a * 2.0).sin(); p.fan = 0.65; p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.26 * k; p.fan = 0.85 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = stand();
            p.morph = 1.0; p.hr = 0.18 * (a * 2.0).sin(); p.rz = 0.09 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.fan = 0.60;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.morph = 1.0; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.26 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos(); p.eye = 3.0; p.fan = 1.0;
            p
        }
        "chase" => {
            let mut p = scurry(2.0);
            p.ry = a; p.rz = 0.18; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.30 * rec; p.fan = 1.0 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.rx = 0.08; p.legs[1][1] = [0.16, 0.64 + 0.06 * (a * 2.0).sin(), 0.40]; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.fan = 0.85; p.rx = -0.10;
            p
        }
        "loading" => {
            // System busy: looks straight UP munching sunflower seed while waiting!
            let mut p = stand();
            p.hp = -0.34; p.morph = 1.0; p.fan = 0.35 + 0.25 * (a * 4.0).sin().abs();
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.22 * k; p.open = 0.85 * k; p.fan = 0.85 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.fan = 1.0; p.hr = 0.22 * sh; p.lift = 0.10 * sh.abs(); p.open = 0.9; p.blush = 1.0; p.eye = 3.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.72 + 0.015 * a.sin(); p.morph = 1.0; p.blink = blink_at(t);
            p
        }
        "play" => {
            let mut p = stand();
            let nib = (a * 6.0).sin().abs();
            p.morph = 1.0; p.fan = 0.45 + 0.45 * nib; p.hp = 0.14 * nib;
            p.legs[0][1][1] = 0.46 + 0.05 * nib; p.legs[1][1][1] = 0.46 + 0.05 * nib;
            p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.24; p.h[1] = 0.60; p.morph = 1.0; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.24; p.h[1] = 0.58 + 0.015 * a.sin(); p.morph = 1.0; p.fan = 0.45; p.eye = 1.0; p.blush = 0.8;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.legs[0][1] = [-0.20, 0.42 + 0.30 * st, 0.28]; p.legs[1][1] = [0.20, 0.42 + 0.30 * st, 0.28];
            p.open = 0.85 * bump(0.14, 0.52, t); p.fan = 0.6 * st;
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.70; p.morph = 1.0; p.hy = 0.42 * a.sin(); p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 16. DERPY FROG — Springy frog hops, 3D SHOOTING PINK TONGUE on click/drag & ribbit!
// ============================================================================
fn eval_frog_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.26, -0.06];
        let c = [0.0, 0.40, 0.06];
        let h = [0.0, 0.64, 0.10];
        let legs = [
            [[-0.24, 0.34, 0.18], [-0.26, 0.08, 0.26]],
            [[ 0.24, 0.34, 0.18], [ 0.26, 0.08, 0.26]],
            [[-0.24, 0.22, -0.10], [-0.28, 0.07, -0.02]],
            [[ 0.24, 0.22, -0.10], [ 0.28, 0.07, -0.02]],
        ];
        base_pose(p, c, [0.30, 0.28], h, legs, [0.08, 0.08, 0.10, 0.10], zero_tail(p))
    };
    let hop_gait = |spd: f32| {
        let mut p = stand();
        let w = (a * spd).sin().max(0.0);
        p.lift = 0.22 * w;
        p.rx = -0.16 * w + 0.12 * (1.0 - w);
        p.legs[2][1][2] = -0.02 - 0.24 * w;
        p.legs[3][1][2] = -0.02 - 0.24 * w;
        p.legs[0][1][1] = 0.08 + 0.16 * w;
        p.legs[1][1][1] = 0.08 + 0.16 * w;
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let br = a.sin();
            p.h[1] += 0.016 * br; p.morph = 0.18 * br.max(0.0); p.blink = blink_at(t);
            p
        }
        "walk" => hop_gait(1.0),
        "run" => {
            let mut p = hop_gait(2.0);
            p.lift *= 1.18; p.eye = 2.0; p.blush = 0.6;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.28 * k; p.morph = 0.9 * k; p.open = 0.65 * k;
            p.legs[0][1][2] = 0.38 * k + 0.26 * (1.0 - k); p.legs[1][1][2] = 0.38 * k + 0.26 * (1.0 - k);
            p
        }
        "left" => {
            // Left click: ZAP! Lunges forward & shoots 3D pink tongue straight onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.fan = 1.0 * k; p.open = 0.90 * k; p.rx = 0.18 * k; p.hp = 0.24 * k; p.hy = -0.06 * k;
            shift_z(&mut p, 0.14 * k);
            p
        }
        "right" => {
            // Right click: cheeky forward pink tongue flick hitting the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.fan = 0.95 * k; p.open = 0.90 * k; p.rx = 0.18 * k; p.hp = 0.24 * k; p.hy = 0.08 * k; p.hr = 0.12 * k;
            shift_z(&mut p, 0.14 * k);
            p
        }
        "both" => {
            // Middle click: big belly-flop jump + MEGA tongue strike right onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let zap = sm(0.42, 0.60, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.26 * up; p.fan = 1.0 * zap; p.open = 0.95 * zap; p.morph = 0.75 * up; p.hp = 0.24 * zap;
            shift_z(&mut p, 0.16 * zap);
            p
        }
        "double" => {
            // Double left-click: rapid 1-2 DOUBLE PINK TONGUE ZAP onto cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.44, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.fan = 1.0 * k; p.open = 0.95 * k; p.hp = 0.24 * k; p.hy = 0.08 * (b2 - b1); p.lift = 0.10 * k;
            shift_z(&mut p, 0.14 * k);
            p
        }
        "double_right" => {
            // Double right-click: double vocal-sac RIBBIT puff leaning toward cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.morph = 1.0 * k; p.fan = 0.85 * k; p.hp = 0.22 * k; p.lift = 0.12 * k; p.eye = 2.0; p.blush = 0.9;
            shift_z(&mut p, 0.16 * k);
            p
        }
        "hold" => {
            // Holding mouse still: coiled flat frog crouch puffing throat sac ready to leap!
            let mut p = stand();
            p.p[1] = 0.20; p.h[1] = 0.56;
            p.morph = 0.55 + 0.35 * (a * 4.0).sin().abs(); p.rz = 0.06 * (a * 5.0).sin();
            p
        }
        "drag" => {
            // Left-drag: latches 3D pink tongue onto the dragged item and LEANS BACK pulling!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.fan = 0.90; p.open = 0.85; p.rx = -0.22 - 0.06 * tug;
            p
        }
        "right_drag" => {
            // Right-drag: tongue latched diagonally pulling sideways!
            let mut p = stand();
            p.fan = 0.85; p.open = 0.80; p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14;
            p
        }
        "file" => {
            // Dragging file: frog holds document cleanly on tongue tip while hopping proudly!
            let mut p = hop_gait(1.0);
            p.fan = 0.55; p.open = 0.55; p.eye = 2.0;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Water-Drop Frog Somersault!
            let mut p = stand();
            p.rx = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rz = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.30 * k; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.18 * (a * 2.0).sin(); p.rz = 0.09 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.morph = 0.50;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.morph = 0.45 * b; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.25 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos(); p.eye = 3.0; p.fan = 0.45;
            p
        }
        "chase" => {
            let mut p = hop_gait(2.0);
            p.ry = a; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.30 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 }; p.morph = 0.85 * rec;
            p
        }
        "hand" => {
            // Hovering link: points front right frog hand eagerly toward link!
            let mut p = stand();
            p.rx = 0.08; p.legs[1][1] = [0.22, 0.52 + 0.06 * (a * 2.0).sin(), 0.38]; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.rx = -0.10; p.blush = 0.7;
            p
        }
        "loading" => {
            // System busy: tilts head straight UP watching spinner puffing throat sac!
            let mut p = stand();
            p.hp = -0.36; p.morph = 0.55 * (a * 2.0).sin().abs();
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.morph = 1.0 * k; p.hp = -0.24 * k; p.open = 0.85 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.morph = 1.0; p.hr = 0.22 * sh; p.lift = 0.12 * sh.abs(); p.open = 0.95; p.blush = 1.0; p.eye = 3.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.h[1] = 0.60 + 0.015 * a.sin(); p.morph = 0.30 * a.sin().max(0.0); p.blink = blink_at(t);
            p
        }
        "play" => {
            // Playful frog catching buzzing fly with tongue & ribbiting!
            let mut p = stand();
            let zap = bump(0.28, 0.72, t);
            p.fan = 0.95 * zap; p.open = 0.85 * zap; p.hp = -0.20 * zap; p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.18; p.h[1] = 0.52; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.18; p.h[1] = 0.50 + 0.015 * a.sin(); p.eye = 1.0; p.morph = 0.25 * a.sin().abs();
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.lift = 0.12 * st; p.open = 0.85 * bump(0.14, 0.52, t); p.morph = 0.6 * st;
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.22; p.h[1] = 0.58; p.hy = 0.42 * a.sin(); p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 17. REVERSIBLE PLUSH OCTOPUS — 8 wavy tentacles + real-time Pink <-> Indigo mood flip!
// ============================================================================
fn eval_octopus_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.26, 0.0];
        let c = [0.0, 0.44, 0.0];
        let h = [0.0, 0.56, 0.0];
        let legs = [
            [[-0.22, 0.20, 0.20], [-0.26, 0.10, 0.26]],
            [[ 0.22, 0.20, 0.20], [ 0.26, 0.10, 0.26]],
            [[-0.22, 0.20, -0.20], [-0.26, 0.10, -0.26]],
            [[ 0.22, 0.20, -0.20], [ 0.26, 0.10, -0.26]],
        ];
        base_pose(p, c, [0.32, 0.32], h, legs, [0.08; 4], zero_tail(p))
    };
    let glide = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.lift = 0.08 + 0.08 * w.sin().abs();
        p.rx = 0.14; p.rz = 0.10 * w.sin(); p.fan = 0.45 + 0.32 * w.sin().abs();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.lift = 0.04 + 0.03 * a.sin(); p.hr = 0.06 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => glide(1.0),
        "run" => {
            let mut p = glide(2.0);
            p.fan = 0.90; p.eye = 2.0; p.blush = 0.65;
            p
        }
        "skid" => {
            // Sudden stop flips briefly to grumpy indigo bracing all 8 tentacles!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.morph = k; p.rx = -0.28 * k; p.fan = 1.0 * k;
            p
        }
        "left" => {
            // Left click: glides forward & taps front pink tentacle directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.rx = 0.24 * k; p.hr = -0.18 * k; p.hp = 0.18 * k; p.fan = 0.90 * k; p.lift = 0.08 * k;
            shift_z(&mut p, 0.36 * k);
            p
        }
        "right" => {
            // Right click: flips to Indigo grumpy & slaps front tentacle directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.82, t);
            p.morph = 0.85 * k; p.rx = 0.24 * k; p.hr = 0.18 * k; p.hp = 0.18 * k; p.fan = 0.90 * k;
            shift_z(&mut p, 0.36 * k);
            p
        }
        "both" => {
            // Middle click: big 8-tentacle starfish jump-splat directly onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.26 * up; p.fan = 1.0 * up.max(slam); p.rx = 0.22 * slam; p.eye = 2.0; p.blush = 1.0; p.hp = 0.16 * slam;
            shift_z(&mut p, 0.36 * slam);
            p
        }
        "double" => {
            // Double left-click: 1-2 alternating bubbly pink bounce directly on the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.lift = 0.16 * k; p.rx = 0.20 * k; p.hr = 0.20 * (b2 - b1); p.fan = 0.95 * k; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.36 * k);
            p
        }
        "double_right" => {
            // Double right-click: rapid pink <-> indigo reversible mood tap on the cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.morph = k; p.lift = 0.12 * k; p.rx = 0.20 * k; p.rz = 0.18 * (a * 2.0).sin() * k; p.fan = 0.95 * k;
            shift_z(&mut p, 0.34 * k);
            p
        }
        "hold" => {
            // Holding mouse still: suctions low pulsing tentacles ready to spring!
            let mut p = stand();
            p.lift = 0.0; p.fan = 0.85; p.rz = 0.07 * (a * 6.0).sin(); p.blush = 0.8;
            p
        }
        "drag" => {
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.fan = 0.95; p.lift = 0.06;
            p
        }
        "right_drag" => {
            // Right-drag: turns grumpy Indigo pulling sideways!
            let mut p = stand();
            p.morph = 0.90; p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.fan = 0.90;
            p
        }
        "file" => {
            // Dragging file: glides happily carrying paper with front tentacles!
            let mut p = glide(1.0);
            p.fan = 0.75; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Pinwheel Tentacle Vortex!
            let mut p = stand();
            p.ry = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.fan = 1.0; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rz = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.fan = 1.0; p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.fan = 1.0 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = stand();
            p.lift = 0.08 + 0.04 * (a * 2.0).sin(); p.hr = 0.20 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 1.0; p.morph = 0.0;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.26 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos();
            p.morph = 0.5 + 0.5 * (a * 2.0).sin(); p.eye = 3.0; p.fan = 0.95;
            p
        }
        "chase" => {
            let mut p = glide(2.0);
            p.ry = a; p.fan = 1.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.morph = rec; p.rx = -0.30 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.rx = 0.14; p.lift = 0.10 + 0.04 * (a * 2.0).sin(); p.fan = 0.80; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.morph = 1.0; p.grump = 1.0; p.hy = 0.44 * (a * 3.0).sin();
            p
        }
        "loading" => {
            // System busy: floats bobbing & looking UP at spinner waving tentacles impatiently!
            let mut p = stand();
            p.hp = -0.30; p.rz = 0.14 * (a * 2.0).sin(); p.lift = 0.08 + 0.04 * (a * 2.0).cos(); p.fan = 0.72;
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.lift = 0.14 * k; p.hp = -0.22 * k; p.open = 0.85 * k; p.fan = 0.75 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.morph = 1.0; p.grump = 1.0; p.lift = 0.14 * sh.abs(); p.hr = 0.22 * sh; p.fan = 1.0; p.open = 0.90;
            p
        }
        "sit" => {
            let mut p = stand();
            p.lift = 0.02 * a.sin().abs(); p.blink = blink_at(t);
            p
        }
        "play" => {
            // Viral Plushie Flip-Flop Trick: pink happy <-> indigo grumpy!
            let mut p = stand();
            let flip = bump(0.25, 0.75, t);
            p.morph = flip; p.lift = 0.18 * bump(0.15, 0.85, t);
            p.rx = TAU * sm(0.20, 0.45, t) + TAU * sm(0.55, 0.80, t);
            p.fan = 0.85; p.eye = if flip > 0.5 { 0.0 } else { 2.0 };
            p
        }
        "lie" => {
            let mut p = stand();
            p.h[1] = 0.48; p.fan = 0.3; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.h[1] = 0.46 + 0.018 * a.sin(); p.eye = 1.0; p.blush = 0.7;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.lift = 0.16 * st; p.fan = 1.0 * st; p.open = 0.80 * bump(0.14, 0.52, t);
            p
        }
        "corner" => {
            let mut p = stand();
            p.hy = 0.42 * a.sin(); p.fan = 0.35; p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 18. HARP SEAL — Yuki-chan marshmallow belly bounce, flipper claps & snowball roll!
// ============================================================================
fn eval_seal_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.28, -0.26];
        let c = [0.0, 0.36, 0.16];
        let h = [0.0, 0.58, 0.40];
        let legs = [
            [[-0.30, 0.28, 0.12], [-0.52, 0.14, 0.18]],
            [[ 0.30, 0.28, 0.12], [ 0.52, 0.14, 0.18]],
            [[-0.10, 0.24, -0.40], [-0.26, 0.22, -0.66]],
            [[ 0.10, 0.24, -0.40], [ 0.26, 0.22, -0.66]],
        ];
        base_pose(p, c, [0.32, 0.34], h, legs, [0.10; 4], zero_tail(p))
    };
    let galumph = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        let b = w.sin().max(0.0);
        p.lift = 0.14 * b;
        p.rx = -0.18 * w.sin();
        p.legs[0][1][1] = 0.14 + 0.18 * b;
        p.legs[1][1][1] = 0.14 + 0.18 * b;
        p.legs[2][1][1] = 0.22 + 0.14 * (-w.sin()).max(0.0);
        p.legs[3][1][1] = 0.22 + 0.14 * (-w.sin()).max(0.0);
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.018 * a.sin(); p.hr = 0.06 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => galumph(1.0),
        "run" => {
            let mut p = galumph(2.0);
            p.lift *= 1.18; p.eye = 2.0; p.blush = 0.65;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.28 * k; p.open = 0.55 * k; p.blush = 0.9;
            p.legs[0][1][2] = 0.36 * k + 0.18 * (1.0 - k); p.legs[1][1][2] = 0.36 * k + 0.18 * (1.0 - k);
            p
        }
        "left" => {
            // Left click: slides forward & slaps LEFT flipper + nose boop directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.legs[0][1] = [-0.14 * k - 0.52 * (1.0 - k), 0.10 * k + 0.14 * (1.0 - k), 0.46 * k + 0.18 * (1.0 - k)];
            p.rx = 0.18 * k; p.hr = -0.14 * k; p.eye = 2.0; p.blush = 0.85;
            shift_z(&mut p, 0.32 * k);
            p
        }
        "right" => {
            // Right click: slides forward & slaps RIGHT flipper + nose boop directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.legs[1][1] = [0.14 * k + 0.52 * (1.0 - k), 0.10 * k + 0.14 * (1.0 - k), 0.46 * k + 0.18 * (1.0 - k)];
            p.rx = 0.18 * k; p.hr = 0.14 * k; p.eye = 2.0; p.blush = 0.85;
            shift_z(&mut p, 0.32 * k);
            p
        }
        "both" => {
            // Middle click: big joyful BOTH-FLIPPER THUNDER CLAP right onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.12, 0.82, t);
            p.legs[0][1] = [-0.14 * k - 0.52 * (1.0 - k), 0.12 * k + 0.14 * (1.0 - k), 0.46 * k + 0.18 * (1.0 - k)];
            p.legs[1][1] = [ 0.14 * k + 0.52 * (1.0 - k), 0.12 * k + 0.14 * (1.0 - k), 0.46 * k + 0.18 * (1.0 - k)];
            p.lift = 0.12 * k; p.rx = 0.16 * k; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "double" => {
            // Double left-click: crisp 1-2 DOUBLE CLAP right onto the cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.legs[0][1] = [-0.14 * k - 0.52 * (1.0 - k), 0.12 * k + 0.14 * (1.0 - k), 0.46 * k + 0.18 * (1.0 - k)];
            p.legs[1][1] = [ 0.14 * k + 0.52 * (1.0 - k), 0.12 * k + 0.14 * (1.0 - k), 0.46 * k + 0.18 * (1.0 - k)];
            p.lift = 0.10 * k; p.rx = 0.16 * k; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "double_right" => {
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.legs[1][1] = [0.16 * k + 0.52 * (1.0 - k), 0.12 + 0.24 * k, 0.44 * k + 0.18 * (1.0 - k)];
            p.hr = 0.18 * (b1 - b2); p.eye = 2.0; p.blush = 0.9;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "hold" => {
            // Holding mouse still: flat squishy seal loaf wiggling flippers excitedly!
            let mut p = stand();
            p.h[1] = 0.50; p.rz = 0.06 * (a * 6.0).sin(); p.blush = 0.85;
            p.legs[0][1][1] = 0.18 + 0.08 * (a * 6.0).sin().abs();
            p.legs[1][1][1] = 0.18 + 0.08 * (a * 6.0).cos().abs();
            p
        }
        "drag" => {
            let mut p = stand();
            p.rx = -0.20 - 0.06 * (a * 2.0).sin(); p.legs[0][1][2] = 0.34; p.legs[1][1][2] = 0.34;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.12;
            p
        }
        "file" => {
            // Dragging file: galumphing happily balancing document on nose/flippers!
            let mut p = galumph(1.0);
            p.hp = -0.14; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Mochi Snowball Log Roll!
            let mut p = stand();
            p.rz = a; p.lift = 0.12 + 0.02 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rx = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.24 * k; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.20 * (a * 2.0).sin(); p.rz = 0.10 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 1.0;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.25 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos(); p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = galumph(2.0);
            p.ry = a; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.28 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.legs[1][1] = [0.46, 0.48 + 0.06 * (a * 2.0).sin(), 0.32]; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.blush = 0.7;
            p
        }
        "loading" => {
            let mut p = stand();
            p.hp = -0.36; p.legs[1][1][1] = 0.14 + 0.12 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.26 * k; p.open = 0.85 * k; p.blush = 0.85;
            p
        }
        "rage" => {
            let mut p = stand();
            let cl = (a * 5.0).sin().abs();
            p.legs[0][1][1] = 0.14 + 0.26 * cl; p.legs[1][1][1] = 0.14 + 0.26 * cl;
            p.hr = 0.22 * (a * 5.0).sin(); p.open = 0.90; p.blush = 1.0; p.eye = 3.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.h[1] = 0.56 + 0.016 * a.sin(); p.blink = blink_at(t);
            p
        }
        "play" => {
            let mut p = stand();
            let b = (a * 2.0).sin().abs();
            p.hp = -0.24; p.legs[0][1][1] = 0.16 + 0.22 * b; p.legs[1][1][1] = 0.16 + 0.22 * b;
            p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.h[1] = 0.48; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.h[1] = 0.44 + 0.015 * a.sin(); p.hp = 0.18; p.eye = 1.0; p.blush = 0.7;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.hp = -0.22 * st; p.open = 0.85 * bump(0.14, 0.52, t);
            p.legs[0][1][1] = 0.14 + 0.22 * st; p.legs[1][1][1] = 0.14 + 0.22 * st;
            p
        }
        "corner" => {
            let mut p = stand();
            p.h[1] = 0.52; p.hy = 0.42 * a.sin(); p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 19. BABY NIGHT FURY — Cat-dragon prowl, winged flight, plasma charge & aerial barrel roll!
// ============================================================================
fn eval_dragon_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let make_tail = |p: [f32; 3], lift_tip: f32| -> [[f32; 3]; 7] {
        let mut out = [[0.0; 3]; 7];
        for (i, slot) in out.iter_mut().enumerate() {
            let f = i as f32 / 6.0;
            *slot = [p[0], p[1] + 0.08 * (f * 2.2).sin() + lift_tip * f, p[2] - 0.10 - 0.78 * f];
        }
        out
    };
    let stand = || {
        let p = [0.0, 0.34, -0.22];
        let c = [0.0, 0.46, 0.16];
        let h = [0.0, 0.72, 0.36];
        let legs = [
            [[-0.22, 0.40, 0.18], [-0.24, 0.08, 0.22]],
            [[ 0.22, 0.40, 0.18], [ 0.24, 0.08, 0.22]],
            [[-0.20, 0.30, -0.20], [-0.22, 0.08, -0.18]],
            [[ 0.20, 0.30, -0.20], [ 0.22, 0.08, -0.18]],
        ];
        base_pose(p, c, [0.24, 0.26], h, legs, [0.09; 4], make_tail(p, 0.06))
    };
    let prowl = || {
        let mut p = stand();
        let s = a.sin();
        p.legs[0][1][2] = 0.22 + 0.18 * s;
        p.legs[1][1][2] = 0.22 - 0.18 * s;
        p.legs[2][1][2] = -0.18 - 0.18 * s;
        p.legs[3][1][2] = -0.18 + 0.18 * s;
        p.lift = 0.04 * s.abs(); p.fan = 0.18;
        p
    };
    let fly = || {
        let mut p = stand();
        p.lift = 0.22 + 0.06 * (a * 2.0).sin();
        p.rx = 0.12; p.fan = 1.0; p.ear = -0.35;
        p.legs[0][1] = [-0.22, 0.22, 0.04]; p.legs[1][1] = [0.22, 0.22, 0.04];
        p.legs[2][1] = [-0.20, 0.20, -0.34]; p.legs[3][1] = [0.20, 0.20, -0.34];
        p.shadow = 0.72;
        p
    };
    let res = match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.016 * a.sin(); p.hr = 0.07 * a.sin(); p.ear = 0.15; p.blink = blink_at(t);
            p
        }
        "walk" => prowl(),
        "run" => fly(),
        "skid" => {
            // Aerial air-brake: wings flare straight out to stop mid-air!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.fan = 1.0 * k; p.ear = 0.45 * k;
            p.legs[0][1][2] = 0.38 * k + 0.22 * (1.0 - k); p.legs[1][1][2] = 0.38 * k + 0.22 * (1.0 - k);
            p
        }
        "left" => {
            // Left click: lunges forward & swipes LEFT dragon paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.legs[0][1] = [-0.08 * k - 0.24 * (1.0 - k), 0.08 + 0.10 * bump(0.06, 0.32, t), 0.56 * k + 0.22 * (1.0 - k)];
            p.rx = 0.18 * k; p.fan = 0.65 * k; p.hr = -0.14 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "right" => {
            // Right click: lunges forward & swipes RIGHT dragon paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.legs[1][1] = [0.08 * k + 0.24 * (1.0 - k), 0.08 + 0.10 * bump(0.06, 0.32, t), 0.56 * k + 0.22 * (1.0 - k)];
            p.rx = 0.18 * k; p.fan = 0.65 * k; p.hr = 0.14 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "both" => {
            // Middle click: spreads bat wings high -> plasma slam right onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.26 * up; p.fan = 1.0 * up.max(slam); p.open = 0.90 * slam; p.morph = 0.95 * slam; p.rx = 0.20 * slam;
            p.legs[0][1][2] = 0.22 + 0.32 * slam; p.legs[1][1][2] = 0.22 + 0.32 * slam;
            shift_z(&mut p, 0.28 * slam);
            p
        }
        "double" => {
            // Double left-click: 1-2 quick left-right dragon paw pounce directly on the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.legs[0][1] = [-0.10, 0.08, 0.22 + 0.32 * b1]; p.legs[1][1] = [0.10, 0.08, 0.22 + 0.32 * b2];
            p.rx = 0.16 * k; p.fan = 0.85 * k; p.morph = 0.85 * k; p.open = 0.70 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "double_right" => {
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.fan = 0.95 * k; p.ry = 0.24 * (b1 - b2); p.rx = 0.16 * k; p.ear = 0.45 * k;
            shift_z(&mut p, 0.26 * k);
            p
        }
        "hold" => {
            // Holding mouse still: Toothless cat-like low stalk crouch wiggling butt!
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.34; p.h[1] = 0.58;
            p.rz = 0.07 * (a * 6.0).sin(); p.fan = 0.50; p.grump = 0.55;
            p
        }
        "drag" => {
            // Left-drag: flapping hard leaning BACK pulling the dragged object!
            let mut p = fly();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.lift = 0.14; p.fan = 0.95;
            p
        }
        "right_drag" => {
            let mut p = fly();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.lift = 0.14; p.fan = 0.90;
            p
        }
        "file" => {
            // Dragging file: swooping flight carrying the document proudly!
            let mut p = fly();
            p.lift = 0.18; p.fan = 0.90; p.eye = 2.0;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Aerial Barrel Roll (wings tucked cleanly inside viewport)!
            let mut p = fly();
            p.rz = a; p.lift = 0.22; p.fan = 0.62; p.eye = 2.0;
            p
        }
        "hroll" => {
            let mut p = fly();
            p.rx = a; p.lift = 0.22; p.fan = 0.58; p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.30 * k; p.fan = 1.0 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.20 * (a * 2.0).sin(); p.rz = 0.09 * (a * 2.0).sin(); p.blush = 1.0; p.eye = 2.0; p.ear = 0.40;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.eye = 2.0; p.ear = 0.35;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.26 * (a * 2.0).cos(); p.fan = 0.85; p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = fly();
            p.ry = a; p.rz = 0.22;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.30 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 }; p.fan = 0.85 * rec;
            p
        }
        "hand" => {
            let mut p = stand();
            p.rx = 0.08; p.legs[1][1] = [0.20, 0.56 + 0.06 * (a * 2.0).sin(), 0.40]; p.ear = 0.40; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.ear = -0.40; p.grump = 0.7;
            p
        }
        "loading" => {
            let mut p = stand();
            p.hp = -0.36; p.ear = 0.35 * (a * 2.0).sin(); p.fan = 0.25 * (a * 2.0).sin().abs();
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.24 * k; p.open = 0.95 * k; p.morph = 0.85 * k; p.fan = 0.75 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            p.grump = 1.0; p.fan = 1.0; p.ear = 0.55; p.open = 1.0; p.morph = 1.0;
            p.hp = -0.18; p.lift = 0.12 * (a * 4.0).sin().abs();
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.52; p.h[1] = 0.80 + 0.015 * a.sin(); p.ear = 0.2; p.blink = blink_at(t);
            p
        }
        "play" => {
            let mut p = fly();
            p.ry = 0.45 * a.sin(); p.eye = 2.0; p.blush = 0.8;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.20; p.c[1] = 0.28; p.h[1] = 0.50; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.20; p.c[1] = 0.28 + 0.014 * a.sin(); p.h[1] = 0.48 + 0.015 * a.sin(); p.hp = 0.22; p.eye = 1.0;
            p
        }
        "wake" => {
            // Iconic Toothless dragon wing-stretch + wide yawn!
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.p[1] = 0.34 + 0.12 * st; p.c[1] = 0.46 - 0.10 * st;
            p.fan = 1.0 * st; p.open = 0.90 * bump(0.14, 0.52, t);
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.24; p.h[1] = 0.66; p.hy = 0.42 * a.sin(); p.ear = 0.4; p.blink = blink_at(t);
            p
        }
        _ => stand(),
    };
    // Lock Night Fury tail root to pelvis so sit/lie/sleep/wake/corner never detach the tail.
    let mut out = res;
    let d_tail = [out.p[0] - out.tail[0][0], out.p[1] - out.tail[0][1], (out.p[2] - 0.10) - out.tail[0][2]];
    for pt in &mut out.tail { pt[0] += d_tail[0]; pt[1] += d_tail[1]; pt[2] += d_tail[2]; }
    out
}

// ============================================================================
// 20. SHIBA BONK — Proud Doge trot, long snout, donut roll & 3D WOODEN BAT "BONK!"
// ============================================================================
fn eval_shiba_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.34, -0.18];
        let c = [0.0, 0.46, 0.16];
        let h = [0.0, 0.78, 0.30];
        let legs = [
            [[-0.20, 0.40, 0.18], [-0.22, 0.08, 0.20]],
            [[ 0.20, 0.40, 0.18], [ 0.22, 0.08, 0.20]],
            [[-0.18, 0.30, -0.18], [-0.20, 0.08, -0.16]],
            [[ 0.18, 0.30, -0.18], [ 0.20, 0.08, -0.16]],
        ];
        base_pose(p, c, [0.27, 0.28], h, legs, [0.09; 4], zero_tail(p))
    };
    let trot = |spd: f32| {
        let mut p = stand();
        let s = (a * spd).sin();
        p.legs[0][1][2] = 0.20 + 0.18 * s; p.legs[3][1][2] = -0.16 + 0.18 * s;
        p.legs[1][1][2] = 0.20 - 0.18 * s; p.legs[2][1][2] = -0.16 - 0.18 * s;
        p.lift = 0.06 * s.abs(); p.rz = 0.08 * s;
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.016 * a.sin(); p.hr = 0.06 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => trot(1.0),
        "run" => {
            let mut p = trot(2.0);
            p.rx = 0.16; p.eye = 2.0; p.blush = 0.55;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.open = 0.55 * k;
            p.legs[0][1][2] = 0.36 * k + 0.20 * (1.0 - k); p.legs[1][1][2] = 0.36 * k + 0.20 * (1.0 - k);
            p
        }
        "left" => {
            // Left click: steps forward & boops LEFT Shiba paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.legs[0][1] = [-0.08 * k - 0.18 * (1.0 - k), 0.08 + 0.14 * bump(0.04, 0.30, t), 0.54 * k + 0.20 * (1.0 - k)];
            p.rx = 0.18 * k; p.hr = -0.14 * k;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "right" => {
            // Right click: lunges forward & taps wooden BONK bat + right paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.morph = 0.90 * k; p.fan = 0.85 * k;
            p.legs[1][1] = [0.10 * k + 0.20 * (1.0 - k), 0.22 * k + 0.08 * (1.0 - k), 0.52 * k + 0.20 * (1.0 - k)];
            p.rx = 0.20 * k; p.hr = 0.14 * k;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "both" => {
            // Middle click: HEAVY OVERHEAD MEGA-BONK SLAM directly onto the cursor tip!
            let mut p = stand();
            let wu = sm(0.04, 0.34, t) * (1.0 - sm(0.38, 0.54, t));
            let sl = sm(0.42, 0.58, t) * (1.0 - sm(0.80, 0.96, t));
            p.morph = 1.0; p.fan = -0.55 * wu + 1.15 * sl;
            p.legs[1][1] = [0.14, 0.54 + 0.16 * wu - 0.34 * sl, 0.24 + 0.30 * sl];
            p.lift = 0.18 * wu; p.rx = 0.22 * sl; p.hp = 0.20 * sl; p.grump = 0.7 * sl;
            shift_z(&mut p, 0.32 * sl);
            p
        }
        "double" => {
            // Double left-click: ICONIC 1-2 DOUBLE WOODEN BAT "BONK! BONK!" onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let sl = b1.max(b2);
            p.morph = 1.0; p.fan = -0.35 + 1.35 * sl;
            p.legs[1][1] = [0.14, 0.48 - 0.26 * sl, 0.26 + 0.28 * sl];
            p.lift = 0.10 * sl; p.rx = 0.20 * sl; p.hp = 0.16 * sl; p.grump = 0.5 * sl;
            shift_z(&mut p, 0.32 * sl);
            p
        }
        "double_right" => {
            // Double right-click: cheeky wooden bat twirl & tap onto cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.morph = 1.0; p.fan = 0.9 * (a * 2.0).sin(); p.legs[1][1] = [0.16, 0.38, 0.44];
            p.rx = 0.18 * k; p.hr = 0.18 * k; p.eye = 2.0;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "hold" => {
            // Holding mouse still: Doge crouched low holding wooden bat cocked back ready to BONK!
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.38; p.h[1] = 0.70;
            p.morph = 1.0; p.fan = -0.45; p.legs[1][1] = [0.24, 0.62, 0.22];
            p.rz = 0.06 * (a * 5.0).sin(); p.grump = 0.45;
            p
        }
        "drag" => {
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.legs[0][1][2] = 0.36; p.legs[1][1][2] = 0.36;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14;
            p
        }
        "file" => {
            // Dragging file: good-boy Shiba trotting proudly carrying document in snout!
            let mut p = trot(1.0);
            p.hp = -0.10; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "roll" => {
            let mut p = stand();
            p.rx = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 0.8;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rz = a; p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.26 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.20 * (a * 2.0).sin(); p.rz = 0.09 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 1.0;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.26 * (a * 2.0).cos(); p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = trot(2.0);
            p.ry = a; p.rz = 0.18; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.30 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.rx = 0.08; p.legs[1][1] = [0.20, 0.62 + 0.06 * (a * 2.0).sin(), 0.38]; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.grump = 0.7;
            p
        }
        "loading" => {
            let mut p = stand();
            p.hp = -0.36; p.legs[1][1][1] = 0.08 + 0.09 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.24 * k; p.open = 0.90 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            p.morph = 1.0; p.fan = 0.30 + 0.75 * (a * 5.0).sin().abs();
            p.legs[1][1] = [0.24, 0.56, 0.34];
            p.grump = 1.0; p.open = 0.95; p.hr = 0.22 * (a * 5.0).sin(); p.blush = 0.9;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.52; p.h[1] = 0.84 + 0.015 * a.sin(); p.blink = blink_at(t);
            p
        }
        "play" => {
            let mut p = stand();
            p.morph = 1.0; p.fan = -0.2 + 0.65 * (a * 2.0).sin().abs();
            p.legs[1][1] = [0.24, 0.56, 0.32];
            p.lift = 0.12 * (a * 2.0).sin().abs(); p.eye = 2.0; p.blush = 0.9;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.30; p.h[1] = 0.56; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.30 + 0.014 * a.sin(); p.h[1] = 0.54 + 0.015 * a.sin(); p.hp = 0.22; p.eye = 1.0;
            p
        }
        "wake" => {
            // Big doggie play-bow morning stretch + yawn!
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.p[1] = 0.34 + 0.12 * st; p.c[1] = 0.46 - 0.12 * st;
            p.legs[0][1][2] = 0.20 + 0.22 * st; p.legs[1][1][2] = 0.20 + 0.22 * st;
            p.open = 0.88 * bump(0.14, 0.52, t);
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.26; p.h[1] = 0.72; p.hy = 0.42 * a.sin(); p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 21. CHUBBY DUCK — Side-to-side duck waddle, bill QUACK peck & swim-floatie spin!
// ============================================================================
fn eval_duck_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.34, -0.06];
        let c = [0.0, 0.50, 0.04];
        let h = [0.0, 0.82, 0.08];
        let legs = [
            [[-0.24, 0.48, 0.06], [-0.30, 0.36, 0.12]],
            [[ 0.24, 0.48, 0.06], [ 0.30, 0.36, 0.12]],
            [[-0.16, 0.24, 0.00], [-0.18, 0.05, 0.06]],
            [[ 0.16, 0.24, 0.00], [ 0.18, 0.05, 0.06]],
        ];
        base_pose(p, c, [0.30, 0.28], h, legs, [0.08; 4], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.18 * w.sin();
        p.lift = 0.06 * w.sin().abs();
        p.legs[2][1][2] = 0.06 + 0.15 * w.sin();
        p.legs[3][1][2] = 0.06 - 0.15 * w.sin();
        p.fan = 0.35 + 0.35 * w.sin().abs();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.016 * a.sin(); p.hr = 0.06 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            let mut p = waddle(2.0);
            p.rx = 0.16; p.fan = 0.92; p.open = 0.45; p.eye = 2.0;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.fan = 1.0 * k; p.open = 0.85 * k;
            p.legs[2][1][2] = 0.22 * k; p.legs[3][1][2] = 0.22 * k;
            p
        }
        "left" => {
            // Left click: lunges forward & dips orange bill straight down to PECK the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.rx = 0.32 * k; p.hp = 0.30 * k; p.hy = -0.10 * k; p.open = 1.0 * k; p.fan = 0.85 * k;
            shift_z(&mut p, 0.36 * k);
            p
        }
        "right" => {
            // Right click: lunges forward & dips orange bill from right side to PECK the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.80, t);
            p.rx = 0.32 * k; p.hp = 0.30 * k; p.hy = 0.10 * k; p.open = 1.0 * k; p.fan = 0.85 * k;
            shift_z(&mut p, 0.36 * k);
            p
        }
        "both" => {
            // Middle click: big wing-flapping SPLASH-STOMP directly onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.26 * up; p.fan = 1.0 * up.max(slam); p.open = 1.0 * slam; p.morph = 0.85 * slam;
            p.rx = 0.28 * slam; p.hp = 0.26 * slam; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.34 * slam);
            p
        }
        "double" => {
            // Double left-click: crisp 1-2 DOUBLE QUACK-PECK directly on the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.rx = 0.30 * k; p.hp = 0.30 * k; p.open = 1.0 * k; p.fan = 0.90 * k; p.lift = 0.10 * k; p.eye = 2.0;
            shift_z(&mut p, 0.34 * k);
            p
        }
        "double_right" => {
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.morph = 0.90 * k; p.rx = 0.26 * k; p.ry = 0.24 * (b1 - b2); p.fan = 0.95 * k; p.open = 0.85 * k;
            shift_z(&mut p, 0.32 * k);
            p
        }
        "hold" => {
            let mut p = stand();
            p.p[1] = 0.26; p.h[1] = 0.74; p.rz = 0.08 * (a * 6.0).sin(); p.fan = 0.65;
            p
        }
        "drag" => {
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.fan = 0.90; p.open = 0.6;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.fan = 0.85;
            p
        }
        "file" => {
            // Dragging file: proudly waddling carrying paper in its orange bill!
            let mut p = waddle(1.0);
            p.open = 0.35; p.fan = 0.65; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Duckie Swim-Floatie Splash Spin!
            let mut p = stand();
            p.ry = a; p.morph = 1.0; p.lift = 0.10 + 0.02 * (a * 2.0).sin(); p.fan = 0.95; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "hroll" => {
            let mut p = stand();
            p.rz = a; p.morph = 0.85; p.lift = 0.10 + 0.02 * (a * 2.0).sin(); p.fan = 0.95; p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.fan = 1.0 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.20 * (a * 2.0).sin(); p.rz = 0.10 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.fan = 0.45 * (a * 2.0).sin().abs();
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.open = 0.55 * b; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.26 * (a * 2.0).cos(); p.fan = 1.0; p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = waddle(2.0);
            p.ry = a; p.fan = 1.0; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.30 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 }; p.open = 0.85 * rec; p.fan = 0.9 * rec;
            p
        }
        "hand" => {
            // Hovering link: leans eagerly forward flapping right wing toward link!
            let mut p = stand();
            p.rx = 0.12; p.fan = 0.85 + 0.15 * (a * 3.0).sin(); p.open = 0.35; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.44 * (a * 3.0).sin(); p.grump = 0.7;
            p
        }
        "loading" => {
            // System busy: floating in swim ring looking straight UP tapping webbed foot!
            let mut p = stand();
            p.hp = -0.36; p.morph = 0.95; p.legs[3][1][1] = 0.05 + 0.09 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.24 * k; p.open = 1.0 * k; p.fan = 0.90 * k;
            p
        }
        "rage" => {
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.fan = 1.0; p.open = 1.0; p.grump = 1.0; p.hr = 0.22 * sh; p.lift = 0.12 * sh.abs(); p.blush = 1.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.26; p.h[1] = 0.76 + 0.015 * a.sin(); p.morph = 0.85; p.blink = blink_at(t);
            p
        }
        "play" => {
            let mut p = stand();
            let b = (a * 2.0).sin().abs();
            p.morph = 1.0; p.lift = 0.16 * b; p.fan = 0.95 * b; p.open = 0.65 * b; p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.24; p.h[1] = 0.66; p.morph = 0.95; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.24; p.h[1] = 0.64 + 0.015 * a.sin(); p.morph = 1.0; p.hp = 0.20; p.eye = 1.0;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.fan = 1.0 * st; p.open = 0.90 * bump(0.14, 0.52, t); p.lift = 0.12 * st;
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.74; p.hy = 0.42 * a.sin(); p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}
