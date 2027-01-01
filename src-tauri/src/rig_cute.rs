//! Dedicated 32-clip per-species animation evaluators for cute/aquatic species 29..=31:
//! 29 = Shark Pup, 30 = Chiikawa, 31 = Jellyfish.
//! Every looped clip uses integer frequencies for seamless loops, every click contacts CONTACT_Z,
//! and every roll/hroll performs a continuous 360-degree species-specific trick.

use crate::rig::{Pose3D, CONTACT_Z};
use std::f32::consts::TAU;

fn sm(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn bump(a: f32, b: f32, t: f32) -> f32 {
    let m = (a + b) * 0.5;
    sm(a, m, t) * (1.0 - sm(m, b, t))
}
fn pulse(a: f32, b: f32, t: f32) -> f32 {
    let e = (b - a) * 0.30;
    sm(a, a + e, t) * (1.0 - sm(b - e, b, t))
}
fn blink_at(t: f32) -> f32 { bump(0.68, 0.80, t) }
fn zero_tail(p: [f32; 3]) -> [[f32; 3]; 7] { [p; 7] }

fn shift_z(p: &mut Pose3D, dz: f32) {
    p.p[2] += dz;
    p.c[2] += dz;
    p.h[2] += dz;
    for l in &mut p.legs {
        l[0][2] += dz;
        l[1][2] += dz;
    }
    for pt in &mut p.tail {
        pt[2] += dz;
    }
}

fn base_pose(
    p: [f32; 3], c: [f32; 3], r: [f32; 2], h: [f32; 3],
    legs: [[[f32; 3]; 2]; 4], rl: [f32; 4], tail: [[f32; 3]; 7],
) -> Pose3D {
    Pose3D {
        p, c, r, h, hy: 0.0, hp: 0.0, hr: 0.0, legs, rl, tail,
        grump: 0.0, blink: 0.0, eye: 0.0, open: 0.0, blush: 0.0, ear: 0.0,
        rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.44, lift: 0.0, shadow: 1.0, morph: 0.0, fan: 0.0,
    }
}

pub fn eval_cute_skin_clip(sk_i: i32, name: &str, t: f32) -> Option<Pose3D> {
    let t = t.clamp(0.0, 1.0);
    Some(match sk_i {
        29 => eval_sharkpup_clip(name, t),
        30 => eval_chiikawa_clip(name, t),
        31 => eval_jellyfish_clip(name, t),
        _ => return None,
    })
}

// ============================================================================
// 29. WESLEY — Official WilliamEst Warm-Shark-Hugging-Puppy Egg Plushie!
// ============================================================================
fn eval_sharkpup_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        // Unified egg centered at h.y = 0.56 (spanned 0.085..1.035), dainty tilted oval paws on lower-mid belly!
        let p = [0.0, 0.34, -0.02];
        let c = [0.0, 0.54, 0.00];
        let h = [0.0, 0.56, 0.00];
        let legs = [
            [[-0.165, 0.34, 0.29], [-0.145, 0.27, 0.33]],
            [[ 0.165, 0.34, 0.29], [ 0.145, 0.27, 0.33]],
            [[-0.115, 0.12, 0.00], [-0.115, 0.04, 0.03]],
            [[ 0.115, 0.12, 0.00], [ 0.115, 0.04, 0.03]],
        ];
        base_pose(p, c, [0.38, 0.36], h, legs, [0.052, 0.052, 0.076, 0.076], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.13 * w.sin();
        p.lift = 0.07 * w.sin().abs();
        p.fan = 0.25 + 0.35 * w.sin().abs();
        p.legs[2][1][2] = 0.04 + 0.13 * w.sin();
        p.legs[3][1][2] = 0.04 - 0.13 * w.sin();
        p.legs[2][1][1] = 0.05 + 0.06 * w.sin().max(0.0);
        p.legs[3][1][1] = 0.05 + 0.06 * (-w.sin()).max(0.0);
        p.legs[0][1][1] = 0.27 + 0.04 * w.sin();
        p.legs[1][1][1] = 0.27 - 0.04 * w.sin();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let br = a.sin();
            p.h[1] += 0.016 * br; p.c[1] += 0.010 * br;
            p.hr = 0.07 * a.sin(); p.fan = 0.08 * (a * 2.0).sin().abs();
            p.blink = blink_at(t);
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            // Buoyant shark-hoodie torpedo hop-dash with floppy ears streaming!
            let mut p = waddle(2.0);
            p.rx = 0.22; p.lift = 0.09 + 0.05 * (a * 2.0).sin().abs(); p.fan = 0.72;
            p
        }
        "skid" => {
            // Hard brake: heels dig in, floppy ears fly forward, blep widens!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.32 * k; p.fan = 0.95 * k; p.open = 0.70 * k;
            p.legs[2][1][2] = 0.22 * k; p.legs[3][1][2] = 0.22 * k;
            p
        }
        "left" => {
            // Left click: lunges forward & boops the pointer tip with stubby tan paw + left floppy ear!
            let mut p = stand();
            let k = pulse(0.08, 0.84, t);
            p.ear = -0.95 * k; p.rx = 0.24 * k; p.hp = 0.24 * k; p.hr = -0.14 * k;
            p.legs[0][1] = [-0.14, 0.34, 0.44 + 0.10 * k];
            shift_z(&mut p, 0.44 * k);
            p
        }
        "right" => {
            // Right click: lunges forward & slaps right floppy puppy ear + stubby paw onto the pointer tip!
            let mut p = stand();
            let k = pulse(0.08, 0.84, t);
            p.ear = 0.95 * k; p.rx = 0.24 * k; p.hp = 0.22 * k; p.hr = 0.14 * k; p.open = 0.65 * k;
            p.legs[1][1] = [0.14, 0.34, 0.44 + 0.10 * k];
            shift_z(&mut p, 0.44 * k);
            p
        }
        "both" => {
            // Middle click: big happy SHARK-HOOD CHOMP pounce right onto the pointer tip!
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.lift = 0.16 * bump(0.06, 0.56, t); p.rx = 0.32 * k; p.hp = 0.28 * k; p.fan = 0.85 * k; p.open = 0.90 * k;
            p.legs[0][1] = [-0.14, 0.34, 0.46]; p.legs[1][1] = [0.14, 0.34, 0.46];
            shift_z(&mut p, 0.44 * k);
            p
        }
        "double" => {
            // Double click: 1-2 left-right floppy-ear & stubby-paw bap directly onto the pointer tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.ear = 0.95 * (b2 - b1); p.rx = 0.24 * k; p.hp = 0.22 * k; p.eye = if k > 0.25 { 2.0 } else { 0.0 };
            p.legs[0][1] = [-0.14, 0.38 - 0.06 * b1, 0.34 + 0.18 * b1];
            p.legs[1][1] = [ 0.14, 0.38 - 0.06 * b2, 0.34 + 0.18 * b2];
            shift_z(&mut p, 0.42 * k);
            p
        }
        "double_right" => {
            // Double right-click: 1-2 playful shark-chomp boops onto the pointer tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.rx = 0.28 * k; p.hp = 0.26 * k; p.open = 0.85 * k; p.fan = 0.80 * k;
            p.legs[1][1] = [0.14, 0.34, 0.44 + 0.10 * k];
            shift_z(&mut p, 0.44 * k);
            p
        }
        "hold" => {
            // Holding mouse still: crouches like a baby shark stalking prey, ears perked!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.48; p.h[1] = 0.50; p.rx = 0.16;
            p.rz = 0.06 * (a * 4.0).sin(); p.fan = 0.40;
            p
        }
        "drag" => {
            // Left-drag: leans back gripping toy with both dainty paws & maroon boots braced!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.20 - 0.06 * tug; p.legs[0][1] = [-0.14, 0.34, 0.42]; p.legs[1][1] = [0.14, 0.34, 0.42];
            p.fan = 0.45;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.fan = 0.50;
            p
        }
        "file" => {
            // Dragging file: proudly hugging the document to its white shark belly!
            let mut p = waddle(1.0);
            p.legs[0][1] = [-0.14, 0.34, 0.42]; p.legs[1][1] = [0.14, 0.34, 0.42];
            p.eye = 2.0; p.blush = 0.85;
            p
        }
        "roll" => {
            // Vertical scroll: continuous 360° Wesley Shark-Egg Torpedo Somersault!
            let mut p = stand();
            p.rx = a; p.piv = 0.56; p.fan = 0.85; p.eye = 2.0;
            p.lift = 0.08 + 0.02 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hroll" => {
            // Horizontal scroll: continuous 360° Sideways Wesley Shark Barrel Roll!
            let mut p = stand();
            p.rz = a; p.piv = 0.56; p.fan = 0.90; p.eye = 2.0;
            p.lift = 0.08 + 0.02 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.86, t);
            p.lift = 0.22 * k; p.fan = 1.0 * k; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.16 * (a * 2.0).sin(); p.fan = 0.35 * (a * 2.0).sin().abs();
            p.eye = 2.0; p.blush = 1.0; p.open = 0.45;
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.32 * b - 0.08; p.fan = 0.45 * b; p.eye = 2.0; p.blush = 0.8;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.26 * (a * 2.0).sin(); p.hr = 0.22 * (a * 2.0).cos(); p.fan = 0.70; p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = waddle(2.0);
            p.ry = a; p.fan = 0.85; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.16, 0.86, t);
            p.rx = -0.32 * rec; p.fan = 0.90 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.legs[1][1] = [0.18, 0.42 + 0.05 * (a * 2.0).sin(), 0.40];
            p.hr = -0.10; p.fan = 0.30;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.42 * (a * 3.0).sin(); p.grump = 0.9;
            p
        }
        "loading" => {
            let mut p = stand();
            p.hp = -0.34; p.legs[3][1][1] = 0.05 + 0.08 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.hp = -0.24 * k; p.open = 0.95 * k; p.fan = 0.75 * k; p.blush = 0.8;
            p
        }
        "rage" => {
            // Spam clicks: fierce baby shark chomp bounce!
            let mut p = stand();
            let b = (a * 4.0).sin().abs();
            p.grump = 1.0; p.open = 0.85; p.fan = 0.95; p.lift = 0.14 * b; p.rx = 0.20 * b;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.48; p.h[1] = 0.51 + 0.012 * a.sin();
            p.legs[2][1] = [-0.13, 0.05, 0.16]; p.legs[3][1] = [0.13, 0.05, 0.16];
            p.blink = blink_at(t);
            p
        }
        "play" => {
            // Autonomous idle play: cute floppy-ear peekaboo & bouncy shark-fin wiggle!
            let mut p = stand();
            let sw = (a * 2.0).sin();
            p.rz = 0.18 * sw; p.ear = 0.85 * sw; p.fan = 0.65 + 0.30 * sw.abs();
            p.lift = 0.10 * sw.abs(); p.eye = 2.0; p.blush = 0.95; p.open = 0.5;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.44; p.h[1] = 0.48; p.rx = 0.16; p.blink = 0.6 + 0.3 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.44 + 0.012 * a.sin(); p.h[1] = 0.47 + 0.012 * a.sin();
            p.rx = 0.18; p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.lift = 0.10 * st; p.fan = 1.0 * st; p.open = 0.85 * bump(0.14, 0.52, t);
            p.eye = if st > 0.25 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.52; p.hy = 0.40 * a.sin(); p.fan = 0.35; p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 30. CHIIKAWA — Official squat 1:1 daifuku mochi, brave pink Sasumata, watery tears & star roll!
// ============================================================================
fn eval_chiikawa_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        // Canonical Nagano Chiikawa silhouette: big round balloon head + narrower pear tummy + tiny slim nub limbs!
        let p = [0.0, 0.28, -0.02];
        let c = [0.0, 0.43, 0.01];
        let h = [0.0, 0.59, 0.03];
        let legs = [
            [[-0.30, 0.35, 0.06], [-0.37, 0.23, 0.14]],
            [[ 0.30, 0.35, 0.06], [ 0.37, 0.23, 0.14]],
            [[-0.14, 0.13, 0.00], [-0.14, 0.035, 0.03]],
            [[ 0.14, 0.13, 0.00], [ 0.14, 0.035, 0.03]],
        ];
        base_pose(p, c, [0.33, 0.32], h, legs, [0.052, 0.052, 0.058, 0.058], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.14 * w.sin();
        p.lift = 0.070 * w.sin().abs();
        p.legs[2][1][2] = 0.04 + 0.13 * w.sin();
        p.legs[3][1][2] = 0.04 - 0.13 * w.sin();
        p.legs[2][1][1] = 0.04 + 0.05 * w.sin().max(0.0);
        p.legs[3][1][1] = 0.04 + 0.05 * (-w.sin()).max(0.0);
        p.legs[0][1][1] = 0.27 + 0.07 * w.sin();
        p.legs[1][1][1] = 0.27 - 0.07 * w.sin();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let br = a.sin();
            p.h[1] += 0.014 * br; p.c[1] += 0.009 * br;
            p.hr = 0.06 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            // Iconic tiny-arms-pumping squat Chiikawa sprint!
            let mut p = waddle(2.0);
            p.rx = 0.16; p.legs[0][1][1] = 0.38 + 0.08 * (a * 2.0).sin(); p.legs[1][1][1] = 0.38 - 0.08 * (a * 2.0).sin();
            p.blush = 0.85;
            p
        }
        "skid" => {
            // Startled brake with watery shimmering eyes!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.28 * k; p.fan = 0.90 * k; p.open = 0.75 * k;
            p.legs[0][1] = [-0.38, 0.44, 0.22]; p.legs[1][1] = [0.38, 0.44, 0.22];
            p
        }
        "left" => {
            // Left click: brave stubby-armed mochi pat right onto the pointer tip!
            let mut p = stand();
            let k = pulse(0.08, 0.84, t);
            p.rx = 0.22 * k; p.hp = 0.18 * k; p.blush = 0.85 * k;
            p.legs[0][1] = [-0.22, 0.22, 0.34 + 0.10 * k];
            p.legs[1][1] = [ 0.32, 0.34, 0.18];
            shift_z(&mut p, 0.46 * k);
            p
        }
        "right" => {
            // Right click: swings the 3D pink Sasumata forward to poke right onto the pointer tip ("YAA!")!
            let mut p = stand();
            let k = pulse(0.08, 0.84, t);
            p.morph = 1.0; p.ear = 0.72 * k; p.rx = 0.18 * k; p.hp = 0.14 * k; p.open = 0.80 * k; p.grump = 0.55 * k;
            p.legs[1][1] = [0.24, 0.26, 0.34 + 0.10 * k];
            shift_z(&mut p, 0.36 * k);
            p
        }
        "both" => {
            // Middle click: heroic two-handed pink Sasumata jump-strike onto the pointer tip!
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.morph = 1.0; p.ear = 0.80 * k; p.lift = 0.16 * bump(0.06, 0.56, t);
            p.rx = 0.22 * k; p.open = 0.95 * k; p.blush = 0.9;
            p.legs[0][1] = [-0.22, 0.24, 0.36]; p.legs[1][1] = [0.22, 0.24, 0.36];
            shift_z(&mut p, 0.40 * k);
            p
        }
        "double" => {
            // Double click: 1-2 joyful stubby mochi pat-pat onto the pointer tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.rx = 0.20 * k; p.eye = if k > 0.25 { 2.0 } else { 0.0 }; p.blush = 1.0;
            p.legs[0][1] = [-0.22, 0.26 - 0.06 * b1, 0.22 + 0.22 * b1];
            p.legs[1][1] = [ 0.22, 0.26 - 0.06 * b2, 0.22 + 0.22 * b2];
            shift_z(&mut p, 0.44 * k);
            p
        }
        "double_right" => {
            // Double right-click: 1-2 rapid brave Sasumata jabs directly onto the pointer tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.morph = 1.0; p.ear = 0.78 * k; p.rx = 0.18 * k; p.open = 0.85 * k;
            p.legs[1][1] = [0.24, 0.26, 0.34 + 0.10 * k];
            shift_z(&mut p, 0.38 * k);
            p
        }
        "hold" => {
            // Holding mouse still: nervously clutching pink Sasumata, trembling slightly!
            let mut p = stand();
            p.morph = 1.0; p.rz = 0.05 * (a * 6.0).sin(); p.fan = 0.55;
            p.legs[1][1] = [0.28, 0.34, 0.24];
            p
        }
        "drag" => {
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.20 - 0.06 * tug; p.legs[0][1] = [-0.20, 0.32, 0.40]; p.legs[1][1] = [0.20, 0.32, 0.40];
            p.blush = 0.8;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.morph = 1.0; p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14;
            p
        }
        "file" => {
            // Dragging file: carrying document cheerfully in both stubby white arms!
            let mut p = waddle(1.0);
            p.legs[0][1] = [-0.20, 0.34, 0.38]; p.legs[1][1] = [0.20, 0.34, 0.38];
            p.eye = 2.0; p.blush = 0.95;
            p
        }
        "roll" => {
            // Vertical scroll: continuous 360° White Daifuku Star Tumble!
            let mut p = stand();
            p.rx = a; p.piv = 0.44; p.eye = 2.0; p.blush = 0.9;
            p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hroll" => {
            // Horizontal scroll: continuous 360° Pink Sasumata Baton Spin!
            let mut p = stand();
            p.ry = a; p.morph = 1.0; p.eye = 2.0; p.blush = 0.9;
            p.lift = 0.14 + 0.02 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.86, t);
            p.lift = 0.24 * k; p.legs[0][1][1] = 0.44; p.legs[1][1][1] = 0.44;
            p.eye = 2.0; p.blush = 1.0;
            p
        }
        "purr" => {
            let mut p = stand();
            p.hr = 0.16 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 1.0;
            p.legs[0][1] = [-0.34, 0.36 + 0.04 * (a * 2.0).sin(), 0.20];
            p.legs[1][1] = [ 0.34, 0.36 - 0.04 * (a * 2.0).sin(), 0.20];
            p
        }
        "nod" => {
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "dizzy" => {
            // Panicked teary dizzy wobble!
            let mut p = stand();
            p.rz = 0.22 * (a * 2.0).sin(); p.hr = 0.18 * (a * 2.0).cos(); p.fan = 1.0; p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = waddle(2.0);
            p.ry = a; p.morph = 1.0; p.blush = 0.9;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.16, 0.86, t);
            p.rx = -0.26 * rec; p.fan = 1.0 * rec; p.open = 0.80 * rec;
            p.eye = if rec > 0.25 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.legs[1][1] = [0.30, 0.44 + 0.05 * (a * 2.0).sin(), 0.30];
            p.hr = -0.10; p.blush = 0.85;
            p
        }
        "no" => {
            let mut p = stand();
            p.hy = 0.42 * (a * 3.0).sin(); p.fan = 0.80; p.grump = 0.6;
            p
        }
        "loading" => {
            let mut p = stand();
            p.hp = -0.32; p.legs[3][1][1] = 0.04 + 0.07 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            // Iconic cute "WAH!" squeak with tiny arms raised!
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.hp = -0.20 * k; p.open = 0.95 * k; p.blush = 1.0;
            p.legs[0][1][1] = 0.25 + 0.22 * k; p.legs[1][1][1] = 0.25 + 0.22 * k;
            p
        }
        "rage" => {
            // Brave teary-eyed Sasumata battle cry ("YAA!!")!
            let mut p = stand();
            let fl = (a * 4.0).sin().abs();
            p.morph = 1.0; p.fan = 1.0; p.grump = 0.85; p.open = 0.90;
            p.ear = 0.60 * fl; p.lift = 0.14 * fl; p.rz = 0.12 * (a * 4.0).sin();
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.20; p.c[1] = 0.34; p.h[1] = 0.48 + 0.012 * a.sin();
            p.legs[2][1] = [-0.18, 0.05, 0.18]; p.legs[3][1] = [0.18, 0.05, 0.18];
            p.blink = blink_at(t);
            p
        }
        "play" => {
            // Autonomous idle play: joyful Chiikawa Pajama-Party dance with pink Sasumata!
            let mut p = stand();
            let sw = (a * 2.0).sin();
            p.morph = 1.0; p.rz = 0.18 * sw; p.lift = 0.10 * sw.abs();
            p.legs[0][1] = [-0.34, 0.38 + 0.08 * sw, 0.20];
            p.legs[1][1] = [ 0.34, 0.38 - 0.08 * sw, 0.20];
            p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.18; p.c[1] = 0.30; p.h[1] = 0.42; p.rx = 0.18; p.blink = 0.6 + 0.3 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.18; p.c[1] = 0.30 + 0.012 * a.sin(); p.h[1] = 0.41 + 0.012 * a.sin();
            p.rx = 0.20; p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.lift = 0.10 * st; p.open = 0.85 * bump(0.14, 0.52, t);
            p.legs[0][1][1] = 0.25 + 0.22 * st; p.legs[1][1][1] = 0.25 + 0.22 * st;
            p.eye = if st > 0.25 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.20; p.h[1] = 0.48; p.morph = 1.0; p.hy = 0.40 * a.sin(); p.blink = blink_at(t);
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 31. JELLYFISH — Weightless glowing pastel bell, 6 silky Bezier tentacles & bioluminescent zaps!
// ============================================================================
fn eval_jellyfish_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let float_base = || {
        // Elevated translucent umbrella bell with long cascading frilly silk oral arms underneath!
        let p = [0.0, 0.56, -0.02];
        let c = [0.0, 0.74, 0.00];
        let h = [0.0, 0.88, 0.02];
        // Virtual front-ribbon reach guides (legs[0][1] = left front ribbon tip, legs[1][1] = right front ribbon tip)
        let legs = [
            [[-0.14, 0.64, 0.10], [-0.14, 0.20, 0.14]],
            [[ 0.14, 0.64, 0.10], [ 0.14, 0.20, 0.14]],
            [[-0.14, 0.58, -0.12], [-0.14, 0.18, -0.16]],
            [[ 0.14, 0.58, -0.12], [ 0.14, 0.18, -0.16]],
        ];
        let mut pose = base_pose(p, c, [0.34, 0.34], h, legs, [0.04; 4], zero_tail(p));
        pose.lift = 0.04;
        pose.shadow = 0.70;
        pose
    };
    // Realistic asymmetric jellyfish bell pulse: fast 28% coronal contraction -> slow 72% elastic glide recovery!
    let jelly_squeeze = |u: f32| {
        let ph = u.rem_euclid(1.0);
        if ph < 0.28 {
            let s = ph / 0.28;
            s * s * (3.0 - 2.0 * s)
        } else {
            let r = (ph - 0.28) / 0.72;
            1.0 - r * r * (3.0 - 2.0 * r)
        }
    };
    let jelly_glide_lift = |u: f32| {
        // Vertical buoyancy lags slightly behind contraction: gentle thrust rise after squeeze, serene drift down!
        let ph = (u - 0.14).rem_euclid(1.0);
        if ph < 0.36 {
            let s = ph / 0.36;
            s * s * (3.0 - 2.0 * s)
        } else {
            let r = (ph - 0.36) / 0.64;
            1.0 - r * r * (3.0 - 2.0 * r)
        }
    };
    let swim = |spd: f32| {
        let mut p = float_base();
        let u = t * spd;
        let sqz = jelly_squeeze(u);
        let gl = jelly_glide_lift(u);
        p.fan = sqz * 0.85;
        p.lift = 0.03 + 0.095 * gl;
        // Dome leads forward smoothly into swimming direction; slight surge pitch on contraction, glide level on recovery!
        p.rx = 0.24 + 0.10 * sqz;
        p.rz = 0.035 * (a * spd).sin();
        p
    };
    match name {
        "idle" => {
            // Serene hovering jellyfish: slow asymmetric bell pulse balancing buoyancy, calm vertical drape!
            let mut p = float_base();
            let sqz = jelly_squeeze(t);
            let gl = jelly_glide_lift(t);
            p.fan = sqz * 0.48;
            p.lift = 0.03 + 0.055 * gl;
            p.rz = 0.025 * a.sin();
            p.blink = blink_at(t);
            p
        }
        "walk" => swim(1.0),
        "run" => {
            // Jet-propelled deep-sea glide: stronger forward bell pitch + crisp asymmetric propulsion pulses!
            let mut p = swim(2.0);
            p.rx = 0.44 + 0.12 * jelly_squeeze(t * 2.0);
            p.morph = 0.45;
            p
        }
        "skid" => {
            // Flare bell wide like a parachute to brake mid-water!
            let mut p = float_base();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.34 * k; p.fan = 1.0 * k; p.morph = 0.65 * k;
            p
        }
        "left" => {
            // Left click: dips bell & whips front-left glowing tentacle right onto the pointer tip!
            let mut p = float_base();
            let k = pulse(0.08, 0.84, t);
            p.rx = 0.26 * k; p.hr = -0.14 * k; p.morph = 0.90 * k; p.fan = 0.65 * k;
            p.legs[0][1] = [-0.08, 0.22, CONTACT_Z - 0.14];
            shift_z(&mut p, 0.38 * k);
            p
        }
        "right" => {
            // Right click: dips bell & whips front-right glowing tentacle right onto the pointer tip!
            let mut p = float_base();
            let k = pulse(0.08, 0.84, t);
            p.rx = 0.26 * k; p.hr = 0.14 * k; p.morph = 0.90 * k; p.fan = -0.55 * k;
            p.legs[1][1] = [0.08, 0.22, CONTACT_Z - 0.14];
            shift_z(&mut p, 0.38 * k);
            p
        }
        "both" => {
            // Middle click: twin glowing tentacle + bioluminescent bell boop onto the pointer tip!
            let mut p = float_base();
            let k = pulse(0.08, 0.86, t);
            p.lift = 0.14 + 0.14 * bump(0.06, 0.56, t);
            p.rx = 0.32 * k; p.morph = 1.0 * k; p.fan = 0.95 * k;
            p.legs[0][1] = [-0.06, 0.22, CONTACT_Z]; p.legs[1][1] = [0.06, 0.22, CONTACT_Z];
            shift_z(&mut p, 0.28 * k);
            p
        }
        "double" => {
            // Double click: 1-2 alternating left-right bioluminescent tentacle taps onto the pointer tip!
            let mut p = float_base();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.rx = 0.26 * k; p.morph = 1.0 * k; p.eye = if k > 0.25 { 2.0 } else { 0.0 };
            p.legs[0][1] = [-0.06, 0.24, 0.16 + (CONTACT_Z - 0.16) * b1];
            p.legs[1][1] = [ 0.06, 0.24, 0.16 + (CONTACT_Z - 0.16) * b2];
            shift_z(&mut p, 0.26 * k);
            p
        }
        "double_right" => {
            // Double right-click: twin electric-pink pulse zaps directly onto the pointer tip!
            let mut p = float_base();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.rx = 0.28 * k; p.morph = 1.0 * k; p.fan = 0.85 * k;
            p.legs[1][1] = [0.04, 0.22, CONTACT_Z];
            shift_z(&mut p, 0.28 * k);
            p
        }
        "hold" => {
            // Holding mouse still: charging up glowing bioluminescence pulsing softly!
            let mut p = float_base();
            p.morph = 0.55 + 0.45 * (a * 3.0).sin().abs();
            p.fan = 0.45 * (a * 3.0).sin();
            p
        }
        "drag" => {
            let mut p = float_base();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.fan = 0.50; p.morph = 0.50;
            p
        }
        "right_drag" => {
            let mut p = float_base();
            p.rz = 0.22 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.morph = 0.50;
            p
        }
        "file" => {
            // Dragging file: floating serenely carrying the document with front ribbons!
            let mut p = swim(1.0);
            p.eye = 2.0; p.blush = 0.9; p.morph = 0.45;
            p
        }
        "roll" => {
            // Vertical scroll: continuous 360° Bioluminescent Somersault Dive!
            let mut p = float_base();
            p.rx = a; p.piv = 0.58; p.fan = 0.75; p.morph = 0.85; p.eye = 2.0;
            p.lift = 0.04 + 0.02 * (a * 2.0).sin(); p.shadow = 0.56;
            p
        }
        "hroll" => {
            // Horizontal scroll: continuous 360° Sideways Moon-Jelly Barrel Roll!
            let mut p = float_base();
            p.rz = a; p.piv = 0.58; p.fan = 0.65; p.morph = 0.80; p.eye = 2.0;
            p.lift = 0.04 + 0.02 * (a * 2.0).sin(); p.shadow = 0.56;
            p
        }
        "hop" => {
            let mut p = float_base();
            let k = bump(0.08, 0.86, t);
            p.lift = 0.04 + 0.18 * k; p.fan = 0.95 * k; p.morph = 0.85 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = float_base();
            p.hr = 0.18 * (a * 2.0).sin(); p.lift = 0.12 + 0.04 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.morph = 0.65;
            p
        }
        "nod" => {
            let mut p = float_base();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.fan = 0.45 * b; p.eye = 2.0; p.blush = 0.9;
            p
        }
        "dizzy" => {
            let mut p = float_base();
            p.rz = 0.28 * (a * 2.0).sin(); p.hr = 0.22 * (a * 2.0).cos(); p.eye = 3.0; p.fan = 0.70;
            p
        }
        "chase" => {
            let mut p = swim(2.0);
            p.ry = a; p.morph = 0.85; p.eye = 2.0;
            p
        }
        "bump" => {
            let mut p = float_base();
            let rec = pulse(0.16, 0.86, t);
            p.rx = -0.30 * rec; p.fan = 1.0 * rec; p.eye = if rec > 0.25 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = float_base();
            p.legs[1][1] = [0.22, 0.42 + 0.06 * (a * 2.0).sin(), 0.56];
            p.hr = -0.10; p.morph = 0.50;
            p
        }
        "no" => {
            let mut p = float_base();
            p.hy = 0.42 * (a * 3.0).sin(); p.grump = 0.85;
            p
        }
        "loading" => {
            let mut p = float_base();
            p.hp = -0.30; p.fan = 0.50 * (a * 2.0).sin(); p.morph = 0.40 + 0.40 * (a * 2.0).sin().abs();
            p
        }
        "meow" => {
            let mut p = float_base();
            let k = pulse(0.08, 0.86, t);
            p.open = 0.90 * k; p.fan = 0.80 * k; p.morph = 0.90 * k; p.blush = 0.9;
            p
        }
        "rage" => {
            // Super-charged neon bioluminescent electric static burst ("ZAP!!")!
            let mut p = float_base();
            let fl = (a * 4.0).sin().abs();
            p.morph = 1.0; p.grump = 1.0; p.fan = 0.95 * fl; p.lift = 0.14 + 0.10 * fl;
            p.rz = 0.14 * (a * 4.0).sin();
            p
        }
        "sit" => {
            let mut p = float_base();
            p.lift = 0.04 + 0.025 * a.sin(); p.fan = 0.18 * a.sin(); p.blink = blink_at(t);
            p
        }
        "play" => {
            // Autonomous idle play: graceful luminescent underwater waltz!
            let mut p = float_base();
            let sw = (a * 2.0).sin();
            p.rz = 0.22 * sw; p.lift = 0.14 + 0.06 * sw.abs(); p.fan = 0.65 * sw;
            p.morph = 0.75; p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = float_base();
            p.lift = 0.02; p.fan = -0.35; p.blink = 0.6 + 0.3 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = float_base();
            p.lift = 0.04 + 0.025 * a.sin(); p.fan = -0.25 + 0.10 * a.sin();
            p.eye = 1.0; p.blink = 1.0; p.morph = 0.35;
            p
        }
        "wake" => {
            let mut p = float_base();
            let st = pulse(0.08, 0.58, t);
            p.lift = 0.08 + 0.18 * st; p.fan = 1.0 * st; p.morph = 0.90 * st; p.open = 0.75 * bump(0.14, 0.52, t);
            p.eye = if st > 0.25 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            let mut p = float_base();
            p.hy = 0.42 * a.sin(); p.fan = 0.30 * a.sin(); p.morph = 0.45; p.blink = blink_at(t);
            p
        }
        _ => float_base(),
    }
}
