//! 3D poses for Black Cat & Orange Cat (ported from tools/bake/poses.js) + smooth state blender.
use std::f32::consts::{PI, TAU};

pub const F: f32 = 320.0;
pub const AX: f32 = 160.0;
pub const AY: f32 = 262.0;
pub const HALF: f32 = 1.48;
pub const PX: f32 = F / (2.0 * HALF);
pub const TILT: f32 = 0.30;
pub const CONTACT_Z: f32 = 0.84;
pub const REACH_X: f32 = CONTACT_Z * PX;
pub const REACH_Y: f32 = CONTACT_Z * 0.2955202 * PX; // sin(0.30)

#[derive(Clone, Copy)]
pub struct Pose3D {
    pub p: [f32; 3],
    pub c: [f32; 3],
    pub r: [f32; 2],
    pub h: [f32; 3],
    pub hy: f32,
    pub hp: f32,
    pub hr: f32,
    pub legs: [[[f32; 3]; 2]; 4],
    pub rl: [f32; 4],
    pub tail: [[f32; 3]; 7],
    pub grump: f32,
    pub blink: f32,
    pub eye: f32,
    pub open: f32,
    pub blush: f32,
    pub ear: f32,
    pub rx: f32,
    pub ry: f32,
    pub rz: f32,
    pub piv: f32,
    pub lift: f32,
    pub shadow: f32,
    pub morph: f32,
    pub fan: f32,
}

#[derive(Clone, Copy)]
pub struct ClipSpec {
    pub ms: u64,
    pub looped: bool,
    pub fx: &'static str,
}

pub fn clip_spec(name: &str) -> ClipSpec {
    match name {
        "idle" => ClipSpec { ms: 3200, looped: true, fx: "idle" },
        "walk" => ClipSpec { ms: 640, looped: true, fx: "walk" },
        "run" => ClipSpec { ms: 380, looped: true, fx: "run" },
        "sit" => ClipSpec { ms: 3400, looped: true, fx: "sit" },
        "loading" => ClipSpec { ms: 1800, looped: true, fx: "loading" },
        "lie" => ClipSpec { ms: 900, looped: false, fx: "" },
        "sleep" => ClipSpec { ms: 3600, looped: true, fx: "sleep" },
        "wake" => ClipSpec { ms: 1300, looped: false, fx: "wake" },
        "left" | "right" => ClipSpec { ms: 340, looped: false, fx: "tap" },
        "double_right" => ClipSpec { ms: 460, looped: false, fx: "r2" },
        "both" => ClipSpec { ms: 460, looped: false, fx: "impact" },
        "double" => ClipSpec { ms: 480, looped: false, fx: "impact" },
        "hold" => ClipSpec { ms: 700, looped: true, fx: "hold" },
        "file" => ClipSpec { ms: 620, looped: true, fx: "file" },
        "drag" => ClipSpec { ms: 620, looped: true, fx: "yarn" },
        "right_drag" => ClipSpec { ms: 620, looped: true, fx: "rdrag" },
        "roll" => ClipSpec { ms: 560, looped: true, fx: "roll" },
        "hroll" => ClipSpec { ms: 520, looped: true, fx: "hroll" },
        "meow" => ClipSpec { ms: 900, looped: false, fx: "meow" },
        "purr" => ClipSpec { ms: 1100, looped: true, fx: "purr" },
        "nod" => ClipSpec { ms: 720, looped: true, fx: "nod" },
        "dizzy" => ClipSpec { ms: 2600, looped: false, fx: "dizzy" },
        "hop" => ClipSpec { ms: 420, looped: false, fx: "hop" },
        "rage" => ClipSpec { ms: 1100, looped: false, fx: "rage" },
        "chase" => ClipSpec { ms: 760, looped: true, fx: "chase" },
        "hand" => ClipSpec { ms: 1300, looped: true, fx: "hand" },
        "no" => ClipSpec { ms: 900, looped: true, fx: "no" },
        "skid" => ClipSpec { ms: 420, looped: false, fx: "dust" },
        "bump" => ClipSpec { ms: 620, looped: false, fx: "bump" },
        "play" => ClipSpec { ms: 2200, looped: true, fx: "play" },
        "corner" => ClipSpec { ms: 2000, looped: true, fx: "corner" },
        _ => ClipSpec { ms: 3200, looped: true, fx: "" },
    }
}

pub const ALL_CLIPS: [&str; 32] = [
    "idle", "walk", "run", "sit", "loading", "lie", "sleep", "wake", "left", "right", "double_right", "both", "double", "hold",
    "file", "drag", "right_drag", "roll", "hroll", "meow", "purr", "nod", "dizzy", "hop", "rage", "chase", "hand", "no", "skid", "bump", "play", "corner",
];

fn sm(a: f32, b: f32, x: f32) -> f32 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn bump(a: f32, b: f32, x: f32) -> f32 {
    if x > a && x < b { ((x - a) / (b - a) * PI).sin().powi(2) } else { 0.0 }
}
fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn wrap_ang(a: f32) -> f32 { (a + PI).rem_euclid(TAU) - PI }
fn lerp_ang(a: f32, b: f32, k: f32) -> f32 { a + wrap_ang(b - a) * k }
fn lerp3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)] }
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

pub fn mix(a: &Pose3D, b: &Pose3D, k: f32) -> Pose3D {
    let mut legs = [[[0.0; 3]; 2]; 4];
    for i in 0..4 { legs[i] = [lerp3(a.legs[i][0], b.legs[i][0], k), lerp3(a.legs[i][1], b.legs[i][1], k)]; }
    let mut tail = [[0.0; 3]; 7];
    for i in 0..7 { tail[i] = lerp3(a.tail[i], b.tail[i], k); }
    Pose3D {
        p: lerp3(a.p, b.p, k), c: lerp3(a.c, b.c, k), r: [lerp(a.r[0], b.r[0], k), lerp(a.r[1], b.r[1], k)],
        h: lerp3(a.h, b.h, k), hy: lerp(a.hy, b.hy, k), hp: lerp(a.hp, b.hp, k), hr: lerp(a.hr, b.hr, k),
        legs, rl: [lerp(a.rl[0], b.rl[0], k), lerp(a.rl[1], b.rl[1], k), lerp(a.rl[2], b.rl[2], k), lerp(a.rl[3], b.rl[3], k)],
        tail, grump: lerp(a.grump, b.grump, k), blink: lerp(a.blink, b.blink, k),
        eye: if k < 0.5 { a.eye } else { b.eye },
        open: lerp(a.open, b.open, k), blush: lerp(a.blush, b.blush, k), ear: lerp_ang(a.ear, b.ear, k),
        rx: lerp_ang(a.rx, b.rx, k), ry: lerp_ang(a.ry, b.ry, k), rz: lerp_ang(a.rz, b.rz, k),
        piv: lerp(a.piv, b.piv, k), lift: lerp(a.lift, b.lift, k), shadow: lerp(a.shadow, b.shadow, k),
        morph: lerp(a.morph, b.morph, k), fan: lerp(a.fan, b.fan, k),
    }
}

fn keys(t: f32, list: &[(f32, Pose3D)]) -> Pose3D {
    let mut i = 0;
    while i + 2 < list.len() && t >= list[i + 1].0 { i += 1; }
    let (ta, a) = &list[i];
    let (tb, b) = &list[i + 1];
    let u = ((t - *ta) / (*tb - *ta).max(1e-5)).clamp(0.0, 1.0);
    mix(a, b, quintic(u))
}

// Naturally slender, supple cat tail (~0.78 units, graceful S-curve around shoulder/cheek height — neither wire-thin nor stubby!)
const TAIL_UP: [[f32; 3]; 7] = [
    [0.0, 0.46, -0.36], [0.02, 0.45, -0.50], [0.06, 0.49, -0.63], [0.11, 0.57, -0.73],
    [0.14, 0.68, -0.76], [0.13, 0.78, -0.72], [0.09, 0.87, -0.66],
];

const STAND: Pose3D = Pose3D {
    p: [0.0, 0.50, -0.28], c: [0.0, 0.55, 0.16], r: [0.265, 0.255], h: [0.0, 0.93, 0.34],
    hy: 0.0, hp: 0.04, hr: 0.0,
    legs: [
        [[-0.14, 0.45, 0.20], [-0.14, 0.075, 0.24]], [[0.14, 0.45, 0.20], [0.14, 0.075, 0.24]],
        [[-0.15, 0.43, -0.34], [-0.15, 0.075, -0.36]], [[0.15, 0.43, -0.34], [0.15, 0.075, -0.36]],
    ],
    rl: [0.135, 0.135, 0.155, 0.155], tail: TAIL_UP, grump: 0.85, blink: 0.0, eye: 0.0,
    open: 0.0, blush: 0.0, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.40, lift: 0.0, shadow: 1.0, morph: 0.0, fan: 0.0,
};

fn sit_pose() -> Pose3D {
    let mut p = STAND;
    p.p = [0.0, 0.40, -0.24]; p.c = [0.0, 0.82, 0.05]; p.r = [0.385, 0.26]; p.h = [0.0, 1.13, 0.30];
    p.legs = [
        [[-0.13, 0.66, 0.14], [-0.12, 0.075, 0.28]], [[0.13, 0.66, 0.14], [0.12, 0.075, 0.28]],
        [[-0.23, 0.27, -0.14], [-0.30, 0.075, 0.18]], [[0.23, 0.27, -0.14], [0.30, 0.075, 0.18]],
    ];
    p.rl = [0.15, 0.15, 0.24, 0.24];
    p.tail = [
        [0.0, 0.24, -0.36], [0.16, 0.16, -0.47], [0.33, 0.13, -0.47], [0.46, 0.15, -0.37],
        [0.52, 0.20, -0.23], [0.51, 0.28, -0.10], [0.44, 0.35, -0.02],
    ];
    p
}

fn lie_pose() -> Pose3D {
    let mut p = STAND;
    p.p = [0.0, 0.27, -0.30]; p.c = [0.0, 0.29, 0.14]; p.r = [0.275, 0.255]; p.h = [0.0, 0.55, 0.36]; p.hp = 0.08;
    p.legs = [
        [[-0.15, 0.22, 0.18], [-0.13, 0.075, 0.50]], [[0.15, 0.22, 0.18], [0.13, 0.075, 0.50]],
        [[-0.20, 0.20, -0.30], [-0.31, 0.075, -0.10]], [[0.20, 0.20, -0.30], [0.31, 0.075, -0.10]],
    ];
    p.rl = [0.13, 0.13, 0.19, 0.19];
    p.tail = [
        [0.0, 0.21, -0.40], [0.14, 0.14, -0.48], [0.28, 0.12, -0.44], [0.37, 0.12, -0.32],
        [0.40, 0.13, -0.18], [0.36, 0.14, -0.05], [0.28, 0.16, 0.05],
    ];
    p
}

fn sleep_pose() -> Pose3D {
    let mut p = lie_pose();
    p.h = [0.06, 0.40, 0.38]; p.hp = 0.22; p.hr = -0.14; p.hy = 0.18; p.eye = 1.0; p.c = [0.0, 0.26, 0.12];
    p
}

fn rear_pose() -> Pose3D {
    let mut p = STAND;
    p.p = [0.0, 0.42, -0.22]; p.c = [0.0, 0.84, -0.04]; p.h = [0.0, 1.20, 0.14]; p.grump = 1.0;
    p.legs = [
        [[-0.17, 0.84, 0.08], [-0.38, 1.12, 0.34]], [[0.17, 0.84, 0.08], [0.38, 1.12, 0.34]],
        [[-0.17, 0.32, -0.20], [-0.20, 0.075, 0.02]], [[0.17, 0.32, -0.20], [0.20, 0.075, 0.02]],
    ];
    p.rl = [0.13, 0.13, 0.20, 0.20];
    for (i, q) in p.tail.iter_mut().enumerate() { q[0] += i as f32 * 0.022; q[1] -= 0.14; q[2] += 0.02; }
    p
}

fn slam_pose() -> Pose3D {
    let mut p = STAND;
    p.legs[0][1] = [-0.12, 0.075, 0.72]; p.legs[1][1] = [0.12, 0.075, 0.72];
    p.c[1] -= 0.12; p.c[2] += 0.10; p.h[1] -= 0.18; p.h[2] += 0.18; p.hp = 0.24; p.p[1] += 0.06; p.grump = 1.0; p.ear = 0.7;
    p
}

fn crouch_pose() -> Pose3D {
    let mut p = STAND;
    p.c = [0.0, 0.32, 0.20]; p.p = [0.0, 0.50, -0.30]; p.h = [0.0, 0.60, 0.44]; p.grump = 1.0; p.hp = -0.04;
    p.legs[0] = [[-0.16, 0.28, 0.24], [-0.18, 0.075, 0.52]]; p.legs[1] = [[0.16, 0.28, 0.24], [0.18, 0.075, 0.52]];
    p
}

fn tug_pose() -> Pose3D {
    let mut p = crouch_pose();
    p.p = [0.0, 0.48, -0.46]; p.c = [0.0, 0.32, 0.02]; p.h = [0.0, 0.58, 0.22];
    p.legs = [
        [[-0.16, 0.28, 0.06], [-0.12, 0.14, 0.42]], [[0.16, 0.28, 0.06], [0.12, 0.14, 0.42]],
        [[-0.15, 0.41, -0.50], [-0.15, 0.075, -0.52]], [[0.15, 0.41, -0.50], [0.15, 0.075, -0.52]],
    ];
    for q in &mut p.tail { q[2] -= 0.16; }
    p
}

fn arch_pose() -> Pose3D {
    let mut p = STAND;
    p.p = [0.0, 0.62, -0.20]; p.c = [0.0, 0.66, 0.08]; p.r = [0.29, 0.28]; p.h = [0.0, 0.80, 0.38];
    p.hp = 0.02; p.grump = 1.8; p.ear = 1.0; p.open = 0.9;
    for l in &mut p.legs { l[0][1] += 0.08; l[1][0] *= 1.35; }
    for q in &mut p.tail { q[1] += 0.06; q[2] += 0.04; }
    p
}

/// 3D figure-8 waving tail (propagates from root to tip with phase lag across X, Y, and Z).
fn wag(p: &mut Pose3D, a: f32, t: f32, n: f32) {
    for (i, q) in p.tail.iter_mut().enumerate() {
        let w = (i as f32 / 6.0).powf(1.3);
        let ph = t * TAU * n - i as f32 * 0.58;
        q[0] += ph.sin() * a * w;
        q[1] += (ph * 2.0).cos() * a * 0.28 * w;
        q[2] += ph.cos() * a * 0.16 * w;
    }
}
fn thump(p: &mut Pose3D, k: f32) {
    for (i, q) in p.tail.iter_mut().enumerate() { q[1] += k * 0.24 * ((i as f32 - 2.0).max(0.0) / 4.0).powi(2); }
}
fn bob(p: &mut Pose3D, y: f32) {
    p.p[1] += y; p.c[1] += y; p.h[1] += y;
    for l in &mut p.legs { l[0][1] += y; }
    for q in &mut p.tail { q[1] += y; }
}
/// Organic breathing rhythm with phase lag between chest (expands first) and belly (expands 0.45 rad later).
fn breathe(p: &mut Pose3D, t: f32, a: f32) {
    let sc = (t * TAU).sin();
    let sp = (t * TAU - 0.45).sin();
    p.r[1] += a * sc;
    p.r[0] += a * 1.15 * sp;
    p.c[1] += a * 0.55 * sc;
    p.p[1] += a * 0.35 * sp;
    p.h[1] += a * 1.25 * sc;
    p.hp -= a * 1.4 * sc;
}

/// Asymmetric animal-like footstep cycle: 58% firm ground stance pushing the body, 42% quick arced swing.
fn stride_wave(phase: f32) -> (f32, f32) {
    let u = phase.rem_euclid(1.0);
    if u < 0.58 {
        let s = u / 0.58;
        (1.0 - 2.0 * s, 0.0)
    } else {
        let s = (u - 0.58) / 0.42;
        let swing = s * s * (3.0 - 2.0 * s);
        (-1.0 + 2.0 * swing, (s * PI).sin().powf(0.85))
    }
}

fn gait(t: f32, stride: f32, lift: f32, phase: [f32; 4], bounce: f32, lean: f32) -> Pose3D {
    let mut p = STAND;
    for i in 0..4 {
        let (z_w, y_w) = stride_wave(t + phase[i]);
        p.legs[i][1][2] += z_w * stride;
        p.legs[i][1][1] += y_w * lift;
        p.legs[i][0][2] += z_w * stride * 0.24;
    }
    let b = (t * TAU).sin().abs() * bounce;
    let sway = (t * TAU).sin();
    bob(&mut p, b);
    // Shift hip/shoulder weight with the stride + keep head stabilized like a real cat (Head Stabilization)
    p.rz += sway * 0.055;
    p.hr -= sway * 0.048;
    p.h[1] -= b * 0.35;
    p.h[2] += lean; p.c[2] += lean * 0.42; p.h[1] -= lean * 0.45;
    wag(&mut p, 0.12, t, 1.0);
    p
}

fn swat(t: f32, side: f32) -> Pose3D {
    let i = if side < 0.0 { 0 } else { 1 };
    let x = 0.15 * side;
    // Deep anticipation: pull shoulder back, shift weight onto support leg, tilt head to aim
    let mut up = STAND;
    up.legs[i] = [[x, 0.54, 0.18], [x * 3.1, 0.98, 0.34]];
    up.rz = -0.10 * side; up.hr = -0.22 * side; up.h[0] -= 0.08 * side; up.p[1] -= 0.04; up.c[1] += 0.08; up.h[1] += 0.07; up.grump = 1.0; up.ear = -0.2;
    // Fast swat swing + squash on contact (snap impact)
    let mut hit = STAND;
    hit.legs[i] = [[x, 0.40, 0.36], [0.03 * side, 0.075, 0.78]];
    hit.rz = 0.09 * side; hit.hr = 0.15 * side; hit.hp = 0.26; hit.h[1] -= 0.12; hit.h[2] += 0.18; hit.c[1] -= 0.09; hit.c[2] += 0.12; hit.grump = 1.0; hit.ear = 0.72;
    // Elastic rebound (elastic follow-through)
    let mut rec = STAND;
    rec.c[1] += 0.03; rec.h[1] += 0.04; rec.hr = -0.04 * side;
    keys(t, &[(0.0, STAND), (0.28, up), (0.44, hit), (0.64, hit), (0.86, rec), (1.0, STAND)])
}

pub fn eval_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    match name {
        "idle" => {
            let mut p = STAND; breathe(&mut p, t, 0.012); wag(&mut p, 0.13, t, 1.0);
            // Gentle curious look-around so standing idle stays lively, never stiff
            let look = bump(0.18, 0.56, t) - bump(0.68, 0.94, t) * 0.65;
            p.hy = 0.14 * look;
            p.hr = -0.07 * look;
            p.blink = bump(0.60, 0.70, t); p.ear = 0.45 * bump(0.30, 0.38, t); p
        }
        "walk" => {
            let mut p = gait(t, 0.19, 0.16, [0.0, 0.5, 0.5, 0.0], 0.042, 0.032);
            p.rx = 0.055 * (t * TAU).sin();
            // While walking: tail lowers naturally behind and ripples in a soft S-wave with each step
            let a = t * TAU;
            p.tail = [
                [0.0, p.p[1] - 0.04, p.p[2] - 0.08],
                [0.02 * a.sin(), p.p[1] - 0.04, p.p[2] - 0.22],
                [0.05 * (a - 0.6).sin(), p.p[1] - 0.02, p.p[2] - 0.36],
                [0.09 * (a - 1.2).sin(), p.p[1] + 0.03, p.p[2] - 0.49],
                [0.12 * (a - 1.8).sin(), p.p[1] + 0.10, p.p[2] - 0.60],
                [0.13 * (a - 2.4).sin(), p.p[1] + 0.18, p.p[2] - 0.69],
                [0.11 * (a - 3.0).sin(), p.p[1] + 0.25, p.p[2] - 0.75],
            ];
            p
        }
        "run" => {
            // Ultra-supple cat-like sprint bound (airborne hang-time + streamlined tail stretching straight back for balance!)
            let a = t * TAU;
            let mut p = gait(t, 0.50, 0.28, [0.06, 0.0, 0.56, 0.50], 0.145, 0.19);
            let stretch = a.cos() * 0.11;
            let air = (-a.cos()).max(0.0);
            p.c[2] += stretch; p.h[2] += stretch * 1.15; p.p[2] -= stretch;
            p.lift = 0.185 * air;
            p.shadow = 1.0 - 0.42 * air;
            p.rx = 0.185 * a.sin();
            p.hp = -0.06 - 0.10 * a.sin(); p.grump = 1.0; p.ear = 0.85;
            // Fast run: tail streams smoothly straight back along the spine with a light aerodynamic ripple at the tip!
            p.tail = [
                [0.0, p.p[1] - 0.02, p.p[2] - 0.08],
                [0.01 * a.sin(), p.p[1] - 0.02, p.p[2] - 0.21],
                [0.03 * (a - 0.7).sin(), p.p[1] - 0.01 + 0.015 * a.cos(), p.p[2] - 0.34],
                [0.05 * (a - 1.4).sin(), p.p[1] + 0.00 + 0.025 * (a - 0.8).cos(), p.p[2] - 0.47],
                [0.07 * (a - 2.1).sin(), p.p[1] + 0.02 + 0.035 * (a - 1.5).cos(), p.p[2] - 0.60],
                [0.09 * (a - 2.8).sin(), p.p[1] + 0.04 + 0.045 * (a - 2.2).cos(), p.p[2] - 0.72],
                [0.10 * (a - 3.4).sin(), p.p[1] + 0.06 + 0.050 * (a - 2.8).cos(), p.p[2] - 0.82],
            ];
            p
        }
        "sit" => {
            let mut p = sit_pose(); breathe(&mut p, t, 0.010);
            thump(&mut p, bump(0.10, 0.25, t) + 0.7 * bump(0.27, 0.39, t));
            p.blink = bump(0.62, 0.71, t); p.ear = bump(0.45, 0.53, t); p.hy = 0.10 * (t * TAU).sin(); p
        }
        "loading" => {
            let mut p = sit_pose(); breathe(&mut p, t, 0.010);
            thump(&mut p, bump(0.0, 0.22, t) + bump(0.25, 0.47, t) + bump(0.5, 0.72, t) + bump(0.75, 0.97, t));
            p.grump = 1.0; p.blink = 0.22; p.ear = 0.5; p
        }
        "lie" => keys(t, &[(0.0, sit_pose()), (0.6, lie_pose()), (1.0, lie_pose())]),
        "sleep" => {
            let mut p = sleep_pose(); breathe(&mut p, t, 0.019);
            p.ear = 0.48 * bump(0.70, 0.78, t);
            // Tail twitches softly in a dream while sleeping
            let tw = bump(0.22, 0.34, t) * (t * 48.0).sin() * 0.045;
            for (i, q) in p.tail.iter_mut().enumerate().skip(2) { q[0] += tw * (i as f32 / 6.0); }
            p
        }
        "wake" => {
            let mut st = crouch_pose();
            st.c[1] = 0.22; st.h = [0.0, 0.46, 0.42]; st.p[1] = 0.64; st.open = 1.0; st.eye = 1.0; st.hp = -0.26;
            st.legs[0][1] = [-0.16, 0.075, 0.56]; st.legs[1][1] = [0.16, 0.075, 0.56];
            for (i, q) in st.tail.iter_mut().enumerate() { q[1] += 0.08 + 0.015 * i as f32; q[2] += 0.02 * i as f32; }
            keys(t, &[(0.0, sleep_pose()), (0.32, st), (0.66, st), (1.0, STAND)])
        }
        "left" => swat(t, 1.0),
        "right" => swat(t, -1.0),
        "both" => keys(t, &[(0.0, STAND), (0.32, rear_pose()), (0.54, slam_pose()), (0.72, slam_pose()), (1.0, STAND)]),
        "double" => {
            // Butt wiggle stalking prey -> stretch-out midair pounce -> flat slam -> springy recovery
            let mut wig = crouch_pose();
            let w = (t * TAU * 8.0).sin() * 0.075;
            wig.p[0] += w; wig.legs[2][0][0] += w; wig.legs[3][0][0] += w;
            for (i, q) in wig.tail.iter_mut().enumerate() { q[0] += w * (1.0 + i as f32 * 0.45); }
            let mut air = rear_pose();
            air.lift = 0.40; air.rx = 0.30; air.shadow = 0.52; air.c[2] += 0.10; air.p[2] -= 0.08; air.ear = -0.45;
            let mut land = slam_pose();
            land.c[1] -= 0.04; land.p[1] -= 0.04; land.r[0] *= 1.08; land.r[1] *= 1.08;
            let mut rec = STAND; rec.c[1] += 0.04; rec.h[1] += 0.05;
            keys(t, &[(0.0, crouch_pose()), (0.22, wig), (0.44, air), (0.60, land), (0.76, slam_pose()), (0.90, rec), (1.0, STAND)])
        }
        "hold" => {
            let mut p = crouch_pose();
            let k = (t * TAU * 2.0).sin() * 0.07;
            p.p[0] += k; p.legs[2][0][0] += k; p.legs[3][0][0] += k;
            for (i, q) in p.tail.iter_mut().enumerate() { q[0] += k * (1.0 + i as f32 * 0.5); }
            p
        }
        "file" => {
            let mut p = tug_pose();
            for i in [2, 3] {
                let a = (t + (i - 2) as f32 * 0.5) * TAU;
                p.legs[i][1][2] += a.cos() * 0.12; p.legs[i][1][1] += a.sin().max(0.0) * 0.10;
            }
            p.h[2] -= 0.03 * (t * TAU * 2.0).sin(); p.hr = 0.07 * (t * TAU).sin(); wag(&mut p, 0.12, t, 1.0); p
        }
        "drag" => {
            let mut p = tug_pose();
            for i in [2, 3] {
                let a = (t + (i - 2) as f32 * 0.5) * TAU;
                p.legs[i][1][2] += a.cos() * 0.12; p.legs[i][1][1] += a.sin().max(0.0) * 0.10;
            }
            p.legs[0][1][1] += 0.05 * (t * TAU).sin(); p.legs[1][1][1] -= 0.05 * (t * TAU).sin();
            p.hr = 0.10 * (t * TAU).sin(); p.grump = 0.55; wag(&mut p, 0.14, t, 1.0); p
        }
        "roll" => {
            // Black Cat: Tuck into a ball and somersault continuously 360° in the scroll direction (tucked ninja cat somersault)!
            let a = t * TAU;
            let mut p = STAND;
            p.p = [0.0, 0.44, -0.12]; p.c = [0.0, 0.48, 0.10]; p.r = [0.29, 0.28];
            p.h = [0.0, 0.54, 0.28]; p.hp = 0.68;
            p.legs = [
                [[-0.14, 0.40, 0.12], [-0.12, 0.24, 0.28]], [[0.14, 0.40, 0.12], [0.12, 0.24, 0.28]],
                [[-0.15, 0.36, -0.14], [-0.14, 0.22, 0.04]], [[0.15, 0.36, -0.14], [0.14, 0.22, 0.04]],
            ];
            p.tail = [
                [0.0, 0.44, -0.22], [0.03, 0.54, -0.32], [0.05, 0.66, -0.28],
                [0.05, 0.74, -0.14], [0.04, 0.75, 0.02], [0.02, 0.70, 0.16], [0.0, 0.62, 0.26],
            ];
            p.piv = 0.48;
            p.lift = 0.24 + 0.02 * (a * 2.0).sin();
            p.rx = a;
            p.ear = 0.55; p.blush = 0.65; p.grump = 0.25; p.shadow = 0.62;
            p
        }
        "meow" => {
            let mut m = STAND; m.open = 1.0; m.hp = -0.28; m.h[1] += 0.04; m.grump = 0.9; m.c[1] += 0.03;
            keys(t, &[(0.0, STAND), (0.16, m), (0.70, m), (1.0, STAND)])
        }
        "purr" => {
            let mut p = sit_pose(); p.eye = 2.0; p.blush = 1.0; p.grump = 0.25;
            p.hr = 0.15 * (t * TAU).sin(); p.hy = 0.18 * (t * TAU).sin(); p.h[0] += 0.06 * (t * TAU).sin();
            breathe(&mut p, (t * 3.0) % 1.0, 0.008); wag(&mut p, 0.10, t, 1.0); p
        }
        "dizzy" => {
            let mut back = STAND;
            back.rz = 1.57; back.piv = 0.65; back.eye = 3.0; back.open = 0.55; back.grump = 0.3; back.lift = 0.14;
            back.legs[0][1] = [-0.26, 0.10, 0.34]; back.legs[1][1] = [0.28, 0.06, 0.18];
            back.legs[2][1] = [-0.26, 0.06, -0.46]; back.legs[3][1] = [0.28, 0.10, -0.26];
            if t < 0.30 {
                let mut p = STAND; p.eye = 3.0; p.open = 0.3;
                p.ry = sm(0.0, 1.0, t / 0.30) * TAU * 2.0; p.rz = 0.16 * (t * 60.0).sin();
                return p;
            }
            let mut st = STAND; st.eye = 3.0; st.open = 0.3;
            let mut p = keys(t, &[(0.30, st), (0.42, back), (0.88, back), (1.0, STAND)]);
            if t > 0.42 && t < 0.88 { for (i, l) in p.legs.iter_mut().enumerate() { l[1][1] += 0.05 * (t * 70.0 + i as f32 * 2.0).sin(); } }
            if t > 0.94 { p.eye = 0.0; }
            p
        }
        "hop" => {
            // Deep squash anticipation -> stretched high launch -> squashed landing -> light bounce recovery
            let mut up = STAND;
            up.lift = 0.38; up.shadow = 0.52; up.ear = -0.55; up.rx = -0.14;
            up.c[1] += 0.05; up.p[1] -= 0.03; up.r[0] *= 0.93; up.r[1] *= 0.93;
            for l in &mut up.legs { l[1][1] += 0.11; }
            let mut dn = STAND;
            bob(&mut dn, -0.13); dn.r[0] *= 1.10; dn.r[1] *= 1.08; dn.rx = 0.08; dn.ear = 0.35;
            let mut rec = STAND; bob(&mut rec, 0.03);
            keys(t, &[(0.0, STAND), (0.17, dn), (0.46, up), (0.75, dn), (0.90, rec), (1.0, STAND)])
        }
        "rage" => {
            let mut p = keys(t, &[(0.0, STAND), (0.14, arch_pose()), (0.84, arch_pose()), (1.0, STAND)]);
            if t > 0.1 && t < 0.88 {
                let k = 0.022 * (t * 150.0).sin();
                p.p[0] += k; p.c[0] -= k; p.h[0] += k; wag(&mut p, 0.05, t, 9.0);
            }
            p
        }
        "chase" => {
            let mut p = gait((t * 2.0) % 1.0, 0.16, 0.13, [0.0, 0.5, 0.5, 0.0], 0.03, 0.0);
            p.hy = 0.75; p.h[0] += 0.14;
            p.tail = [
                [0.0, 0.45, -0.36], [0.13, 0.46, -0.43], [0.26, 0.48, -0.41], [0.36, 0.50, -0.32],
                [0.42, 0.52, -0.20], [0.41, 0.54, -0.08], [0.35, 0.56, 0.02],
            ];
            p.ry = t * TAU; p
        }
        "hand" => {
            let mut p = STAND;
            p.legs[1] = [[0.14, 0.46, 0.30], [0.06, 0.19 + 0.055 * (t * TAU * 2.0).sin(), 0.68]];
            p.c[1] -= 0.04; p.c[2] += 0.06; p.h[1] -= 0.04; p.h[2] += 0.10; p.hp = 0.18; p.hr = -0.10;
            breathe(&mut p, t, 0.010); wag(&mut p, 0.10, t, 1.0); p.ear = -0.3; p.grump = 0.55; p
        }
        "no" => {
            let mut p = sit_pose(); p.hy = 0.50 * (t * TAU * 2.0).sin(); p.grump = 1.0; p.blink = 0.30; p.ear = 0.5; p
        }
        "skid" => {
            // Hard brake: lean back, extend all 4 legs forward to skid, tail whips forward from inertia, then rebound
            let mut s = STAND;
            s.rx = -0.22; s.p[2] -= 0.12; s.c[2] -= 0.09; s.c[1] -= 0.03; s.p[1] -= 0.15; s.h[2] -= 0.12; s.hp = 0.18;
            for (i, l) in s.legs.iter_mut().enumerate() { l[1][2] += if i < 2 { 0.30 } else { 0.25 }; }
            for (i, q) in s.tail.iter_mut().enumerate() { q[1] += 0.025 * i as f32; q[2] += 0.035 * i as f32; }
            s.grump = 0.4; s.ear = -0.55; s.open = 0.32;
            let mut rec = STAND; rec.c[2] += 0.04; rec.h[2] += 0.05;
            keys(t, &[(0.0, s), (0.56, s), (0.84, rec), (1.0, STAND)])
        }
        "bump" => {
            let mut h = STAND; h.h[2] += 0.10; h.h[1] -= 0.06; h.hp = 0.35; h.blink = 0.9; h.c[2] += 0.05;
            let mut b = STAND; b.h[2] -= 0.10; b.c[2] -= 0.08; b.p[2] -= 0.05; b.eye = 3.0; b.hp = -0.12;
            keys(t, &[(0.0, STAND), (0.24, h), (0.46, b), (0.76, b), (1.0, STAND)])
        }
        "play" => {
            // Playful self-play pouncing & batting a bouncing ball back and forth (completely distinct from file drag!)
            let mut c = crouch_pose();
            c.grump = 0.25; c.blush = 0.55; c.hp = 0.10;
            let mut bat_r = STAND;
            bat_r.c[1] += 0.08; bat_r.h[1] += 0.06; bat_r.hy = 0.34; bat_r.hr = -0.18; bat_r.rz = -0.09;
            bat_r.legs[1] = [[0.14, 0.52, 0.28], [0.22, 0.44, 0.68]];
            bat_r.legs[0] = [[-0.14, 0.46, 0.22], [-0.14, 0.075, 0.28]];
            bat_r.grump = 0.20; bat_r.blush = 0.65; bat_r.open = 0.35; bat_r.lift = 0.08;
            let mut bat_l = STAND;
            bat_l.c[1] += 0.08; bat_l.h[1] += 0.06; bat_l.hy = -0.34; bat_l.hr = 0.18; bat_l.rz = 0.09;
            bat_l.legs[0] = [[-0.14, 0.52, 0.28], [-0.22, 0.44, 0.68]];
            bat_l.legs[1] = [[0.14, 0.46, 0.22], [0.14, 0.075, 0.28]];
            bat_l.grump = 0.20; bat_l.blush = 0.65; bat_l.open = 0.35; bat_l.lift = 0.08;
            let mut pounce = rear_pose();
            pounce.lift = 0.24; pounce.rx = 0.16; pounce.grump = 0.15; pounce.blush = 0.80; pounce.open = 0.50; pounce.shadow = 0.65;
            let mut p = keys(t, &[
                (0.0, c), (0.18, bat_r), (0.36, c), (0.54, bat_l), (0.74, pounce), (0.88, slam_pose()), (1.0, c),
            ]);
            wag(&mut p, 0.20, t, 2.0);
            p
        }
        _ => eval_clip("idle", t),
    }
}

/// Quintic C2 smoothstep (smoothly matches both position and velocity during pose transitions).
fn quintic(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (10.0 - 15.0 * u + 6.0 * u * u)
}

/// Smoothly blends between two animations using Quintic Inertialization: preserves both position and velocity momentum
/// of the previous pose and decays smoothly at C2 quintic order, preventing hitches when cutting from run to click/roll/skid.
pub struct PoseBlender {
    clip: &'static str,
    skin_key: u8,
    last: Pose3D,
    prev: Pose3D,
    prev_dt: f32,
    from: Pose3D,
    vel_p: [f32; 3],
    vel_c: [f32; 3],
    vel_h: [f32; 3],
    vel_lift: f32,
    vel_rx: f32,
    vel_rz: f32,
    blend: f32,
    dur: f32,
}

impl PoseBlender {
    pub fn new() -> Self {
        let s = eval_clip("idle", 0.0);
        PoseBlender {
            clip: "idle", skin_key: 0, last: s, prev: s, prev_dt: 0.016, from: s,
            vel_p: [0.0; 3], vel_c: [0.0; 3], vel_h: [0.0; 3], vel_lift: 0.0, vel_rx: 0.0, vel_rz: 0.0,
            blend: 1.0, dur: 0.14,
        }
    }

    #[cfg(test)]
    pub fn step(&mut self, clip: &'static str, t: f32, dt: f32) -> (Pose3D, bool) {
        self.step_for(0.0, clip, t, dt)
    }

    pub fn step_for(&mut self, skin: f32, clip: &'static str, t: f32, dt: f32) -> (Pose3D, bool) {
        let dt = dt.clamp(0.001, 0.05);
        let sk = skin_rig_key(skin);
        let target = eval_skin_clip(skin, clip, t);
        if sk != self.skin_key {
            // Species skeletons & custom morph/ear/fan channels are incompatible across skins: snap cleanly.
            self.clip = clip;
            self.skin_key = sk;
            self.from = target;
            self.prev = target;
            self.last = target;
            self.blend = 1.0;
            self.vel_p = [0.0; 3];
            self.vel_c = [0.0; 3];
            self.vel_h = [0.0; 3];
            self.vel_lift = 0.0;
            self.vel_rx = 0.0;
            self.vel_rz = 0.0;
            self.prev_dt = dt;
            return (target, false);
        }
        if clip != self.clip {
            let inv = (1.0 / self.prev_dt.max(0.008)).min(60.0);
            let clamp_v = |v: f32| v.clamp(-2.4, 2.4);
            for i in 0..3 {
                self.vel_p[i] = clamp_v((self.last.p[i] - self.prev.p[i]) * inv);
                self.vel_c[i] = clamp_v((self.last.c[i] - self.prev.c[i]) * inv);
                self.vel_h[i] = clamp_v((self.last.h[i] - self.prev.h[i]) * inv);
            }
            self.vel_lift = clamp_v((self.last.lift - self.prev.lift) * inv);
            self.vel_rx = clamp_v(wrap_ang(self.last.rx - self.prev.rx) * inv);
            self.vel_rz = clamp_v(wrap_ang(self.last.rz - self.prev.rz) * inv);
            self.from = self.last;
            // Gojo's "roll" uses `fan` as a full-turn waist twist angle (0..TAU); reset it cleanly on exit
            // so blending back to idle/walk never rewinds the lower half backwards or flashes Six Eyes.
            if sk == 11 && self.clip == "roll" {
                self.from.fan = 0.0;
                self.from.morph = 0.0;
            }
            self.clip = clip;
            self.blend = 0.0;
            self.dur = match clip {
                "left" | "right" | "double_right" | "both" | "double" | "hop" | "skid" | "bump" | "rage" => 0.085,
                "roll" | "hroll" => 0.105,
                "sit" | "lie" | "sleep" | "wake" | "idle" => 0.21,
                _ => 0.135,
            };
        }
        let mut out = if self.blend < 1.0 {
            self.blend = (self.blend + dt / self.dur).min(1.0);
            let u = self.blend;
            let mut m = mix(&self.from, &target, quintic(u));
            // Quintic-decaying velocity impulse: h(u) = u * (1 - u)^3 * dur
            let imp = u * (1.0 - u).powi(3) * self.dur * 0.55;
            for i in 0..3 {
                m.p[i] += self.vel_p[i] * imp;
                m.c[i] += self.vel_c[i] * imp;
                m.h[i] += self.vel_h[i] * imp;
            }
            m.lift = (m.lift + self.vel_lift * imp).max(0.0);
            m.rx += self.vel_rx * imp;
            m.rz += self.vel_rz * imp;
            m
        } else {
            target
        };
        if !out.h[1].is_finite() { out = target; }
        self.prev = self.last;
        self.prev_dt = dt;
        self.last = out;
        (out, self.blend < 1.0)
    }
}

/// Dedicated 26-animation set for Draco Ferret (low long noodle white ferret, arched long neck, stubby legs — distinct from cats).
pub fn eval_ferret_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    // Naturally slender fluffy ferret tail (~0.64 units, trails softly along the spine — not stiff or stubby!)
    const F_TAIL: [[f32; 3]; 7] = [
        [0.0, 0.22, -0.60], [0.01, 0.20, -0.71], [0.03, 0.19, -0.82],
        [0.05, 0.21, -0.93], [0.04, 0.25, -1.02], [0.02, 0.30, -1.09], [0.0, 0.35, -1.12],
    ];
    // Standard ferret stance: ultra-long tubular body close to the ground, 4 stubby legs, long neck raised sniffing
    const F_STAND: Pose3D = Pose3D {
        p: [0.0, 0.22, -0.56], c: [0.0, 0.25, 0.24], r: [0.185, 0.175], h: [0.0, 0.60, 0.56],
        hy: 0.0, hp: 0.05, hr: 0.0,
        legs: [
            [[-0.12, 0.20, 0.26], [-0.12, 0.05, 0.34]], [[0.12, 0.20, 0.26], [0.12, 0.05, 0.34]],
            [[-0.13, 0.19, -0.54], [-0.13, 0.05, -0.58]], [[0.13, 0.19, -0.54], [0.13, 0.05, -0.58]],
        ],
        rl: [0.078, 0.078, 0.092, 0.092], tail: F_TAIL, grump: 0.0, blink: 0.0, eye: 0.0,
        open: 0.0, blush: 0.50, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.22, lift: 0.0, shadow: 1.0, morph: 0.0, fan: 0.0,
    };
    let periscope = |phase: f32| -> Pose3D {
        // Iconic upright ferret lookout stance (Periscoping / Meerkat pose)
        let mut p = F_STAND;
        let b = (phase * TAU * 2.0).sin() * 0.025;
        p.p = [0.0, 0.22, -0.14]; p.c = [0.0, 0.92 + b, 0.04]; p.r = [0.225, 0.175];
        p.h = [0.0, 1.30 + b, 0.18]; p.hp = 0.06 + 0.06 * (phase * TAU * 2.0).sin();
        p.hy = 0.34 * (phase * TAU).sin();
        p.legs = [
            [[-0.10, 0.80 + b, 0.12], [-0.08, 0.64 + b + 0.04 * (phase * TAU * 2.0).sin(), 0.28]],
            [[0.10, 0.80 + b, 0.12], [0.08, 0.64 + b - 0.04 * (phase * TAU * 2.0).sin(), 0.28]],
            [[-0.16, 0.18, -0.14], [-0.18, 0.05, 0.10]],
            [[0.16, 0.18, -0.14], [0.18, 0.05, 0.10]],
        ];
        p.tail = [
            [0.0, 0.18, -0.24], [0.13, 0.14, -0.34], [0.27, 0.13, -0.38], [0.39, 0.15, -0.34],
            [0.45, 0.19, -0.24], [0.44, 0.24, -0.13], [0.38, 0.29, -0.05],
        ];
        p
    };
    let sleep_p = || -> Pose3D {
        // Ferret Dead Sleep: curled up into a soft, limp white donut
        let mut p = F_STAND;
        p.p = [0.0, 0.17, -0.38]; p.c = [0.0, 0.18, 0.20]; p.h = [0.14, 0.22, 0.44];
        p.hp = 0.22; p.hr = -0.20; p.hy = 0.36; p.eye = 1.0;
        p.legs[0][1] = [-0.12, 0.05, 0.42]; p.legs[1][1] = [0.12, 0.05, 0.42];
        p.legs[2][1] = [-0.18, 0.05, -0.22]; p.legs[3][1] = [0.18, 0.05, -0.22];
        p.tail = [
            [0.0, 0.14, -0.46], [0.16, 0.11, -0.50], [0.31, 0.11, -0.41], [0.39, 0.11, -0.26],
            [0.39, 0.11, -0.09], [0.32, 0.12, 0.06], [0.21, 0.13, 0.16],
        ];
        p
    };
    let war_hop = |phase: f32, high: f32| -> Pose3D {
        // Weasel War Dance: high arched back, bouncy sideways hops, wide grinning mouth, bottle-brush puffed tail
        let mut p = F_STAND;
        let hop = (phase * TAU * 2.0).sin().abs();
        let side = (phase * TAU).sin();
        p.p = [0.0, 0.46, -0.34]; p.c = [0.0, 0.50, 0.16]; p.h = [0.0, 0.74, 0.44];
        p.lift = high * hop; p.rz = 0.24 * side; p.hr = -0.18 * side; p.hy = 0.26 * side;
        p.open = 0.72; p.blush = 0.95; p.ear = 0.65; p.shadow = 1.0 - 0.46 * hop;
        p.legs[0] = [[-0.12, 0.44, 0.22], [-0.16, 0.14 + 0.16 * hop, 0.36]];
        p.legs[1] = [[0.12, 0.44, 0.22], [0.16, 0.14 + 0.16 * hop, 0.30]];
        p.legs[2] = [[-0.13, 0.40, -0.38], [-0.16, 0.12 + 0.14 * hop, -0.40]];
        p.legs[3] = [[0.13, 0.40, -0.38], [0.16, 0.12 + 0.14 * hop, -0.46]];
        p.tail = [
            [0.0, 0.44, -0.40], [0.05 * side, 0.52, -0.50], [0.10 * side, 0.62, -0.56],
            [0.12 * side, 0.72, -0.57], [0.10 * side, 0.81, -0.52], [0.05 * side, 0.87, -0.45], [0.0, 0.90, -0.38],
        ];
        p
    };

    let mut p = match name {
        "idle" => {
            // Curious ferret idle: arched neck sniffing around, nose bobbing lightly, soft tail wag
            let mut p = F_STAND;
            breathe(&mut p, t, 0.010);
            p.c[1] += 0.04;
            p.h[1] += 0.05 + 0.03 * (a * 2.0).sin();
            p.hy = 0.24 * a.sin();
            p.hp = -0.02 + 0.09 * (a * 3.0).sin() * bump(0.12, 0.58, t);
            p.hr = 0.08 * (a * 1.0).cos();
            p.blink = bump(0.62, 0.72, t);
            p.ear = 0.28 * bump(0.28, 0.38, t);
            wag(&mut p, 0.12, t, 1.0);
            p
        }
        "walk" => {
            // Inchworm-style ferret noodle bound combined with soft body-weaving undulation
            let mut p = F_STAND;
            let arch = 0.5 + 0.5 * a.sin();
            let stretch = 1.0 - arch;
            let weave = a.cos();
            p.p[0] -= 0.045 * weave; p.c[0] += 0.060 * weave; p.h[0] += 0.095 * weave;
            p.hy = 0.16 * weave;
            p.p[1] += 0.18 * arch; p.c[1] += 0.20 * arch;
            p.p[2] += 0.20 * arch - 0.06 * stretch;
            p.c[2] -= 0.08 * arch - 0.08 * stretch;
            p.h[2] += 0.10 * stretch; p.h[1] += 0.05 * arch;
            p.hp = 0.08 * arch - 0.06 * stretch;
            // Anchor hip joints to the arched back so legs stay 100% seamlessly connected
            for i in [0, 1] { p.legs[i][0][0] += p.c[0]; p.legs[i][0][1] = p.c[1] - 0.05; p.legs[i][0][2] = p.c[2] + 0.02; }
            for i in [2, 3] { p.legs[i][0][0] += p.p[0]; p.legs[i][0][1] = p.p[1] - 0.04; p.legs[i][0][2] = p.p[2] + 0.02; }
            // Front pair steps together, hind pair tucks together like a real ferret with asymmetric stance timing
            for i in [0, 1] {
                let (zw, yw) = stride_wave(t + (i as f32) * 0.05);
                p.legs[i][1][2] += zw * 0.23;
                p.legs[i][1][1] += yw * 0.14;
            }
            for i in [2, 3] {
                let (zw, yw) = stride_wave(t + 0.5 + ((i - 2) as f32) * 0.05);
                p.legs[i][1][2] += zw * 0.25;
                p.legs[i][1][1] += yw * 0.14;
            }
            for (i, q) in p.tail.iter_mut().enumerate() {
                q[0] += (a - i as f32 * 0.45).sin() * 0.07 * (i as f32 / 6.0);
                q[1] += 0.10 * arch;
            }
            p
        }
        "run" => {
            // Ferret Zoomies: ultra-supple noodle bounds, undulating body, airborne leaps, happy open mouth & puffed tail
            let mut p = F_STAND;
            let arch = 0.5 + 0.5 * a.sin();
            let stretch = 1.0 - arch;
            let air = (-a.cos()).max(0.0);
            let weave = a.cos();
            p.p[0] -= 0.055 * weave; p.c[0] += 0.075 * weave; p.h[0] += 0.115 * weave;
            p.hy = 0.18 * weave;
            p.p[1] += 0.25 * arch; p.c[1] += 0.27 * arch;
            p.p[2] += 0.27 * arch - 0.10 * stretch;
            p.c[2] -= 0.11 * arch - 0.12 * stretch;
            p.h[2] += 0.20 * stretch; p.h[1] += 0.08 * arch;
            p.lift = 0.26 * air; p.shadow = 1.0 - 0.46 * air;
            p.rx = 0.14 * a.sin();
            p.open = 0.50; p.blush = 0.85; p.ear = 0.40;
            for i in [0, 1] { p.legs[i][0][0] += p.c[0]; p.legs[i][0][1] = p.c[1] - 0.05; p.legs[i][0][2] = p.c[2] + 0.02; }
            for i in [2, 3] { p.legs[i][0][0] += p.p[0]; p.legs[i][0][1] = p.p[1] - 0.04; p.legs[i][0][2] = p.p[2] + 0.02; }
            let phs = [0.02f32, 0.0, 0.52, 0.50];
            for i in 0..4 {
                let (zw, yw) = stride_wave(t + phs[i]);
                p.legs[i][1][2] += zw * 0.38;
                p.legs[i][1][1] += yw * 0.22;
            }
            wag(&mut p, 0.16, t, 2.0);
            p
        }
        "sit" => {
            let mut p = periscope(t);
            p.blink = bump(0.60, 0.70, t);
            p.ear = 0.35 * bump(0.35, 0.48, t);
            p
        }
        "loading" => {
            let mut p = periscope(t);
            p.hy = 0.25 * (a * 2.0).sin();
            p.hr = 0.10 * (a * 2.0).cos();
            p
        }
        "lie" => {
            let mut flat = sleep_p(); flat.eye = 0.0; flat.hy = 0.0; flat.hr = 0.0;
            keys(t, &[(0.0, periscope(0.0)), (0.55, flat), (1.0, flat)])
        }
        "sleep" => {
            let mut p = sleep_p();
            breathe(&mut p, t, 0.015);
            p.ear = 0.3 * bump(0.70, 0.80, t);
            p
        }
        "wake" => {
            // Ultra-long noodle body stretch and yawn
            let mut st = F_STAND;
            st.p = [0.0, 0.44, -0.58]; st.c = [0.0, 0.22, 0.34]; st.h = [0.0, 0.42, 0.64];
            st.open = 0.85; st.eye = 1.0; st.hp = -0.22;
            st.legs[0] = [[-0.12, 0.20, 0.34], [-0.14, 0.06, 0.66]];
            st.legs[1] = [[0.12, 0.20, 0.34], [0.14, 0.06, 0.66]];
            st.legs[2][0] = [-0.13, 0.40, -0.56]; st.legs[3][0] = [0.13, 0.40, -0.56];
            for q in &mut st.tail { q[1] += 0.22; }
            keys(t, &[(0.0, sleep_p()), (0.35, st), (0.70, st), (1.0, F_STAND)])
        }
        "left" => {
            // Energetic quick boop with the left front paw + playful head lunge
            let mut up = F_STAND;
            up.c[1] += 0.12; up.h[1] += 0.12; up.hr = -0.18; up.blush = 0.80;
            up.legs[1] = [[0.12, up.c[1] - 0.02, 0.28], [0.24, 0.70, 0.48]];
            let mut hit = F_STAND;
            hit.c[2] += 0.12; hit.h[2] += 0.18; hit.hp = 0.22; hit.hr = 0.14; hit.open = 0.45;
            hit.legs[1] = [[0.12, hit.c[1] - 0.02, 0.36], [0.04, 0.06, 0.78]];
            keys(t, &[(0.0, F_STAND), (0.28, up), (0.48, hit), (0.68, hit), (1.0, F_STAND)])
        }
        "right" => {
            // Right-click: signature mischievous arched-back 'Weasel War Dance' hop lunging to tap the cursor tip!
            let k = bump(0.06, 0.88, t);
            let mut p = F_STAND;
            p.lift = 0.20 * k;
            p.rx = 0.16 * k; p.rz = 0.26 * k; p.hr = -0.18 * k;
            p.c[1] += 0.08 * k; p.p[1] += 0.04 * k;
            p.open = 0.72 * k; p.ear = 0.48 * k; p.blush = 0.92;
            p.legs[0][1] = [-0.14, 0.08 + 0.10 * bump(0.06, 0.34, t), 0.56];
            p.legs[1][1] = [0.14, 0.16 + 0.12 * k, 0.48];
            p.shadow = 1.0 - 0.36 * k;
            shift_z(&mut p, 0.26 * k);
            p
        }
        "both" | "double" => {
            // Malfoy Bounce! Springing high into the air kicking legs like in Harry Potter!
            let mut p = F_STAND;
            let hgt = (a * if name == "double" { 2.0 } else { 1.0 }).sin().abs();
            p.lift = 0.44 * hgt;
            p.rx = -0.24 * (a * 2.0).sin();
            p.rz = 0.14 * (a * 2.0).cos();
            p.open = if hgt > 0.25 { 0.75 } else { 0.15 };
            p.blush = 0.85;
            p.shadow = 1.0 - 0.52 * hgt;
            let w = 0.12 * (a * 6.0).sin();
            p.legs[0][1] = [-0.20, 0.14 + w, 0.48]; p.legs[1][1] = [0.20, 0.14 - w, 0.48];
            p.legs[2][1] = [-0.20, 0.10 - w, -0.50]; p.legs[3][1] = [0.20, 0.10 + w, -0.50];
            p
        }
        "hold" => {
            // Flatten noodle body to the floor stalking prey, wiggling hips
            let mut p = F_STAND;
            p.p[1] = 0.24; p.c[1] = 0.22; p.h[1] = 0.46; p.h[2] = 0.58;
            let k = (a * 2.0).sin() * 0.08;
            p.p[0] += k; p.legs[2][0][0] += k; p.legs[3][0][0] += k;
            for (i, q) in p.tail.iter_mut().enumerate() { q[0] += k * (1.0 + i as f32 * 0.5); }
            p
        }
        "drag" | "file" => {
            // Sneaky ferret dragging shiny loot (Golden Snitch / Hogwarts Letter)
            let mut p = F_STAND;
            p.p = [0.0, 0.30, -0.50]; p.c = [0.0, 0.26, 0.10]; p.h = [0.0, 0.48, 0.38];
            p.hr = 0.10 * a.sin();
            p.legs[0] = [[-0.14, 0.24, 0.16], [-0.10, 0.14 + 0.05 * a.sin(), 0.50]];
            p.legs[1] = [[0.14, 0.24, 0.16], [0.10, 0.14 - 0.05 * a.sin(), 0.50]];
            for i in [2, 3] {
                let ph = a + (i - 2) as f32 * PI;
                p.legs[i][1][2] = -0.54 + ph.cos() * 0.14;
                p.legs[i][1][1] = 0.07 + ph.sin().max(0.0) * 0.10;
            }
            wag(&mut p, 0.12, t, 1.0);
            p
        }
        "roll" => {
            // Draco Ferret: Riding a Hogwarts Quidditch broomstick swirling through clouds, Slytherin scarf fluttering!
            let mut p = F_STAND;
            p.p = [0.0, 0.26, -0.50]; p.c = [0.0, 0.30, 0.26]; p.h = [0.0, 0.54, 0.58];
            p.legs = [
                [[-0.12, 0.25, 0.28], [-0.14, 0.14, 0.46]], [[0.12, 0.25, 0.28], [0.14, 0.14, 0.46]],
                [[-0.13, 0.24, -0.50], [-0.15, 0.12, -0.66]], [[0.13, 0.24, -0.50], [0.15, 0.12, -0.66]],
            ];
            p.tail = [
                [0.0, 0.26, -0.56], [0.03 * a.sin(), 0.24, -0.67], [0.06 * a.sin(), 0.24, -0.78],
                [0.08 * a.sin(), 0.26, -0.88], [0.07 * a.sin(), 0.30, -0.95], [0.04 * a.sin(), 0.34, -0.99], [0.0, 0.37, -0.98],
            ];
            p.lift = 0.38 + 0.08 * a.sin();
            p.rz = 0.24 * a.sin();
            p.rx = -0.10 + 0.08 * a.cos();
            p.eye = 2.0; p.open = 0.55; p.blush = 0.90; p.ear = 0.55; p.shadow = 0.65;
            p
        }
        "meow" => {
            // Chirps DOOK! tilting head up with a bright smile
            let mut m = periscope(0.0);
            m.open = 0.9; m.hp = -0.22; m.blush = 0.9; m.eye = 2.0;
            keys(t, &[(0.0, F_STAND), (0.18, m), (0.72, m), (1.0, F_STAND)])
        }
        "purr" => {
            let mut p = war_hop(t, 0.22);
            p.eye = 2.0;
            p
        }
        "rage" => {
            // Adorable grumpy Weasel War Dance with bottle-brush puffed tail
            let mut p = war_hop(t * 1.5, 0.26);
            p.open = 0.9; p.ear = 0.8; p.blush = 0.9;
            p
        }
        "dizzy" => {
            let mut back = F_STAND;
            back.rz = 1.57; back.piv = 0.62; back.eye = 3.0; back.open = 0.5; back.lift = 0.12;
            if t < 0.30 {
                let mut p = F_STAND; p.eye = 3.0; p.ry = sm(0.0, 1.0, t / 0.30) * TAU * 2.0; return p;
            }
            let mut p = keys(t, &[(0.30, F_STAND), (0.44, back), (0.86, back), (1.0, F_STAND)]);
            if t > 0.44 && t < 0.86 { for (i, l) in p.legs.iter_mut().enumerate() { l[1][1] += 0.05 * (t * 70.0 + i as f32 * 2.0).sin(); } }
            p
        }
        "hop" => war_hop(t * 0.5, 0.32),
        "chase" => {
            let mut p = F_STAND;
            p.hy = 0.72; p.h[0] += 0.14; p.ry = a;
            p.tail = [
                [0.0, 0.22, -0.60], [0.12, 0.25, -0.64], [0.24, 0.28, -0.59],
                [0.34, 0.31, -0.48], [0.39, 0.33, -0.34], [0.38, 0.35, -0.20], [0.32, 0.36, -0.09],
            ];
            p
        }
        "hand" => {
            let mut p = periscope(t);
            p.legs[1][1] = [0.10, 0.78 + 0.08 * (a * 2.0).sin(), 0.46];
            p.hy = 0.0;
            p
        }
        "no" => {
            let mut p = F_STAND;
            p.p[1] = 0.26; p.c[1] = 0.28; p.h[1] = 0.52;
            p.hy = 0.42 * (a * 3.0).sin(); p.hr = 0.16 * (a * 3.0).cos();
            p
        }
        "skid" => {
            let mut sk = F_STAND;
            sk.p[1] = 0.22; sk.c[1] = 0.32; sk.h[1] = 0.54; sk.h[2] = 0.34; sk.hp = -0.18;
            sk.legs[0][1] = [-0.15, 0.07, 0.62]; sk.legs[1][1] = [0.15, 0.07, 0.62];
            for (i, q) in sk.tail.iter_mut().enumerate() { q[1] += 0.045 * i as f32; q[2] += 0.025 * i as f32; }
            keys(t, &[(0.0, sk), (0.60, sk), (1.0, F_STAND)])
        }
        "bump" => {
            let mut bn = F_STAND;
            bn.c[2] -= 0.14; bn.h[2] -= 0.18; bn.h[1] += 0.08; bn.eye = 3.0; bn.open = 0.6;
            keys(t, &[(0.0, F_STAND), (0.25, bn), (0.65, bn), (1.0, F_STAND)])
        }
        "play" => {
            // Draco Ferret periscoping and leaping to catch a figure-8 flying Golden Snitch overhead!
            let mut p = periscope(t);
            let hop = (a * 2.0).sin().abs();
            let track = (a * 2.0).sin();
            p.lift = 0.22 * hop;
            p.shadow = 1.0 - 0.42 * hop;
            p.hy = 0.42 * track;
            p.hp = -0.32 - 0.12 * hop;
            p.hr = -0.18 * track;
            p.rz = 0.12 * track;
            p.open = 0.68; p.blush = 0.95; p.ear = 0.55;
            p.legs[0][1] = [-0.18, 0.92 + 0.18 * hop, 0.38];
            p.legs[1][1] = [0.18, 0.92 + 0.18 * hop, 0.38];
            wag(&mut p, 0.22, t, 3.0);
            p
        }
        _ => F_STAND,
    };
    // Lock tail root tightly to pelvis p.p across every animation (never detaches during roll/run/stretch!)
    let dx = p.p[0] - p.tail[0][0];
    let dy = p.p[1] - p.tail[0][1];
    let dz = (p.p[2] - 0.08) - p.tail[0][2];
    if dx * dx + dy * dy + dz * dz > 0.015 {
        for q in &mut p.tail { q[0] += dx; q[1] += dy; q[2] += dz; }
    }
    p
}

/// 100% original 27-animation 3D set for Nine-Tailed Fox / Kitsune (no recycled cat animations):
/// - Softly fanning 9-tail plume (`fan: 0.35..1.0`)
/// - HUMAN MORPH into little red-robed white/pink-haired fox spirit (`morph: 1.0`) in `sit` (flute), `purr` (hearts), `meow`, `loading`, `dizzy`
/// - Spirit hover-dash, back-turn tail swish, heart-shaped 9-tail fan, foxfire bowl levitation, aerial loop!
pub fn eval_kitsune_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const K_TAIL: [[f32; 3]; 7] = [
        [0.0, 0.50, -0.36], [0.0, 0.62, -0.54], [0.0, 0.80, -0.68], [0.0, 1.00, -0.72],
        [0.0, 1.18, -0.68], [0.0, 1.32, -0.60], [0.0, 1.42, -0.52],
    ];
    const K_STAND: Pose3D = Pose3D {
        p: [0.0, 0.46, -0.26], c: [0.0, 0.54, 0.16], r: [0.225, 0.215], h: [0.0, 0.94, 0.32],
        hy: 0.0, hp: 0.02, hr: 0.0,
        legs: [
            [[-0.12, 0.44, 0.18], [-0.11, 0.075, 0.22]], [[0.12, 0.44, 0.18], [0.11, 0.075, 0.22]],
            [[-0.13, 0.42, -0.30], [-0.12, 0.075, -0.32]], [[0.13, 0.42, -0.30], [0.12, 0.075, -0.32]],
        ],
        rl: [0.11, 0.11, 0.125, 0.125], tail: K_TAIL, grump: 0.05, blink: 0.0, eye: 0.0,
        open: 0.0, blush: 0.52, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.40, lift: 0.0, shadow: 1.0,
        morph: 0.0, fan: 0.55,
    };
    let maiden = |eye: f32, open: f32, blush: f32| -> Pose3D {
        // Smooth transformation with white smoke puff: 0..0.14 morph to human, 0.14..0.86 cross-legged kitsune pose with clear legs & wide sleeves, 0.86..1.0 revert to fox
        let m_k = sm(0.06, 0.16, t) * (1.0 - sm(0.84, 0.94, t));
        let mut p = K_STAND;
        p.morph = m_k;
        p.fan = 0.55 + 0.45 * sm(0.04, 0.18, t);
        if m_k > 0.02 {
            p.p = lerp3(K_STAND.p, [0.0, 0.28, -0.02], m_k);
            p.c = lerp3(K_STAND.c, [0.0, 0.64, 0.02], m_k);
            p.r = [lerp(K_STAND.r[0], 0.24, m_k), lerp(K_STAND.r[1], 0.16, m_k)];
            p.h = lerp3(K_STAND.h, [0.0, 1.05, 0.06], m_k);
            p.hy = 0.08 * a.sin() * m_k;
            p.hr = 0.06 * a.cos() * m_k;
            p.hp = 0.04;
            // 2 wide sleeves clearly separated from torso + cross-legged seated pose with knees & feet visible beneath the red skirt!
            p.legs = [
                [lerp3(K_STAND.legs[0][0], [-0.21, 0.64, 0.04], m_k), lerp3(K_STAND.legs[0][1], [-0.22, 0.48, 0.24], m_k)],
                [lerp3(K_STAND.legs[1][0], [0.21, 0.64, 0.04], m_k), lerp3(K_STAND.legs[1][1], [0.22, 0.48, 0.24], m_k)],
                [lerp3(K_STAND.legs[2][0], [-0.20, 0.20, 0.06], m_k), lerp3(K_STAND.legs[2][1], [-0.14, 0.09, 0.26], m_k)],
                [lerp3(K_STAND.legs[3][0], [0.20, 0.20, 0.06], m_k), lerp3(K_STAND.legs[3][1], [0.14, 0.09, 0.26], m_k)],
            ];
            p.rl = [0.105, 0.105, 0.115, 0.115];
            p.tail = [
                [0.0, 0.30, -0.22], [0.0, 0.44, -0.44], [0.0, 0.64, -0.58],
                [0.0, 0.86, -0.64], [0.0, 1.06, -0.60], [0.0, 1.24, -0.52], [0.0, 1.38, -0.44],
            ];
            p.grump = 0.05;
            p.eye = if m_k > 0.5 { eye } else { 0.0 };
            p.open = open * m_k;
            p.blush = lerp(0.52, blush, m_k);
        }
        breathe(&mut p, t, 0.010);
        wag(&mut p, 0.14, t, 1.0);
        p
    };
    let fox_sit = || -> Pose3D {
        let mut p = K_STAND;
        p.p = [0.0, 0.34, -0.18]; p.c = [0.0, 0.72, 0.06]; p.r = [0.27, 0.20]; p.h = [0.0, 1.06, 0.24];
        p.legs = [
            [[-0.12, 0.62, 0.12], [-0.10, 0.075, 0.24]], [[0.12, 0.62, 0.12], [0.10, 0.075, 0.24]],
            [[-0.18, 0.24, -0.12], [-0.22, 0.075, 0.12]], [[0.18, 0.24, -0.12], [0.22, 0.075, 0.12]],
        ];
        p.fan = 0.92;
        p
    };

    match name {
        "idle" => {
            // Graceful spirit stance, gently floating while slowly fanning the 9 tails with each breath
            let mut p = K_STAND;
            breathe(&mut p, t, 0.012);
            p.fan = 0.45 + 0.55 * bump(0.22, 0.82, t);
            let look = bump(0.16, 0.54, t) - bump(0.64, 0.92, t) * 0.65;
            p.hy = 0.18 * look;
            p.hr = -0.10 * look;
            p.blink = bump(0.58, 0.68, t);
            p.ear = 0.42 * bump(0.28, 0.38, t);
            wag(&mut p, 0.16, t, 1.0);
            p
        }
        "walk" => {
            // Proud Fox Prance: high graceful steps, steady head, 9 tails undulating smoothly
            let mut p = K_STAND;
            p.fan = 0.42;
            let phs = [0.0f32, 0.5, 0.5, 0.0];
            for i in 0..4 {
                let (zw, yw) = stride_wave(t + phs[i]);
                p.legs[i][1][2] += zw * 0.20;
                p.legs[i][1][1] += yw * if i < 2 { 0.22 } else { 0.17 };
                p.legs[i][0][2] += zw * 0.05;
            }
            let b = a.sin().abs() * 0.055;
            bob(&mut p, b);
            p.h[1] -= b * 0.45;
            p.rz = 0.07 * a.sin();
            p.hr = -0.06 * a.sin();
            p.rx = 0.06 * a.cos();
            wag(&mut p, 0.16, t, 1.0);
            p
        }
        "run" => {
            // Spirit Hover-Dash: skimming low through the air, 4 paws tucked, 9 tails fanned brilliantly!
            let mut p = K_STAND;
            p.fan = 1.0;
            let hover = (a * 2.0).sin();
            p.lift = 0.22 + 0.08 * hover.abs();
            p.shadow = 0.58 - 0.12 * hover.abs();
            p.rx = 0.16 + 0.07 * a.sin();
            p.hp = -0.14;
            p.c[2] += 0.10; p.h[2] += 0.12; p.p[2] -= 0.08;
            p.legs[0][1] = [-0.12, 0.26 + 0.06 * a.sin(), 0.44];
            p.legs[1][1] = [0.12, 0.26 - 0.06 * a.sin(), 0.44];
            p.legs[2][1] = [-0.14, 0.24 - 0.06 * a.sin(), -0.52];
            p.legs[3][1] = [0.14, 0.24 + 0.06 * a.sin(), -0.52];
            p.ear = 0.55; p.open = 0.28; p.blush = 0.72;
            wag(&mut p, 0.18, t, 2.0);
            p
        }
        "sit" => {
            // HUMAN MORPH sitting cross-legged playing a transverse flute (with smoke puff in/out + clear legs & wide sleeves)
            let mut p = maiden(1.0, 0.0, 0.65);
            if p.morph > 0.3 {
                p.hr = 0.10 * a.sin() * p.morph;
                p.hy = 0.12 * a.cos() * p.morph;
                p.legs[0][1] = lerp3(p.legs[0][1], [-0.12, 0.78, 0.28], p.morph);
                p.legs[1][1] = lerp3(p.legs[1][1], [0.16, 0.76, 0.28], p.morph);
            }
            p
        }
        "purr" => {
            // HUMAN MORPH smiling with squinted eyes, tilting head happily, raising both wide sleeves + floating pink hearts!
            let mut p = maiden(2.0, 0.25, 1.0);
            if p.morph > 0.3 {
                p.hr = 0.16 * a.sin() * p.morph;
                p.hy = 0.18 * a.sin() * p.morph;
                p.legs[0][1] = lerp3(p.legs[0][1], [-0.28, 0.74 + 0.05 * a.sin(), 0.24], p.morph);
                p.legs[1][1] = lerp3(p.legs[1][1], [0.28, 0.74 - 0.05 * a.sin(), 0.24], p.morph);
            }
            p
        }
        "meow" => {
            // Spin inside the 9 tails -> HUMAN MORPH greeting with a bright smile and wave!
            let mut p = maiden(2.0, 0.65 * bump(0.16, 0.84, t), 0.85);
            p.ry = TAU * bump(0.04, 0.22, t);
            if p.morph > 0.3 {
                p.legs[1][1] = lerp3(p.legs[1][1], [0.34, 0.96 + 0.10 * (a * 3.0).sin(), 0.22], p.morph);
                p.lift = 0.06 * bump(0.16, 0.84, t);
            }
            p
        }
        "loading" => {
            // HUMAN MORPH seated holding a peach / spirit orb while waiting
            let mut p = maiden(2.0, 0.0, 0.60);
            if p.morph > 0.3 {
                p.legs[0][1] = lerp3(p.legs[0][1], [-0.10, 0.54 + 0.03 * (a * 2.0).sin(), 0.30], p.morph);
                p.legs[1][1] = lerp3(p.legs[1][1], [0.10, 0.54 + 0.03 * (a * 2.0).sin(), 0.30], p.morph);
            }
            p
        }
        "dizzy" => {
            // HUMAN MORPH dizzy, swaying while clutching a teacup + spinning stars
            let mut p = maiden(3.0, 0.45, 0.55);
            if p.morph > 0.3 {
                p.rz = 0.22 * (a * 3.0).sin() * p.morph;
                p.hr = -0.18 * (a * 3.0).cos() * p.morph;
                p.hy = 0.24 * (a * 2.0).sin() * p.morph;
            }
            p
        }
        "left" => {
            // Dip and swipe right paw launching foxfire sparks + flaring 9 tails!
            let mut up = K_STAND;
            up.fan = 1.0; up.lift = 0.10; up.rz = -0.10; up.hr = -0.14;
            up.legs[1][1] = [0.28, 0.82, 0.48];
            let mut cast = K_STAND;
            cast.fan = 1.0; cast.c[2] += 0.12; cast.h[2] += 0.14; cast.hp = 0.16; cast.open = 0.45;
            cast.legs[1][1] = [0.04, 0.16, 0.74];
            keys(t, &[(0.0, K_STAND), (0.28, up), (0.50, cast), (0.74, cast), (1.0, K_STAND)])
        }
        "right" => {
            // Playful 180° back-turn swishing the 9-tail fan across the click point then turning back (faithful to reference!)
            let mut p = K_STAND;
            let spin = bump(0.14, 0.86, t);
            p.ry = PI * spin;
            p.fan = 0.45 + 0.55 * spin;
            p.lift = 0.10 * spin;
            p.hr = 0.14 * (a * 2.0).sin();
            wag(&mut p, 0.24, t, 2.0);
            p
        }
        "both" => {
            // Leap up gathering foxfire and slamming both front paws down with full 9-tail flare
            let mut air = fox_sit();
            air.fan = 1.0; air.lift = 0.26; air.rx = -0.14; air.open = 0.55; air.shadow = 0.6;
            air.legs[0][1] = [-0.24, 0.84, 0.46]; air.legs[1][1] = [0.24, 0.84, 0.46];
            let mut hit = K_STAND;
            hit.fan = 1.0; hit.c[1] -= 0.10; hit.h[1] -= 0.12; hit.legs[0][1] = [-0.14, 0.075, 0.68]; hit.legs[1][1] = [0.14, 0.075, 0.68];
            keys(t, &[(0.0, K_STAND), (0.34, air), (0.56, hit), (0.76, hit), (1.0, K_STAND)])
        }
        "double" => {
            // Turn around and spread all 9 tails into a giant pink heart before spinning back (faithful to reference!)
            let mut p = K_STAND;
            let k = bump(0.14, 0.86, t);
            p.ry = PI * k;
            p.fan = 1.0;
            p.lift = 0.16 * k;
            p.eye = if k > 0.2 { 2.0 } else { 0.0 };
            p.blush = 0.90;
            p.shadow = 1.0 - 0.30 * k;
            p
        }
        "hold" => {
            // Sit upright raising a glowing red-gold foxfire bowl with both front paws while chanting (faithful to reference!)
            let mut p = fox_sit();
            p.fan = 0.85;
            p.eye = 1.0; p.hp = 0.12;
            p.legs[0][1] = [-0.10, 0.48 + 0.03 * (a * 2.0).sin(), 0.46];
            p.legs[1][1] = [0.10, 0.48 + 0.03 * (a * 2.0).sin(), 0.46];
            wag(&mut p, 0.12, t, 2.0);
            p
        }
        "drag" | "file" => {
            // Seated amid wide-fanned 9 tails, cradling a red scroll/decree with a graceful sway
            let mut p = fox_sit();
            p.fan = 1.0;
            p.hr = 0.12 * a.sin();
            p.legs[0][1] = [-0.12, 0.36 + 0.05 * a.sin(), 0.48];
            p.legs[1][1] = [0.12, 0.36 - 0.05 * a.sin(), 0.48];
            wag(&mut p, 0.16, t, 2.0);
            p
        }
        "roll" => {
            // Kitsune: Levitating inside a dual red-blue foxfire ring, 9 tails fully flared 100% spinning majestically!
            let mut p = K_STAND;
            p.fan = 1.0; p.eye = 2.0; p.blush = 0.85;
            p.lift = 0.34 + 0.06 * a.sin(); p.ry = a; p.rz = 0.08 * a.sin(); p.shadow = 0.70;
            p
        }
        "hop" => {
            // Soaring leap through a ring of 6 red-and-blue foxfire flames (faithful to reference!)
            let mut p = K_STAND;
            let k = bump(0.12, 0.88, t);
            p.fan = 1.0; p.lift = 0.42 * k; p.shadow = 1.0 - 0.48 * k;
            p.eye = if k > 0.2 { 2.0 } else { 0.0 };
            p.open = 0.45 * k; p.ear = -0.35 * k;
            for l in &mut p.legs { l[1][1] += 0.14 * k; }
            wag(&mut p, 0.20, t, 2.0);
            p
        }
        "rage" => {
            // Spirit rage: 9 tails bristling at max puff, sharp eyes, breathing red & blue foxfire!
            let mut p = fox_sit();
            p.fan = 1.0; p.grump = 1.2; p.open = 0.85; p.ear = 0.95; p.blush = 0.85;
            p.lift = 0.12 + 0.04 * (a * 6.0).sin().abs();
            p.p[0] += 0.025 * (a * 12.0).sin(); p.c[0] -= 0.025 * (a * 12.0).sin();
            wag(&mut p, 0.24, t, 5.0);
            p
        }
        "chase" => {
            // Aerial spinning glide outstretched like a celestial fox spirit (faithful to reference!)
            let mut p = K_STAND;
            p.fan = 1.0; p.lift = 0.32 + 0.06 * (a * 2.0).sin(); p.shadow = 0.50;
            p.ry = a; p.rz = 0.28; p.rx = 0.18; p.hy = 0.45;
            p.legs[0][1] = [-0.14, 0.28, 0.48]; p.legs[1][1] = [0.14, 0.28, 0.48];
            p.legs[2][1] = [-0.14, 0.26, -0.52]; p.legs[3][1] = [0.14, 0.26, -0.52];
            p
        }
        "skid" => {
            // Graceful leaning brake skid, 9 tails sweeping sideways for balance
            let mut s = K_STAND;
            s.fan = 1.0; s.rx = -0.20; s.rz = 0.22; s.p[1] -= 0.12; s.c[2] -= 0.08; s.ear = -0.4; s.open = 0.30;
            for l in &mut s.legs { l[1][2] += 0.28; }
            keys(t, &[(0.0, s), (0.58, s), (1.0, K_STAND)])
        }
        "bump" => {
            // Recoil backward flaring 9 tails defensively, dizzy gold stars
            let mut b = fox_sit();
            b.fan = 1.0; b.c[2] -= 0.12; b.h[2] -= 0.14; b.eye = 3.0; b.open = 0.55; b.hp = -0.18;
            keys(t, &[(0.0, K_STAND), (0.25, b), (0.72, b), (1.0, K_STAND)])
        }
        "hand" => {
            // Sit tilted gracefully extending one paw to point + gentle tail wave
            let mut p = fox_sit();
            p.fan = 0.65;
            p.legs[1][1] = [0.22, 0.46 + 0.06 * (a * 2.0).sin(), 0.56];
            p.hy = 0.18; p.hr = -0.12;
            wag(&mut p, 0.14, t, 1.0);
            p
        }
        "no" => {
            // Sit cross-legged shaking head with a pouting frown
            let mut p = fox_sit();
            p.fan = 0.72; p.hy = 0.48 * (a * 2.0).sin(); p.grump = 0.95; p.ear = 0.55;
            wag(&mut p, 0.16, t, 2.0);
            p
        }
        "lie" => {
            let mut l = K_STAND;
            l.fan = 0.95; l.p = [0.0, 0.24, -0.26]; l.c = [0.0, 0.26, 0.14]; l.h = [0.0, 0.50, 0.34];
            l.legs[0][1] = [-0.14, 0.075, 0.48]; l.legs[1][1] = [0.14, 0.075, 0.48];
            keys(t, &[(0.0, fox_sit()), (0.6, l), (1.0, l)])
        }
        "sleep" => {
            // Curled up fast asleep using the fanned 9 tails as a giant fluffy pillow behind the back!
            let mut p = K_STAND;
            p.fan = 1.0; p.eye = 1.0; p.blush = 0.65;
            p.p = [0.0, 0.22, -0.18]; p.c = [0.0, 0.24, 0.14]; p.h = [0.05, 0.38, 0.32];
            p.hp = 0.22; p.hr = -0.12;
            p.legs[0][1] = [-0.10, 0.075, 0.38]; p.legs[1][1] = [0.10, 0.075, 0.38];
            p.legs[2][1] = [-0.18, 0.075, -0.14]; p.legs[3][1] = [0.18, 0.075, -0.14];
            breathe(&mut p, t, 0.016);
            p
        }
        "wake" => {
            // Flare all 9 tails wide in a big wake-up stretch and head lift
            let mut st = K_STAND;
            st.fan = 1.0; st.c[1] = 0.26; st.p[1] = 0.62; st.h = [0.0, 0.54, 0.40]; st.open = 0.85; st.eye = 1.0; st.hp = -0.24;
            keys(t, &[(0.0, fox_sit()), (0.38, st), (0.72, st), (1.0, K_STAND)])
        }
        "play" => {
            // Kitsune dance juggling 3 red-blue foxfire flames, bobbing and spinning lightly with rippling 9 tails!
            let mut p = fox_sit();
            p.fan = 1.0;
            let hop = (a * 2.0).sin().abs();
            p.lift = 0.18 * hop; p.shadow = 1.0 - 0.32 * hop;
            p.rz = 0.14 * a.sin(); p.hy = 0.32 * a.sin(); p.hr = -0.14 * a.sin();
            p.eye = 2.0; p.open = 0.45; p.blush = 0.85;
            p.legs[0][1] = [-0.22, 0.68 + 0.14 * a.sin(), 0.42];
            p.legs[1][1] = [0.22, 0.68 - 0.14 * a.sin(), 0.42];
            wag(&mut p, 0.24, t, 3.0);
            p
        }
        _ => K_STAND,
    }
}

/// Dedicated 27-animation 3D swimming set for Manta Ray:
/// - Sinusoidal 3D flapping wings + spring-rippling long whip tail
/// - Preserves the signature 3D BROWN KITTY ON ITS BACK (`morph = 1.0`) in `sit`, `lie`, `sleep`, `wake`, `purr`, `chase`, `file`, `play`!
pub fn eval_manta_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const M_TAIL: [[f32; 3]; 7] = [
        [0.0, 0.44, -0.34], [0.0, 0.50, -0.50], [0.0, 0.62, -0.64],
        [0.0, 0.78, -0.72], [0.0, 0.96, -0.72], [0.0, 1.12, -0.66], [0.0, 1.24, -0.56],
    ];
    let make_manta = |phase: f32, amp: f32, freq: f32, lift_base: f32, has_kitty: bool| -> Pose3D {
        let w_mid_l = (phase * freq).sin() * amp;
        let w_tip_l = (phase * freq - 0.75).sin() * amp * 1.45;
        let w_mid_r = (phase * freq).sin() * amp;
        let w_tip_r = (phase * freq - 0.75).sin() * amp * 1.45;
        let bob_y = (phase * freq - 0.35).cos() * amp * 0.38;
        let mut p = Pose3D {
            p: [0.0, 0.44, -0.26], c: [0.0, 0.46, 0.18], r: [0.34, 0.36], h: [0.0, 0.50, 0.28],
            hy: 0.0, hp: 0.0, hr: 0.0,
            legs: [
                [[-0.42, 0.46 + w_mid_l, 0.04], [-0.84, 0.46 + w_tip_l, -0.06]],
                [[0.42, 0.46 + w_mid_r, 0.04], [0.84, 0.46 + w_tip_r, -0.06]],
                [[-0.24, 0.42, -0.28], [-0.36, 0.42, -0.44]],
                [[0.24, 0.42, -0.28], [0.36, 0.42, -0.44]],
            ],
            rl: [0.16, 0.16, 0.10, 0.10],
            tail: M_TAIL, grump: 0.0, blink: 0.0, eye: 0.0,
            open: 0.0, blush: 0.75, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0,
            piv: 0.45, lift: (lift_base + bob_y).max(0.02), shadow: (0.86 - lift_base * 0.5).clamp(0.45, 0.95),
            morph: if has_kitty { 1.0 } else { 0.0 },
            fan: 0.0,
        };
        wag(&mut p, 0.12, t, 1.0);
        p
    };

    match name {
        "idle" => {
            let mut p = make_manta(a, 0.09, 1.0, 0.16, false);
            p.hy = 0.14 * a.sin();
            p.hr = -0.06 * a.sin();
            p.blink = bump(0.62, 0.72, t);
            p
        }
        "walk" => {
            let mut p = make_manta(a, 0.16, 1.0, 0.20, false);
            p.rx = 0.08 + 0.05 * a.cos();
            p
        }
        "run" => {
            let mut p = make_manta(a, 0.24, 2.0, 0.26, false);
            p.rx = 0.16 + 0.08 * (a * 2.0).cos();
            p.open = 0.28;
            p
        }
        "sit" => {
            // Brown kitty resting snugly on Manta's back with a seamless gentle breathing bob (looped clip).
            let bob = 0.03 * (a * 2.0).sin().abs();
            let mut p = make_manta(a, 0.05, 1.0, 0.10 - 0.015 * a.sin(), true);
            p.morph = 1.0;
            p.fan = bob;
            p.hy = 0.16 * a.sin();
            p.blink = bump(0.60, 0.70, t);
            p
        }
        "lie" => {
            let mut p = make_manta(a, 0.03, 1.0, 0.04, true);
            p.eye = 1.0;
            p
        }
        "sleep" => {
            let mut p = make_manta(a, 0.025, 1.0, 0.03, true);
            p.eye = 1.0;
            p.r[0] += 0.015 * a.sin();
            p.r[1] += 0.015 * a.sin();
            p
        }
        "wake" => {
            // Manta startles with a wide yawn and wing flap -> LAUNCHES THE BROWN KITTY SKYWARD AND AWAY (faithful to reference!)
            let mut p = make_manta(a, 0.18, 1.0, 0.14, true);
            let launch = sm(0.32, 0.88, t);
            p.fan = launch * 1.15;
            p.morph = 1.0 - sm(0.72, 0.94, t);
            p.open = 0.72 * bump(0.12, 0.75, t);
            p.rx = -0.16 * bump(0.12, 0.75, t);
            p.eye = if t > 0.35 { 2.0 } else { 1.0 };
            p
        }
        "left" => {
            let mut p = make_manta(a, 0.08, 1.0, 0.18, false);
            let k = bump(0.12, 0.80, t);
            p.legs[0][0][1] += 0.22 * k; p.legs[0][1][1] += 0.42 * k;
            p.rz = -0.16 * k; p.open = 0.55 * k;
            p
        }
        "right" => {
            let mut p = make_manta(a, 0.08, 1.0, 0.18, false);
            let k = bump(0.12, 0.80, t);
            p.legs[1][0][1] += 0.22 * k; p.legs[1][1][1] += 0.42 * k;
            p.rz = 0.16 * k; p.open = 0.55 * k;
            p
        }
        "both" | "double" => {
            let mut p = make_manta(a, 0.12, 1.0, 0.18, false);
            let k = bump(0.15, 0.80, t);
            p.lift += 0.28 * k;
            p.legs[0][1][1] += 0.36 * k; p.legs[1][1][1] += 0.36 * k;
            p.eye = if k > 0.3 { 2.0 } else { 0.0 };
            p.open = 0.72 * k;
            p
        }
        "roll" => {
            // Manta: Banking ocean spiral glide with the kitty riding on its back & leaping fish!
            let mut p = make_manta(a, 0.22, 2.0, 0.28, true);
            p.ry = a;
            p.rz = 0.36 * a.sin();
            p.eye = 2.0;
            p
        }
        "hop" => {
            let mut p = make_manta(a, 0.22, 2.0, 0.22, false);
            let h = (a * 2.0).sin().abs();
            p.lift += 0.24 * h;
            p.rz = 0.18 * a.sin();
            p.eye = 2.0; p.open = 0.45;
            p
        }
        "play" => {
            // Manta carrying the brown kitty bobbing and chasing tiny fish & bubbles!
            let mut p = make_manta(a, 0.20, 2.0, 0.20, true);
            let h = (a * 2.0).sin().abs();
            p.lift += 0.18 * h;
            p.rz = 0.16 * a.sin();
            p.eye = 2.0; p.open = 0.40;
            p
        }
        "purr" => {
            // Seamless happy purr with the riding brown kitty bobbing gently on Manta's head!
            let bob = 0.05 * (a * 2.0).sin().abs();
            let mut p = make_manta(a, 0.11, 2.0, 0.18 - 0.02 * (a * 2.0).sin(), true);
            p.morph = 1.0;
            p.fan = bob;
            p.eye = 2.0; p.blush = 1.0; p.hr = 0.14 * a.sin(); p.rz = 0.10 * a.sin();
            p
        }
        "meow" => {
            let mut p = make_manta(a, 0.14, 1.0, 0.22, false);
            p.open = 0.85 * bump(0.10, 0.82, t);
            p.rx = -0.18 * bump(0.10, 0.82, t);
            p
        }
        "rage" => {
            let mut p = make_manta(a, 0.24, 5.0, 0.22, false);
            p.grump = 1.0; p.open = 0.65; p.r[0] *= 1.08; p.r[1] *= 1.08;
            p.rz = 0.14 * (a * 6.0).sin();
            p
        }
        "dizzy" => {
            let mut p = make_manta(a, 0.14, 2.0, 0.20, false);
            p.eye = 3.0; p.open = 0.5; p.ry = a * 2.0; p.rz = 0.28 * (a * 3.0).sin();
            p
        }
        "skid" => {
            let mut p = make_manta(a, 0.08, 1.0, 0.18, false);
            let k = bump(0.0, 0.78, t);
            p.rx = -0.32 * k; p.open = 0.4 * k;
            p
        }
        "bump" => {
            let mut p = make_manta(a, 0.06, 1.0, 0.16, false);
            let k = bump(0.15, 0.75, t);
            p.c[2] -= 0.12 * k; p.eye = 3.0; p.open = 0.5 * k;
            p
        }
        "chase" => {
            // Brown kitty riding on Manta's back spinning in circles chasing orange & blue fish!
            let mut p = make_manta(a, 0.20, 2.0, 0.22, true);
            p.ry = a; p.rz = 0.20;
            p
        }
        "hand" => {
            let mut p = make_manta(a, 0.08, 1.0, 0.18, false);
            p.legs[1][1][1] += 0.34 + 0.10 * (a * 2.0).sin();
            p.rz = 0.12;
            p
        }
        "no" => {
            let mut p = make_manta(a, 0.06, 1.0, 0.16, false);
            p.hy = 0.45 * (a * 2.0).sin(); p.grump = 0.8;
            p
        }
        "loading" => {
            let mut p = make_manta(a, 0.10, 2.0, 0.18, false);
            p.rz = 0.10 * a.sin();
            p
        }
        "file" => {
            // Brown kitty clutching a document sheet while riding on Manta's back!
            let mut p = make_manta(a, 0.14, 2.0, 0.18, true);
            p.rx = 0.12; p.rz = 0.06 * (a * 2.0).sin();
            p
        }
        "hold" | "drag" => {
            let mut p = make_manta(a, 0.14, 2.0, 0.18, false);
            p.rx = 0.14; p.rz = 0.08 * (a * 2.0).sin();
            p
        }
        _ => make_manta(a, 0.09, 1.0, 0.16, false),
    }
}

pub fn skin_rig_key(skin: f32) -> u8 {
    ((skin + 0.5) as i32).clamp(0, 31) as u8
}

/// Evaluates the 3D pose for GPU skin ID (0..31), giving each species its own animations & signature scroll-wheel trick!
pub fn eval_skin_clip(skin: f32, name: &str, t: f32) -> Pose3D {
    let sk = (skin + 0.5) as i32;
    if let Some(p) = crate::rig_extra::eval_extra_skin_clip(sk, name, t) {
        return p;
    }
    if let Some(p) = crate::rig_meme::eval_meme_skin_clip(sk, name, t) {
        return p;
    }
    if let Some(p) = crate::rig_cute::eval_cute_skin_clip(sk, name, t) {
        return p;
    }
    if matches!(name, "nod" | "double_right" | "right_drag" | "hroll" | "corner") {
        return eval_extra_clip(sk, skin, name, t);
    }
    match sk {
        1 if name == "roll" => {
            // Orange Cat (1 Braincell): Curled chubby belly somersaulting continuously 360° chasing 3 orbiting goldfish (matches scroll direction)!
            let t = t.clamp(0.0, 1.0);
            let a = t * TAU;
            let mut p = STAND;
            p.p = [0.0, 0.42, -0.10]; p.c = [0.0, 0.46, 0.10]; p.r = [0.31, 0.30];
            p.h = [0.0, 0.54, 0.28]; p.hp = 0.52;
            p.legs = [
                [[-0.15, 0.38, 0.12], [-0.16, 0.24 + 0.08 * (a * 2.0).sin(), 0.32]],
                [[0.15, 0.38, 0.12], [0.16, 0.24 - 0.08 * (a * 2.0).sin(), 0.32]],
                [[-0.16, 0.34, -0.12], [-0.16, 0.20 - 0.08 * (a * 2.0).sin(), 0.06]],
                [[0.16, 0.34, -0.12], [0.16, 0.20 + 0.08 * (a * 2.0).sin(), 0.06]],
            ];
            p.tail = [
                [0.0, 0.42, -0.22], [0.04, 0.52, -0.32], [0.06, 0.64, -0.28],
                [0.06, 0.72, -0.14], [0.04, 0.73, 0.02], [0.02, 0.68, 0.16], [0.0, 0.60, 0.25],
            ];
            p.piv = 0.46;
            p.lift = 0.24 + 0.025 * (a * 2.0).sin();
            p.rx = a;
            p.rz = 0.14 * a.sin();
            p.eye = 2.0; p.blush = 0.92; p.open = 0.42; p.grump = 0.0; p.shadow = 0.62;
            p
        }
        2 if name == "roll" => {
            // Chinese Tom: Bamboo-hat helicopter kung-fu + 360° levitating meditation spin above a glowing Bagua ring!
            let t = t.clamp(0.0, 1.0);
            let a = t * TAU;
            let mut p = sit_pose();
            p.lift = 0.40 + 0.06 * a.sin();
            p.ry = a;
            p.rz = 0.06 * a.sin();
            p.legs[0][1] = [-0.08, 0.54, 0.34]; p.legs[1][1] = [0.08, 0.54, 0.34];
            p.eye = 2.0; p.blush = 0.85; p.grump = 0.0; p.shadow = 0.68;
            p
        }
        3 => eval_ferret_clip(name, t),
        4 => eval_kitsune_clip(name, t),
        5 => eval_manta_clip(name, t),
        6 => eval_capybara_clip(name, t),
        7 => eval_corgi_clip(name, t),
        8 => eval_bunny_clip(name, t),
        9 => eval_redpanda_clip(name, t),
        10 => eval_axolotl_clip(name, t),
        11 => eval_gojo_clip(name, t),
        12 => eval_cinna_clip(name, t),
        _ => eval_clip(name, t),
    }
}

/// 5 new mouse-driven interactive animations (direct cause-and-effect from real mouse input) for all 3D GPU species:
/// - `nod`: vertical mouse shake -> enthusiastic nodding 'YES!'
/// - `double_right`: rapid right double-click -> 2 crisp back-to-back taps at the click point
/// - `right_drag`: hold & drag right button -> brace legs and lean back pulling a taut anchor tether
/// - `hroll`: horizontal scroll / 2-finger swipe -> continuous 360° lateral roll/spin matching scroll direction
/// - `corner`: cursor tucked into a screen corner -> curl up and peek curiously left-right with '?'
fn eval_extra_clip(sk: i32, skin: f32, name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    match name {
        "nod" => {
            let mut p = eval_skin_clip(skin, "idle", 0.0);
            let nod = (a * 2.0).sin();
            let bounce = nod.abs();
            p.hp += 0.34 * nod;
            p.rx += 0.14 * nod;
            p.lift += 0.07 * bounce;
            p.eye = 2.0;
            p.blush = p.blush.max(0.88);
            match sk {
                12 => {
                    // Cinnamoroll: long wing-ears bounce up and down with every adorable nod!
                    p.fan = 0.22 + 0.42 * nod;
                    p.hr = 0.08 * nod;
                }
                11 => {
                    // Gojo Cat: confident nod peeking Six Eyes + subtle kitchen-knife wiggle!
                    p.fan = 0.55 * bounce;
                    p.ear = 0.28 * nod;
                }
                6 => {
                    // Capybara: zen calm nod keeping the tangerine balanced on its head!
                    p.hp = 0.24 * nod;
                    p.rx = 0.08 * nod;
                    p.eye = 1.0;
                }
                7 => {
                    // Corgi: bouncy nod perking its ears excitedly!
                    p.lift += 0.04 * bounce;
                    p.ear = 0.45 * bounce;
                }
                8 => {
                    // Bunny: long lop ears bobbing in rhythm with the nod!
                    p.ear = 0.65 * nod;
                    p.lift += 0.04 * bounce;
                }
                9 => {
                    // Red Panda: nodding + waving both front paws in encouragement!
                    p.legs[0][1][1] += 0.10 * bounce;
                    p.legs[1][1][1] += 0.10 * bounce;
                }
                10 => {
                    // Axolotl: bobbing afloat nodding and fluttering its pink gills!
                    p.lift += 0.05 + 0.04 * nod;
                    p.ear = 0.35 * nod;
                }
                3 => {
                    // Draco Ferret: supple noodle body bobbing in a cheeky nod!
                    p.hp = 0.36 * nod;
                    p.c[1] += 0.04 * bounce;
                }
                _ => {
                    // Black Cat / Orange Cat / Tom: crisp rhythmic nod with a happy tail wag!
                    p.hr = 0.06 * nod;
                }
            }
            p
        }
        "double_right" => {
            // 2 crisp consecutive right-click reactions right at the double-clicked point!
            let t2 = (t * 2.0).fract();
            let beat2 = bump(0.46, 0.96, t);
            let mut p = eval_skin_clip(skin, "right", t2);
            p.lift += 0.10 * beat2;
            p.blush = p.blush.max(0.95);
            match sk {
                12 => {
                    // Cinnamoroll: double right-ear 'BOP-BOP!' combo with a happy bounce!
                    p.lift += 0.04 * beat2;
                    p.eye = 2.0;
                }
                11 => {
                    // Gojo Cat: double consecutive 360° wrist knife spins + Six Eyes peek on beat 2!
                    p.fan = p.fan.max(0.75 * beat2);
                }
                _ => {
                    p.hr += 0.14 * beat2;
                    if beat2 > 0.30 { p.eye = 2.0; }
                }
            }
            p
        }
        "right_drag" => {
            // Hold & drag right button: lean back and plant feet pulling the right-drag anchor tether taut!
            let tug = (a * 2.0).sin();
            let mut p = eval_skin_clip(skin, "idle", 0.0);
            p.rx -= 0.24 + 0.06 * tug;
            p.rz = 0.12 * tug;
            p.hy = -0.10 * tug;
            p.c[2] -= 0.06;
            p.h[2] -= 0.06;
            p.legs[0][0][2] -= 0.06;
            p.legs[1][0][2] -= 0.06;
            p.legs[0][1][2] += 0.10;
            p.legs[1][1][2] += 0.10;
            p.legs[0][1][1] += 0.06 + 0.04 * tug;
            p.legs[1][1][1] += 0.06 - 0.04 * tug;
            match sk {
                12 => {
                    // Cinnamoroll: DO NOT touch `grump` (that drives the left ear) — flare wing-ears backward bracing the tether!
                    p.fan = 0.48 + 0.22 * tug;
                    p.lift = 0.14 + 0.03 * tug.abs();
                    p.blush = 1.0;
                }
                11 => {
                    // Gojo Cat: braced stance holding the knife against the taut tether + peeking Six Eyes!
                    p.ear = 0.72 + 0.16 * tug;
                    p.grump = 0.70;
                    p.fan = 0.45;
                }
                5 => {
                    p.rx = -0.18;
                    p.rz = 0.18 * tug;
                }
                _ => {
                    p.grump = 0.65;
                    p.blush = p.blush.max(0.75);
                }
            }
            p
        }
        "hroll" => {
            // Horizontal scroll / 2-finger horizontal swipe: continuous 360° lateral spin/roll matching scroll direction (orthogonal to vertical `roll`)!
            let mut p = eval_skin_clip(skin, "idle", 0.0);
            match sk {
                12 => {
                    // Cinnamoroll: vertical scroll is barrel-roll (`rz`), so horizontal scroll is a 360° wing-ear helicopter spin (`ry`)!
                    p.ry = a;
                    p.rx = 0.10;
                    p.lift = 0.22 + 0.025 * (a * 2.0).sin();
                    p.fan = 0.76 + 0.18 * (a * 2.0).sin();
                    p.eye = 2.0;
                    p.blush = 0.96;
                    p.shadow = 0.58;
                }
                11 => {
                    // Gojo Cat: vertical scroll splits Go/Jo spinning `ry`, horizontal scroll does a 360° Infinity cartwheel (`rz`) + glowing Six Eyes!
                    p.rz = a;
                    p.piv = 0.54;
                    p.lift = 0.16 + 0.025 * (a * 2.0).sin();
                    p.fan = 0.72;
                    p.ear = 0.25;
                    p.shadow = 0.62;
                }
                3 => {
                    // Draco Ferret: long body spins in a tight 360° horizontal tornado (`ry`) staying cleanly inside the frame!
                    p.ry = a;
                    p.piv = 0.56;
                    p.lift = 0.16 + 0.025 * (a * 2.0).sin();
                    p.rz = 0.14;
                    p.eye = 2.0;
                    p.shadow = 0.65;
                }
                5 => {
                    p.rz = a;
                    p.piv = 0.52;
                    p.lift = 0.18;
                    p.shadow = 0.65;
                }
                _ => {
                    // Remaining species (Black Cat, Orange Cat, Tom, Capybara, Corgi, Bunny, Red Panda, Axolotl): fun 360° sideways barrel roll (`rz`)!
                    p.rz = a;
                    p.piv = 0.56;
                    p.lift = 0.16 + 0.025 * (a * 2.0).sin();
                    p.eye = 2.0;
                    p.blush = p.blush.max(0.88);
                    p.shadow = 0.62;
                }
            }
            p
        }
        "corner" => {
            // Tucked in a screen corner: sit compactly and tilt head peeking curiously left-right with '?'!
            let mut p = eval_skin_clip(skin, "sit", t);
            p.lift = (p.lift - 0.03).max(-0.02) + 0.015 * a.sin();
            p.rx += 0.12;
            p.hy = 0.34 * a.sin();
            p.hr = 0.18 * a.sin();
            p.blush = p.blush.max(0.85);
            match sk {
                11 => {
                    // Gojo Cat: lower sunglasses slightly peeking out from the screen corner!
                    p.fan = 0.52 + 0.15 * a.sin().abs();
                    p.ear = -0.15;
                }
                12 => {
                    // Cinnamoroll (with Baby Milk riding on head from `sit`!): droop ears gently while peeking out!
                    p.fan = -0.16 + 0.14 * a.sin().abs();
                }
                _ => {}
            }
            p
        }
        _ => eval_skin_clip(skin, "idle", t),
    }
}

/// Dedicated 27-animation set for Capybara (chubby chill capybara balancing a spring-physics tangerine on its head).
pub fn eval_capybara_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const NUB: [[f32; 3]; 7] = [
        [0.0, 0.42, -0.44], [0.0, 0.42, -0.45], [0.0, 0.41, -0.46], [0.0, 0.41, -0.47],
        [0.0, 0.40, -0.48], [0.0, 0.40, -0.48], [0.0, 0.40, -0.49],
    ];
    let stand = || -> Pose3D {
        Pose3D {
            p: [0.0, 0.44, -0.28], c: [0.0, 0.48, 0.18], r: [0.335, 0.315], h: [0.0, 0.78, 0.44],
            hy: 0.0, hp: 0.02, hr: 0.0,
            legs: [
                [[-0.17, 0.36, 0.22], [-0.17, 0.075, 0.24]], [[0.17, 0.36, 0.22], [0.17, 0.075, 0.24]],
                [[-0.18, 0.34, -0.32], [-0.18, 0.075, -0.32]], [[0.18, 0.34, -0.32], [0.18, 0.075, -0.32]],
            ],
            rl: [0.125, 0.125, 0.145, 0.145], tail: NUB, grump: 0.0, blink: 0.0, eye: 0.0,
            open: 0.0, blush: 0.35, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.36, lift: 0.0, shadow: 1.12, morph: 0.0, fan: 0.0,
        }
    };
    let sit = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.34, -0.22]; p.c = [0.0, 0.66, 0.06]; p.r = [0.38, 0.32]; p.h = [0.0, 0.96, 0.34];
        p.legs = [
            [[-0.16, 0.52, 0.16], [-0.15, 0.075, 0.30]], [[0.16, 0.52, 0.16], [0.15, 0.075, 0.30]],
            [[-0.24, 0.24, -0.14], [-0.26, 0.075, 0.14]], [[0.24, 0.24, -0.14], [0.26, 0.075, 0.14]],
        ];
        p.blush = 0.55;
        p
    };
    let lie = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.28, -0.28]; p.c = [0.0, 0.30, 0.18]; p.r = [0.35, 0.32]; p.h = [0.0, 0.54, 0.48];
        p.legs = [
            [[-0.18, 0.22, 0.22], [-0.16, 0.075, 0.46]], [[0.18, 0.22, 0.22], [0.16, 0.075, 0.46]],
            [[-0.22, 0.20, -0.28], [-0.26, 0.075, -0.12]], [[0.22, 0.20, -0.28], [0.26, 0.075, -0.12]],
        ];
        p.hp = 0.08; p.blush = 0.50;
        p
    };
    let waddle = |amp: f32, lift_h: f32, fast: bool| -> Pose3D {
        let mut p = stand();
        let ph = if fast { [0.0, 0.16, 0.52, 0.68] } else { [0.0, 0.5, 0.5, 0.0] };
        for i in 0..4 {
            let (sw, lv) = stride_wave((t + ph[i]) % 1.0);
            p.legs[i][1][2] += sw * amp;
            p.legs[i][1][1] += lv * lift_h;
        }
        // Ultra-relaxed chubby waddle, tangerine bouncing softly on its head with each step
        p.rz = 0.095 * a.sin();
        let b = (a * 2.0).sin().abs();
        p.c[1] += b * if fast { 0.055 } else { 0.028 };
        p.p[1] += b * if fast { 0.045 } else { 0.022 };
        p.h[1] += b * if fast { 0.040 } else { 0.018 };
        p.fan = b * if fast { 0.16 } else { 0.06 };
        if fast { p.lift = 0.06 * b; p.rx = 0.05; }
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let br = a.sin();
            p.c[1] += 0.016 * br; p.r[0] += 0.010 * br; p.h[1] += 0.012 * br;
            p.hy = 0.10 * a.sin();
            p.ear = 0.18 * bump(0.60, 0.72, t);
            p.blink = bump(0.42, 0.56, t);
            p.fan = 0.02 * (a * 2.0).sin().abs();
            p
        }
        "walk" => waddle(0.18, 0.075, false),
        "run" => waddle(0.28, 0.115, true),
        "sit" => {
            // Ultra-zen hot-spring meditation sit + perfectly balanced tangerine
            let mut p = sit();
            let br = a.sin();
            p.c[1] += 0.018 * br; p.h[1] += 0.014 * br;
            p.eye = 1.0; p.blush = 0.75; p.morph = 1.0; // morph=1.0 enables rising hot-spring steam
            p
        }
        "lie" => { let mut p = mix(&stand(), &lie(), quintic(t)); p.blink = sm(0.55, 0.95, t); p }
        "sleep" => {
            let mut p = lie();
            let br = a.sin();
            p.c[1] += 0.018 * br; p.r[0] += 0.014 * br; p.h[1] -= 0.06; p.hp = 0.16; p.eye = 1.0; p.blush = 0.7;
            p
        }
        "wake" => {
            let mut p = mix(&lie(), &stand(), quintic(sm(0.15, 0.80, t)));
            p.open = bump(0.20, 0.55, t) * 0.65;
            p.fan = bump(0.50, 0.85, t) * 0.22;
            p
        }
        "play" => {
            // Juggling the 3D tangerine on top of its head with adorable nose boops!
            let mut p = sit();
            let bounce = (a * 2.0).sin().abs();
            let nudge = bump(0.0, 0.16, (t * 2.0) % 1.0);
            p.hp = -0.22 * nudge + 0.06 * bounce;
            p.h[1] += 0.06 * nudge;
            p.fan = 0.92 * bounce; // 3D tangerine bounces high above the head then lands right back on top!
            p.eye = 2.0; p.blush = 0.85; p.open = 0.25 * nudge;
            p.legs[0][1][1] += 0.12 * bounce; p.legs[1][1][1] += 0.12 * bounce;
            p
        }
        "left" => {
            // Left-click: steps forward & gently headbutts + taps left paw onto the cursor tip while bouncing tangerine!
            let mut p = stand();
            let k = bump(0.10, 0.80, t);
            p.rx = 0.20 * k; p.hp = 0.32 * k;
            p.legs[0][1][1] += 0.14 * bump(0.08, 0.38, t);
            p.legs[0][1][2] += 0.36 * k;
            p.fan = 0.72 * bump(0.24, 0.88, t);
            shift_z(&mut p, 0.26 * k);
            p
        }
        "right" => {
            // Right-click: leans forward tapping right paw onto cursor tip with relaxed yawn & onsen steam!
            let mut p = stand();
            let k = bump(0.10, 0.86, t);
            p.rx = 0.16 * k; p.hr = 0.24 * k; p.hp = -0.06 * k;
            p.open = 0.48 * k; p.ear = 0.58 * k; p.blush = 0.92;
            p.legs[1][1][1] += 0.10 * bump(0.08, 0.38, t);
            p.legs[1][1][2] += 0.38 * k;
            shift_z(&mut p, 0.26 * k);
            p
        }
        "both" | "double" => {
            // Double-click: hop up tossing the tangerine super high and catching it cleanly on its head!
            let mut p = stand();
            let k = bump(0.10, 0.86, t);
            p.lift = 0.28 * bump(0.08, 0.58, t);
            p.legs[0][1][2] += 0.30 * k; p.legs[1][1][2] += 0.30 * k;
            p.fan = 1.0 * bump(0.16, 0.90, t);
            p.open = 0.58 * k; p.blush = 0.95;
            p
        }
        "hold" => {
            let mut p = stand();
            p.c[1] -= 0.08; p.h[1] -= 0.08; p.p[0] = 0.06 * (a * 3.0).sin(); p.fan = 0.08 * a.sin().abs();
            p
        }
        "drag" | "file" => {
            // Capybara hugs the document / tangerine tightly with both front paws, waddling forward on hind legs!
            let mut p = stand();
            p.p = [0.0, 0.42, -0.44]; p.c = [0.0, 0.38, 0.02]; p.h = [0.0, 0.64, 0.24];
            p.hp = 0.14; p.hr = 0.08 * a.sin(); p.fan = 0.10 * (a * 2.0).sin().abs();
            p.legs[0] = [[-0.17, 0.34, 0.06], [-0.14, 0.22 + 0.04 * a.sin(), 0.42]];
            p.legs[1] = [[0.17, 0.34, 0.06], [0.14, 0.22 - 0.04 * a.sin(), 0.42]];
            for i in [2, 3] {
                let ph = a + (i - 2) as f32 * PI;
                p.legs[i][0] = [if i == 2 { -0.18 } else { 0.18 }, 0.34, -0.46];
                p.legs[i][1] = [if i == 2 { -0.18 } else { 0.18 }, 0.075 + ph.sin().max(0.0) * 0.09, -0.46 + ph.cos() * 0.14];
            }
            p
        }
        "roll" => {
            // Capybara: Soaking in a wooden Onsen hot-spring tub with a 360° SWIRLING VORTEX (ry = a) super chill + 2 orbiting tangerines!
            let mut p = sit();
            p.c[1] -= 0.12; p.p[1] -= 0.10; p.h[1] -= 0.10;
            p.lift = 0.05 + 0.03 * (a * 2.0).sin();
            p.ry = a;
            p.rz = 0.07 * a.sin();
            p.hr = -0.05 * a.sin();
            p.eye = 2.0; p.blush = 0.95; p.fan = 0.14 * (a * 2.0).sin().abs(); p.morph = 1.0;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.12, 0.82, t);
            p.lift = 0.32 * k; p.rx = -0.14 * k; p.fan = 0.55 * bump(0.20, 0.92, t); p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = sit();
            p.eye = 2.0; p.blush = 0.95; p.rz = 0.10 * (a * 2.0).sin(); p.hy = 0.18 * a.sin();
            p.fan = 0.14 * (a * 2.0).sin().abs();
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.eye = 3.0; p.rz = 0.24 * (a * 3.0).sin(); p.hr = 0.28 * (a * 2.0).cos();
            p.fan = 0.32 * (a * 3.0).sin().abs(); p.open = 0.45;
            p
        }
        "rage" => {
            // Even when provoked, keeps its deadpan zen face — only puffs cheeks and shivers slightly!
            let mut p = stand();
            let k = bump(0.08, 0.90, t);
            p.r[0] += 0.055 * k; p.r[1] += 0.055 * k;
            p.grump = 0.9 * k; p.blush = 0.95; p.fan = 0.25 * (a * 6.0).sin().abs() * k;
            p.rz = 0.06 * (a * 8.0).sin() * k;
            p
        }
        "meow" => {
            let mut p = sit();
            let k = bump(0.12, 0.82, t);
            p.open = 0.55 * k; p.hp = -0.15 * k; p.fan = 0.28 * k; p.blush = 0.85;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = bump(0.0, 0.82, t);
            p.rx = -0.22 * k; p.c[1] -= 0.08 * k; p.fan = 0.42 * k; p.open = 0.4 * k;
            p
        }
        "bump" => {
            let mut p = stand();
            let k = bump(0.10, 0.78, t);
            p.c[2] -= 0.14 * k; p.eye = 3.0; p.open = 0.65 * k; p.fan = 0.62 * k;
            p
        }
        "chase" => { let mut p = waddle(0.24, 0.09, true); p.ry = a; p.rz = 0.14; p }
        "hand" => {
            let mut p = sit();
            p.legs[1][1] = [0.24, 0.62 + 0.08 * (a * 2.0).sin(), 0.46];
            p.hy = -0.14; p.blush = 0.7;
            p
        }
        "no" => { let mut p = sit(); p.hy = 0.34 * (a * 2.0).sin(); p.grump = 0.5; p }
        "loading" => { let mut p = sit(); p.hr = 0.12 * a.sin(); p.fan = 0.16 * (a * 2.0).sin().abs(); p }
        _ => stand(),
    }
}

/// Dedicated 27-animation set for Corgi (stubby legs, wiggly loaf butt, happy pink tongue, belly-flat sploot sleep).
pub fn eval_corgi_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const NUB: [[f32; 3]; 7] = [
        [0.0, 0.48, -0.52], [0.0, 0.50, -0.56], [0.0, 0.52, -0.59], [0.0, 0.53, -0.61],
        [0.0, 0.54, -0.62], [0.0, 0.55, -0.63], [0.0, 0.56, -0.64],
    ];
    let stand = || -> Pose3D {
        Pose3D {
            p: [0.0, 0.40, -0.36], c: [0.0, 0.44, 0.24], r: [0.285, 0.275], h: [0.0, 0.78, 0.46],
            hy: 0.0, hp: -0.02, hr: 0.0,
            legs: [
                [[-0.15, 0.30, 0.26], [-0.15, 0.075, 0.28]], [[0.15, 0.30, 0.26], [0.15, 0.075, 0.28]],
                [[-0.16, 0.28, -0.36], [-0.16, 0.075, -0.36]], [[0.16, 0.28, -0.36], [0.16, 0.075, -0.36]],
            ],
            rl: [0.125, 0.125, 0.145, 0.145], tail: NUB, grump: 0.0, blink: 0.0, eye: 0.0,
            open: 0.0, blush: 0.45, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.36, lift: 0.0, shadow: 1.08, morph: 0.0, fan: 0.55,
        }
    };
    let sit = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.32, -0.26]; p.c = [0.0, 0.66, 0.08]; p.r = [0.34, 0.28]; p.h = [0.0, 0.98, 0.32];
        p.legs = [
            [[-0.14, 0.52, 0.18], [-0.13, 0.075, 0.30]], [[0.14, 0.52, 0.18], [0.13, 0.075, 0.30]],
            [[-0.22, 0.20, -0.16], [-0.25, 0.075, 0.10]], [[0.22, 0.20, -0.16], [0.25, 0.075, 0.10]],
        ];
        p.fan = 0.85; p.blush = 0.6;
        p
    };
    // Signature Corgi SPLOOT lie-down: both hind legs stretched straight back behind the loaf butt!
    let sploot = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.22, -0.34]; p.c = [0.0, 0.24, 0.22]; p.r = [0.295, 0.275]; p.h = [0.0, 0.48, 0.48];
        p.legs = [
            [[-0.16, 0.18, 0.26], [-0.15, 0.075, 0.56]], [[0.16, 0.18, 0.26], [0.15, 0.075, 0.56]],
            [[-0.15, 0.18, -0.44], [-0.16, 0.075, -0.78]], [[0.15, 0.18, -0.44], [0.16, 0.075, -0.78]],
        ];
        p.hp = 0.12; p.fan = 0.35;
        p
    };
    let trot = |amp: f32, lift_h: f32, fast: bool| -> Pose3D {
        let mut p = stand();
        let ph = if fast { [0.0, 0.14, 0.50, 0.64] } else { [0.0, 0.5, 0.5, 0.0] };
        for i in 0..4 {
            let (sw, lv) = stride_wave((t + ph[i]) % 1.0);
            p.legs[i][1][2] += sw * amp;
            p.legs[i][1][1] += lv * lift_h;
        }
        // CORGI SIGNATURE: vigorous side-to-side loaf-butt wiggle + happy pink tongue wagging while running!
        let wiggle = a.sin();
        p.p[0] = wiggle * if fast { 0.13 } else { 0.10 };
        p.rz = -wiggle * if fast { 0.11 } else { 0.085 };
        for pt in &mut p.tail { pt[0] += wiggle * 0.16; }
        let b = (a * 2.0).sin().abs();
        p.c[1] += b * if fast { 0.065 } else { 0.030 };
        p.p[1] += b * if fast { 0.075 } else { 0.035 };
        p.h[1] += b * if fast { 0.045 } else { 0.020 };
        p.ear = 0.24 * b;
        p.fan = 1.0; // happy panting tongue out while running
        if fast { p.lift = 0.09 * b; p.rx = 0.07; }
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let pant = (a * 3.0).sin();
            p.c[1] += 0.016 * pant; p.h[1] += 0.012 * pant;
            p.fan = 0.78 + 0.18 * pant; // cute panting with tongue out
            let wag = (a * 4.0).sin();
            p.p[0] = 0.035 * wag;
            for pt in &mut p.tail { pt[0] += 0.08 * wag; }
            p.ear = 0.18 * bump(0.55, 0.70, t);
            p.blink = bump(0.45, 0.56, t);
            p
        }
        "walk" => trot(0.22, 0.085, false),
        "run" => trot(0.32, 0.13, true),
        "sit" => {
            let mut p = sit();
            let pant = (a * 3.0).sin();
            p.c[1] += 0.018 * pant; p.hr = 0.18 * a.sin(); p.ear = 0.16 * pant.abs();
            p.fan = 0.88 + 0.12 * pant;
            p
        }
        "lie" => { let mut p = mix(&stand(), &sploot(), quintic(t)); p.blink = sm(0.6, 0.95, t); p }
        "sleep" => {
            let mut p = sploot();
            let br = a.sin();
            p.c[1] += 0.016 * br; p.h[1] -= 0.08; p.hp = 0.20; p.hr = -0.14; p.eye = 1.0; p.fan = 0.0;
            p
        }
        "wake" => {
            // Doggy play-bow wake-up stretch (butt high up, chest low, both front legs stretched forward!)
            let mut p = stand();
            let bow = bump(0.18, 0.72, t);
            p.c[1] -= 0.16 * bow; p.h[1] -= 0.18 * bow; p.p[1] += 0.12 * bow;
            p.legs[0][1][2] += 0.26 * bow; p.legs[1][1][2] += 0.26 * bow;
            p.open = 0.7 * bump(0.25, 0.60, t); p.fan = 0.9;
            p
        }
        "play" => {
            // Excitedly chasing a bouncing tennis ball: play-bow + pounce + frantic butt wiggle!
            let mut p = stand();
            let hop = (a * 2.0).sin().abs();
            let sway = (a * 2.0).sin();
            p.p[0] = 0.14 * sway; p.c[1] -= 0.10 * (1.0 - hop); p.p[1] += 0.08 * (1.0 - hop);
            p.lift = 0.18 * hop; p.hy = 0.35 * sway; p.fan = 1.0; p.eye = 2.0; p.blush = 0.85;
            p.legs[0][1][1] += 0.18 * hop; p.legs[1][1][1] += 0.18 * hop;
            p
        }
        "left" => {
            // Left-click: lunges forward & boops left paw directly onto the cursor tip!
            let mut p = stand();
            let k = bump(0.10, 0.80, t);
            p.rx = 0.20 * k; p.hp = 0.18 * k;
            p.legs[0][1][1] += 0.20 * bump(0.08, 0.38, t);
            p.legs[0][1][2] += 0.38 * k;
            p.fan = 1.0; p.eye = if k > 0.3 { 2.0 } else { 0.0 };
            shift_z(&mut p, 0.26 * k);
            p
        }
        "right" => {
            // Right-click: leans forward tapping right paw onto cursor tip + EXCLUSIVE CORGI LOAF-BUTT WIGGLE!
            let mut p = stand();
            let k = bump(0.06, 0.88, t);
            let wag = (a * 4.0).sin();
            p.ry = 0.34 * k; p.rx = 0.14 * k;
            p.p[0] += 0.16 * wag * k;
            p.rz = 0.18 * wag * k;
            p.hr = -0.18 * k;
            p.legs[1][1][2] += 0.36 * k;
            p.fan = 1.0; p.eye = 2.0; p.blush = 0.96;
            shift_z(&mut p, 0.26 * k);
            p
        }
        "both" | "double" => {
            // Double-click: sky-high Zoomie leap + happy bark with tongue out!
            let mut p = stand();
            let k = bump(0.08, 0.86, t);
            p.lift = 0.38 * bump(0.06, 0.62, t);
            p.rx = -0.22 * bump(0.06, 0.42, t) + 0.22 * bump(0.42, 0.84, t);
            p.legs[0][1][2] += 0.36 * k; p.legs[1][1][2] += 0.36 * k;
            p.open = 0.72 * k; p.fan = 1.0; p.eye = 2.0;
            p.shadow = 1.0 - 0.45 * k;
            p
        }
        "hold" => {
            // Iconic Corgi play-bow stance ready to pounce!
            let mut p = stand();
            p.c[1] -= 0.14; p.h[1] -= 0.14; p.p[1] += 0.10;
            p.p[0] = 0.12 * (a * 3.0).sin(); p.fan = 1.0; p.ear = 0.25;
            p
        }
        "drag" | "file" => {
            // Corgi tugging a bone / carrying a document with both front paws, loaf butt wagging happily behind!
            let mut p = stand();
            p.p = [0.07 * a.sin(), 0.40, -0.46]; p.c = [0.0, 0.34, 0.04]; p.h = [0.0, 0.62, 0.24];
            p.hp = 0.12; p.hr = 0.09 * a.sin(); p.fan = if name == "file" { 0.0 } else { 0.85 };
            p.legs[0] = [[-0.15, 0.28, 0.08], [-0.12, 0.20 + 0.04 * a.sin(), 0.44]];
            p.legs[1] = [[0.15, 0.28, 0.08], [0.12, 0.20 - 0.04 * a.sin(), 0.44]];
            for i in [2, 3] {
                let ph = a + (i - 2) as f32 * PI;
                p.legs[i][0] = [if i == 2 { -0.16 } else { 0.16 }, 0.28, -0.48];
                p.legs[i][1] = [if i == 2 { -0.16 } else { 0.16 }, 0.075 + ph.sin().max(0.0) * 0.10, -0.48 + ph.cos() * 0.15];
            }
            p
        }
        "roll" => {
            // Corgi: 360° SKATEBOARD KICK-SPIN (ry = a)! Cool crouched stance, 3D skateboard & loaf butt spinning in sync with scroll!
            let mut p = stand();
            let carve = a.sin();
            p.lift = 0.28 + 0.025 * (a * 2.0).sin();
            p.ry = a;
            p.rz = 0.12 * carve;
            p.rx = -0.07;
            p.c[1] -= 0.04; p.h[1] -= 0.03;
            p.ear = 0.55 + 0.12 * carve.abs();
            p.fan = 1.0; p.eye = 2.0; p.blush = 0.92; p.shadow = 0.80;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.10, 0.82, t);
            p.lift = 0.36 * k; p.rx = -0.18 * k; p.ear = 0.45 * k; p.fan = 1.0; p.eye = 2.0;
            p
        }
        "purr" => {
            // Overjoyed turbo loaf-butt wiggle + happy ^ ^ eyes
            let mut p = sit();
            let wag = (a * 5.0).sin();
            p.p[0] = 0.10 * wag; p.rz = 0.10 * wag; p.eye = 2.0; p.blush = 0.95; p.fan = 1.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.eye = 3.0; p.rz = 0.26 * (a * 3.0).sin(); p.hr = 0.30 * (a * 2.0).cos(); p.fan = 1.0;
            p
        }
        "rage" => {
            let mut p = stand();
            let bark = bump(0.12, 0.42, t) + bump(0.52, 0.82, t);
            p.c[1] += 0.08 * bark; p.h[2] += 0.10 * bark; p.open = 0.92 * bark;
            p.grump = 0.95; p.ear = -0.25; p.fan = 0.0;
            p
        }
        "meow" => {
            let mut p = sit();
            let bark = bump(0.15, 0.78, t);
            p.hp = -0.24 * bark; p.open = 0.85 * bark; p.fan = 0.2; p.ear = 0.3 * bark;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = bump(0.0, 0.82, t);
            p.rx = -0.26 * k; p.c[1] -= 0.10 * k; p.ear = 0.55 * k; p.fan = 1.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let k = bump(0.10, 0.78, t);
            p.c[2] -= 0.15 * k; p.eye = 3.0; p.open = 0.55 * k; p.ear = -0.35 * k;
            p
        }
        "chase" => { let mut p = trot(0.28, 0.10, true); p.ry = a; p.rz = 0.18; p }
        "hand" => {
            let mut p = sit();
            p.legs[1][1] = [0.22, 0.68 + 0.08 * (a * 2.0).sin(), 0.46];
            p.hr = 0.16; p.fan = 1.0;
            p
        }
        "no" => { let mut p = sit(); p.hy = 0.40 * (a * 2.0).sin(); p.grump = 0.7; p.fan = 0.0; p }
        "loading" => { let mut p = sit(); p.hr = 0.22 * a.sin(); p.ear = 0.25 * (a * 2.0).sin(); p }
        _ => stand(),
    }
}

/// Dedicated 27-animation set for Lop Bunny (Holland Lop: springy hops, fluttering lop ears, 2-paw face wash, hind-foot thump).
pub fn eval_bunny_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const PUFF: [[f32; 3]; 7] = [
        [0.0, 0.34, -0.44], [0.0, 0.34, -0.45], [0.0, 0.35, -0.46], [0.0, 0.35, -0.47],
        [0.0, 0.35, -0.48], [0.0, 0.35, -0.48], [0.0, 0.35, -0.49],
    ];
    let stand = || -> Pose3D {
        Pose3D {
            p: [0.0, 0.38, -0.22], c: [0.0, 0.50, 0.14], r: [0.345, 0.275], h: [0.0, 0.84, 0.30],
            hy: 0.0, hp: 0.02, hr: 0.0,
            legs: [
                [[-0.13, 0.40, 0.18], [-0.12, 0.075, 0.24]], [[0.13, 0.40, 0.18], [0.12, 0.075, 0.24]],
                [[-0.20, 0.26, -0.20], [-0.21, 0.075, -0.10]], [[0.20, 0.26, -0.20], [0.21, 0.075, -0.10]],
            ],
            rl: [0.105, 0.105, 0.155, 0.155], tail: PUFF, grump: 0.0, blink: 0.0, eye: 0.0,
            open: 0.0, blush: 0.65, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.36, lift: 0.0, shadow: 1.0, morph: 0.0, fan: 0.0,
        }
    };
    let sit = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.34, -0.18]; p.c = [0.0, 0.62, 0.06]; p.r = [0.36, 0.28]; p.h = [0.0, 0.96, 0.24];
        p.legs[0][1] = [-0.10, 0.44, 0.34]; p.legs[1][1] = [0.10, 0.44, 0.34];
        p.blush = 0.78;
        p
    };
    // 'Bunny loaf' sleep pose: curled up round like a mochi ball!
    let loaf = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.28, -0.16]; p.c = [0.0, 0.30, 0.14]; p.r = [0.365, 0.32]; p.h = [0.0, 0.56, 0.34];
        p.legs = [
            [[-0.14, 0.20, 0.14], [-0.10, 0.075, 0.22]], [[0.14, 0.20, 0.14], [0.10, 0.075, 0.22]],
            [[-0.22, 0.18, -0.16], [-0.20, 0.075, -0.06]], [[0.22, 0.18, -0.16], [0.20, 0.075, -0.06]],
        ];
        p.hp = 0.12; p.blush = 0.75;
        p
    };
    // BUNNY SIGNATURE: synchronized springy 2-leg hop-hop + long lop ears flying out from inertia!
    let bunny_hop = |height: f32, stretch: f32| -> Pose3D {
        let mut p = stand();
        // 0..0.18: crouch anticipation; 0.18..0.76: airborne arc; 0.76..1.0: soft landing
        let air = bump(0.14, 0.80, t);
        let sq = bump(0.0, 0.20, t) + bump(0.76, 1.0, t) * 0.7;
        p.lift = height * air;
        p.c[1] -= 0.08 * sq; p.p[1] -= 0.06 * sq; p.h[1] -= 0.07 * sq;
        p.r[0] += 0.035 * sq - 0.025 * air; p.r[1] += 0.025 * sq - 0.020 * air;
        p.c[2] += stretch * air; p.p[2] -= stretch * 0.8 * air;
        p.rx = if t < 0.48 { -0.22 * air } else { 0.18 * air };
        // Front paws reach forward, hind legs kick out behind while airborne
        p.legs[0][1][2] += 0.26 * air; p.legs[1][1][2] += 0.26 * air;
        p.legs[0][1][1] += 0.12 * air; p.legs[1][1][1] += 0.12 * air;
        p.legs[2][1][2] -= 0.30 * air; p.legs[3][1][2] -= 0.30 * air;
        p.legs[2][1][1] += 0.08 * air; p.legs[3][1][1] += 0.08 * air;
        // Lop ears flare wide outward during the jump and sway softly on landing!
        p.fan = (air * 0.95 + sq * 0.20).clamp(0.0, 1.0);
        p
    };
    match name {
        "idle" => {
            // Gentle breathing idle + periodic adorable 2-paw face washing!
            let mut p = stand();
            let wash = bump(0.55, 0.92, t);
            let rub = (t * TAU * 7.0).sin() * wash;
            p.c[1] += 0.018 * a.sin() + 0.08 * wash;
            p.h[1] += 0.014 * a.sin() + 0.08 * wash;
            p.hp = 0.20 * wash;
            p.legs[0][1] = [lerp(-0.12, -0.14, wash), lerp(0.075, 0.72 + 0.06 * rub, wash), lerp(0.24, 0.46, wash)];
            p.legs[1][1] = [lerp(0.12, 0.14, wash), lerp(0.075, 0.72 - 0.06 * rub, wash), lerp(0.24, 0.46, wash)];
            p.fan = 0.14 * wash + 0.05 * (a * 2.0).sin().abs();
            p.blink = bump(0.20, 0.30, t).max(wash * 0.85);
            p
        }
        "walk" => bunny_hop(0.20, 0.08),
        "run" => bunny_hop(0.36, 0.15),
        "sit" => {
            let mut p = sit();
            let br = a.sin();
            p.c[1] += 0.016 * br; p.hr = 0.16 * a.sin(); p.fan = 0.12 * br.abs();
            p.blink = bump(0.45, 0.56, t);
            p
        }
        "lie" => { let mut p = mix(&stand(), &loaf(), quintic(t)); p.blink = sm(0.55, 0.95, t); p }
        "sleep" => {
            let mut p = loaf();
            let br = a.sin();
            p.c[1] += 0.018 * br; p.r[0] += 0.015 * br; p.eye = 1.0; p.fan = 0.0;
            p
        }
        "wake" => {
            let mut p = mix(&loaf(), &stand(), quintic(sm(0.15, 0.75, t)));
            p.lift = 0.14 * bump(0.60, 0.95, t);
            p.fan = 0.65 * bump(0.55, 0.95, t);
            p.open = 0.5 * bump(0.20, 0.52, t);
            p
        }
        "play" => {
            // Bouncing playfully to catch mini strawberries & carrots with fluttering lop ears!
            let mut p = bunny_hop(0.26, 0.09);
            p.hy = 0.36 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 0.9; p.fan = (0.35 + 0.65 * (a * 2.0).sin().abs()).min(1.0);
            p
        }
        "hop" => {
            // BINKY JUMP: famous joyful midair twist leap of a super-happy bunny!
            let mut p = bunny_hop(0.46, 0.14);
            let air = bump(0.15, 0.85, t);
            p.ry = 0.65 * (a * 2.0).sin() * air;
            p.rz = 0.25 * a.sin() * air;
            p.fan = 1.0; p.eye = 2.0; p.blush = 0.95;
            p
        }
        "left" => {
            // Left-click: hops forward booping LEFT paw right onto the cursor tip + lop-ear pop!
            let mut p = stand();
            let k = bump(0.10, 0.80, t);
            p.rx = 0.22 * k; p.hr = 0.14 * k;
            p.legs[0][1][1] += 0.20 * bump(0.08, 0.38, t);
            p.legs[0][1][2] += 0.36 * k;
            p.fan = 0.78 * k; p.eye = if k > 0.3 { 2.0 } else { 0.0 };
            shift_z(&mut p, 0.30 * k);
            p
        }
        "right" => {
            // Right-click: hops forward tapping right paw onto cursor tip + signature bunny hind-foot 'THUMP!'!
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            let stomp = bump(0.28, 0.72, t);
            p.lift = 0.14 * bump(0.06, 0.36, t);
            p.rx = 0.16 * stomp - 0.16 * bump(0.06, 0.32, t); p.hp = 0.10 * stomp;
            p.legs[1][1][2] += 0.34 * stomp;
            p.legs[3][1][1] += 0.18 * bump(0.06, 0.36, t);
            p.legs[3][1][2] += 0.20 * stomp;
            p.fan = 0.88 * k; p.blush = 1.0; p.grump = 0.45 * k;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "both" | "double" => {
            // Double-click: joyful midair twisting 'BINKY JUMP' flaring both ears wide!
            let mut p = bunny_hop(0.42, 0.16);
            let k = bump(0.08, 0.88, t);
            p.rz = 0.38 * (a * 2.0).sin() * k;
            p.ry = 0.55 * (a * 2.0).sin() * k;
            p.open = 0.52 * k; p.fan = 1.0; p.eye = 2.0; p.blush = 1.0;
            p
        }
        "hold" => {
            let mut p = stand();
            p.c[1] -= 0.10; p.h[1] -= 0.10; p.p[0] = 0.07 * (a * 3.0).sin(); p.fan = 0.30;
            p
        }
        "drag" | "file" => {
            // Lop Bunny hugging a carrot / document with both front paws, hopping along adorably!
            let mut p = stand();
            let hop = (a * 2.0).sin().abs();
            p.p = [0.0, 0.36, -0.34]; p.c = [0.0, 0.42, 0.04]; p.h = [0.0, 0.72, 0.20];
            p.lift = 0.10 * hop; p.hr = 0.08 * a.sin(); p.fan = 0.28 * hop;
            p.legs[0] = [[-0.13, 0.36, 0.08], [-0.11, 0.26 + 0.05 * a.sin(), 0.42]];
            p.legs[1] = [[0.13, 0.36, 0.08], [0.11, 0.26 - 0.05 * a.sin(), 0.42]];
            for i in [2, 3] {
                p.legs[i][0] = [if i == 2 { -0.20 } else { 0.20 }, 0.26, -0.32];
                p.legs[i][1] = [if i == 2 { -0.21 } else { 0.21 }, 0.075 + 0.08 * hop, -0.22 - 0.14 * hop];
            }
            p
        }
        "roll" => {
            // Lop Bunny: LOP-EAR HELICOPTER! Spreads both long ears spinning like rotors lifting off amid cherry blossoms!
            let mut p = sit();
            p.lift = 0.46 + 0.06 * (a * 2.0).sin();
            p.ry = a;
            p.rz = 0.06 * a.sin();
            p.fan = 1.25 + 0.10 * (a * 4.0).sin();
            p.legs[2][1][1] += 0.10; p.legs[3][1][1] += 0.10;
            p.eye = 2.0; p.blush = 0.95; p.shadow = 0.62;
            p
        }
        "purr" => {
            let mut p = sit();
            p.eye = 2.0; p.blush = 0.95; p.rz = 0.12 * (a * 2.0).sin(); p.fan = 0.40 * (a * 2.0).sin().abs();
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.eye = 3.0; p.rz = 0.28 * (a * 3.0).sin(); p.fan = 0.85; p.open = 0.4;
            p
        }
        "rage" => {
            // ANGRY BUNNY SIGNATURE: Heavy hind-foot THUMP! + puffed cheeks!
            let mut p = stand();
            let thump = bump(0.12, 0.38, t) + bump(0.54, 0.80, t);
            p.legs[2][1][1] += 0.26 * bump(0.05, 0.24, t) + 0.26 * bump(0.46, 0.66, t);
            p.lift = 0.10 * thump; p.grump = 0.95; p.fan = 0.72 * thump; p.blush = 0.9;
            p
        }
        "meow" => {
            let mut p = sit();
            let k = bump(0.14, 0.80, t);
            p.lift = 0.16 * k; p.fan = 0.88 * k; p.open = 0.5 * k; p.eye = 2.0;
            p
        }
        "skid" => {
            let mut p = stand();
            let k = bump(0.0, 0.82, t);
            p.rx = -0.24 * k; p.c[1] -= 0.08 * k; p.fan = 0.92 * k;
            p
        }
        "bump" => {
            let mut p = stand();
            let k = bump(0.10, 0.78, t);
            p.c[2] -= 0.15 * k; p.eye = 3.0; p.fan = 0.95 * k; p.open = 0.5 * k;
            p
        }
        "chase" => { let mut p = bunny_hop(0.24, 0.08); p.ry = a; p.rz = 0.16; p }
        "hand" => {
            let mut p = sit();
            p.legs[1][1] = [0.22, 0.72 + 0.08 * (a * 2.0).sin(), 0.44];
            p.fan = 0.35; p.hr = 0.15;
            p
        }
        "no" => { let mut p = sit(); p.hy = 0.42 * (a * 2.0).sin(); p.fan = 0.55; p.grump = 0.6; p }
        "loading" => { let mut p = sit(); p.hr = 0.18 * a.sin(); p.fan = 0.28 * (a * 2.0).sin().abs(); p }
        _ => stand(),
    }
}

/// Dedicated 27-animation set for Red Panda (fluffy orange-brown ringed tail + iconic upright 2-paw 'threat' pose!).
pub fn eval_redpanda_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const RP_TAIL: [[f32; 3]; 7] = [
        [0.0, 0.42, -0.40], [0.0, 0.39, -0.60], [0.01, 0.42, -0.78], [0.03, 0.50, -0.94],
        [0.05, 0.62, -1.04], [0.07, 0.74, -1.08], [0.08, 0.84, -1.04],
    ];
    let stand = || -> Pose3D {
        Pose3D {
            p: [0.0, 0.44, -0.30], c: [0.0, 0.50, 0.20], r: [0.295, 0.275], h: [0.0, 0.86, 0.40],
            hy: 0.0, hp: 0.02, hr: 0.0,
            legs: [
                [[-0.15, 0.38, 0.22], [-0.15, 0.075, 0.26]], [[0.15, 0.38, 0.22], [0.15, 0.075, 0.26]],
                [[-0.17, 0.36, -0.32], [-0.17, 0.075, -0.34]], [[0.17, 0.36, -0.32], [0.17, 0.075, -0.34]],
            ],
            rl: [0.135, 0.135, 0.155, 0.155], tail: RP_TAIL, grump: 0.0, blink: 0.0, eye: 0.0,
            open: 0.0, blush: 0.45, ear: 0.0, rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.40, lift: 0.0, shadow: 1.06, morph: 0.0, fan: 0.0,
        }
    };
    let sit = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.36, -0.22]; p.c = [0.0, 0.72, 0.06]; p.r = [0.36, 0.28]; p.h = [0.0, 1.06, 0.26];
        p.legs = [
            [[-0.15, 0.58, 0.14], [-0.14, 0.38, 0.36]], [[0.15, 0.58, 0.14], [0.14, 0.38, 0.36]],
            [[-0.22, 0.24, -0.14], [-0.26, 0.075, 0.16]], [[0.22, 0.24, -0.14], [0.26, 0.075, 0.16]],
        ];
        p.tail = [
            [0.0, 0.22, -0.38], [0.18, 0.16, -0.52], [0.38, 0.15, -0.54], [0.56, 0.15, -0.45],
            [0.66, 0.17, -0.30], [0.68, 0.20, -0.14], [0.62, 0.23, 0.00],
        ];
        p
    };
    // REAL-LIFE SIGNATURE RED PANDA MOVE: Standing bolt upright on hind legs with BOTH ARMS RAISED HIGH to 'intimidate' (actually unbearably cute!)
    let tpose_threat = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.42, -0.18]; p.c = [0.0, 0.92, -0.02]; p.r = [0.33, 0.29]; p.h = [0.0, 1.30, 0.08];
        p.legs = [
            [[-0.18, 0.90, 0.04], [-0.46, 1.36, 0.18]], [[0.18, 0.90, 0.04], [0.46, 1.36, 0.18]],
            [[-0.18, 0.32, -0.16], [-0.20, 0.075, 0.06]], [[0.18, 0.32, -0.16], [0.20, 0.075, 0.06]],
        ];
        p.tail = [[0.0, 0.24, -0.38], [0.06, 0.20, -0.58], [0.16, 0.20, -0.78], [0.26, 0.24, -0.94], [0.34, 0.32, -1.04], [0.38, 0.42, -1.06], [0.36, 0.52, -1.02]];
        p.blush = 0.85; p.open = 0.65;
        p
    };
    // Curled up asleep using its giant ringed tail wrapped across its nose as a blanket!
    let blanket_sleep = || -> Pose3D {
        let mut p = stand();
        p.p = [0.0, 0.28, -0.22]; p.c = [0.0, 0.30, 0.16]; p.r = [0.34, 0.30]; p.h = [0.06, 0.48, 0.38];
        p.hp = 0.20; p.hr = -0.15; p.hy = 0.20; p.eye = 1.0;
        p.legs = [
            [[-0.16, 0.20, 0.16], [-0.14, 0.075, 0.40]], [[0.16, 0.20, 0.16], [0.14, 0.075, 0.40]],
            [[-0.22, 0.20, -0.22], [-0.26, 0.075, -0.02]], [[0.22, 0.20, -0.22], [0.26, 0.075, -0.02]],
        ];
        p.tail = [[0.0, 0.24, -0.44], [0.30, 0.24, -0.48], [0.54, 0.26, -0.30], [0.60, 0.28, 0.00], [0.52, 0.30, 0.28], [0.34, 0.32, 0.48], [0.10, 0.32, 0.56]];
        p
    };
    let bound = |amp: f32, lift_h: f32, fast: bool| -> Pose3D {
        let mut p = stand();
        let ph = if fast { [0.0, 0.12, 0.50, 0.62] } else { [0.0, 0.5, 0.5, 0.0] };
        for i in 0..4 {
            let (sw, lv) = stride_wave((t + ph[i]) % 1.0);
            p.legs[i][1][2] += sw * amp;
            p.legs[i][1][1] += lv * lift_h;
        }
        let b = (a * 2.0).sin().abs();
        p.c[1] += b * if fast { 0.08 } else { 0.035 };
        p.p[1] += b * if fast { 0.07 } else { 0.030 };
        p.h[1] += b * if fast { 0.05 } else { 0.020 };
        for (i, q) in p.tail.iter_mut().enumerate().skip(1) {
            let f = i as f32 / 6.0;
            q[0] += (a - f * 2.2).sin() * 0.22 * f;
            q[1] += (a * 2.0 - f * 2.0).cos() * 0.08 * f;
        }
        if fast { p.lift = 0.12 * b; p.rx = 0.08; }
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let br = a.sin();
            p.c[1] += 0.016 * br; p.h[1] += 0.012 * br;
            for (i, q) in p.tail.iter_mut().enumerate().skip(1) {
                let f = i as f32 / 6.0;
                q[0] += (a - f * 1.8).sin() * 0.18 * f;
            }
            p.blink = bump(0.45, 0.56, t);
            p
        }
        "walk" => bound(0.24, 0.10, false),
        "run" => bound(0.36, 0.16, true),
        "sit" => {
            let mut p = sit();
            let br = a.sin();
            p.c[1] += 0.018 * br; p.hr = 0.14 * a.sin();
            p.legs[0][1][1] += 0.03 * br; p.legs[1][1][1] += 0.03 * br;
            p.blink = bump(0.48, 0.58, t);
            p
        }
        "lie" => { let mut p = mix(&stand(), &blanket_sleep(), quintic(t)); p.eye = if t > 0.65 { 1.0 } else { 0.0 }; p }
        "sleep" => {
            let mut p = blanket_sleep();
            let br = a.sin();
            p.c[1] += 0.018 * br; p.r[0] += 0.014 * br;
            p
        }
        "wake" => {
            let mut p = mix(&blanket_sleep(), &stand(), quintic(sm(0.15, 0.80, t)));
            p.open = 0.6 * bump(0.25, 0.58, t);
            p
        }
        "play" => {
            // Standing on 2 legs batting at falling red autumn maple leaves!
            let mut p = mix(&sit(), &tpose_threat(), 0.72);
            let reach = (a * 2.0).sin();
            p.legs[0][1][1] += 0.18 * reach.max(0.0);
            p.legs[1][1][1] += 0.18 * (-reach).max(0.0);
            p.hy = 0.30 * reach; p.hp = -0.22; p.eye = 2.0; p.blush = 0.88; p.open = 0.25;
            p
        }
        "rage" => {
            // ICONIC MOVE: Standing upright on 2 legs raising both paws to 'intimidate' while swaying adorably!
            let k = sm(0.05, 0.18, t) * (1.0 - sm(0.86, 0.98, t));
            let mut p = mix(&stand(), &tpose_threat(), k);
            p.rz = 0.14 * (a * 4.0).sin() * k;
            p.legs[0][1][1] += 0.08 * (a * 6.0).sin() * k;
            p.legs[1][1][1] -= 0.08 * (a * 6.0).sin() * k;
            p.grump = 0.55 * k;
            p
        }
        "double" | "both" => {
            // Double-click: Pop upright on hind legs raising both paws in a mighty RAWR! + hop!
            let k = bump(0.10, 0.86, t);
            let mut p = mix(&stand(), &tpose_threat(), k * 0.96);
            p.lift = 0.24 * bump(0.12, 0.58, t);
            p
        }
        "left" => {
            // Left-click: lunges forward & swipes LEFT paw directly onto the cursor tip scattering maple leaves!
            let mut p = stand();
            let k = bump(0.10, 0.82, t);
            p.rx = 0.22 * k; p.rz = 0.16 * k;
            p.legs[0][1][1] += 0.22 * bump(0.08, 0.38, t);
            p.legs[0][1][2] += 0.38 * k;
            shift_z(&mut p, 0.26 * k);
            p
        }
        "right" => {
            // Right-click: lunges forward half-rearing & taps RIGHT paw right onto the cursor tip!
            let k = bump(0.08, 0.86, t);
            let mut p = mix(&stand(), &tpose_threat(), k * 0.45);
            p.rx = 0.20 * k; p.hr = 0.18 * k; p.eye = 2.0; p.blush = 0.94;
            p.legs[1][1] = [0.10, 0.12 + 0.16 * bump(0.08, 0.38, t), 0.56];
            shift_z(&mut p, 0.28 * k);
            p
        }
        "hold" => {
            let mut p = stand();
            p.c[1] -= 0.12; p.h[1] -= 0.12; p.p[0] = 0.09 * (a * 3.0).sin();
            p
        }
        "drag" | "file" => {
            // Red Panda leaning slightly forward, black front paws hugging the document / maple leaf, ringed tail balancing!
            let mut p = stand();
            p.p = [0.0, 0.42, -0.42]; p.c = [0.0, 0.42, 0.04]; p.h = [0.0, 0.72, 0.22];
            p.hp = 0.14; p.hr = 0.09 * a.sin();
            p.legs[0] = [[-0.15, 0.36, 0.08], [-0.12, 0.26 + 0.05 * a.sin(), 0.44]];
            p.legs[1] = [[0.15, 0.36, 0.08], [0.12, 0.26 - 0.05 * a.sin(), 0.44]];
            for i in [2, 3] {
                let ph = a + (i - 2) as f32 * PI;
                p.legs[i][0] = [if i == 2 { -0.17 } else { 0.17 }, 0.34, -0.44];
                p.legs[i][1] = [if i == 2 { -0.17 } else { 0.17 }, 0.075 + ph.sin().max(0.0) * 0.10, -0.44 + ph.cos() * 0.14];
            }
            for (i, q) in p.tail.iter_mut().enumerate() {
                let f = i as f32 / 6.0;
                q[2] -= 0.10;
                q[0] += (a - f * 1.8).sin() * 0.18 * f;
            }
            p
        }
        "roll" => {
            // Red Panda tucks tightly into a ringed-tail ball rolling forward/backward CONTINUOUSLY 360° (rx = a) in a maple-leaf whirlwind — zero hitch, zero reversal!
            let mut p = stand();
            p.p = [0.0, 0.42, -0.05]; p.c = [0.0, 0.44, 0.06];
            p.r = [0.34, 0.32];
            p.h = [0.0, 0.40, 0.24]; p.hp = 0.92;
            p.legs = [
                [[-0.14, 0.36, 0.10], [-0.12, 0.24, 0.24]], [[0.14, 0.36, 0.10], [0.12, 0.24, 0.24]],
                [[-0.15, 0.34, -0.08], [-0.14, 0.22, 0.10]], [[0.15, 0.34, -0.08], [0.14, 0.22, 0.10]],
            ];
            // Fluffy 5-ringed tail wraps snugly along the back forming a compact ball!
            p.tail = [
                [0.0, 0.42, -0.15], [0.04, 0.54, -0.29], [0.06, 0.68, -0.23],
                [0.06, 0.76, -0.05], [0.05, 0.75, 0.13], [0.03, 0.66, 0.26], [0.0, 0.54, 0.33],
            ];
            p.piv = 0.45;
            p.lift = 0.30 + 0.02 * (a * 2.0).sin();
            p.rx = a;
            p.eye = 2.0; p.blush = 0.92; p.shadow = 0.60;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.10, 0.82, t);
            p.lift = 0.38 * k; p.rx = -0.20 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            let mut p = sit();
            p.eye = 2.0; p.blush = 0.92; p.rz = 0.12 * (a * 2.0).sin();
            p
        }
        "dizzy" => { let mut p = stand(); p.eye = 3.0; p.rz = 0.28 * (a * 3.0).sin(); p.open = 0.45; p }
        "meow" => {
            let k = bump(0.12, 0.85, t);
            let mut p = mix(&sit(), &tpose_threat(), k * 0.55);
            p.open = 0.72 * k; p.eye = 2.0;
            p
        }
        "skid" => { let mut p = stand(); let k = bump(0.0, 0.82, t); p.rx = -0.26 * k; p.c[1] -= 0.10 * k; p }
        "bump" => { let mut p = stand(); let k = bump(0.10, 0.78, t); p.c[2] -= 0.15 * k; p.eye = 3.0; p.open = 0.55 * k; p }
        "chase" => { let mut p = bound(0.30, 0.12, true); p.ry = a; p.rz = 0.18; p }
        "hand" => {
            let mut p = sit();
            p.legs[1][1] = [0.28, 0.92 + 0.08 * (a * 2.0).sin(), 0.40];
            p.hr = 0.15;
            p
        }
        "no" => { let mut p = sit(); p.hy = 0.42 * (a * 2.0).sin(); p.grump = 0.55; p }
        "loading" => { let mut p = sit(); p.hr = 0.16 * a.sin(); p }
        _ => stand(),
    }
}

/// Dedicated 27-animation set for Axolotl (pastel pink Mexican salamander S-swimming in midair, fluttering frilly gills, sleeping in a bubble).
pub fn eval_axolotl_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    let swim = |amp: f32, freq: f32, hover: f32, tuck: f32| -> Pose3D {
        let ph = a * freq;
        let sx = (ph).sin() * amp;
        let mx = (ph - 0.9).sin() * amp * 1.15;
        let mut tail = [[0.0f32; 3]; 7];
        for (i, q) in tail.iter_mut().enumerate() {
            let f = i as f32 / 6.0;
            let wave = (ph - 1.3 - f * 2.8).sin() * (amp * 1.65 + 0.06) * (0.35 + f * 0.95);
            *q = [mx * (1.0 - f * 0.4) + wave, 0.42 + 0.04 * (ph - f * 2.0).cos(), -0.34 - f * 0.76];
        }
        let leg_back = tuck * 0.20;
        Pose3D {
            p: [mx, 0.42, -0.34], c: [sx * 0.55, 0.46, 0.18], r: [0.22, 0.24],
            h: [sx * 0.25, 0.52, 0.50],
            hy: -sx * 0.8, hp: 0.0, hr: sx * 0.35,
            legs: [
                [[-0.18, 0.38, 0.16], [-0.30, 0.22, 0.18 - leg_back + 0.06 * ph.sin()]],
                [[0.18, 0.38, 0.16], [0.30, 0.22, 0.18 - leg_back - 0.06 * ph.sin()]],
                [[-0.17, 0.36, -0.28], [-0.28, 0.22, -0.32 - leg_back - 0.06 * ph.sin()]],
                [[0.17, 0.36, -0.28], [0.28, 0.22, -0.32 - leg_back + 0.06 * ph.sin()]],
            ],
            rl: [0.068, 0.068, 0.072, 0.072], tail, grump: 0.0, blink: 0.0, eye: 0.0,
            open: 0.0, blush: 0.72, ear: 0.0, rx: 0.0, ry: 0.0, rz: sx * 0.28,
            piv: 0.42, lift: hover + 0.065 * a.sin(), shadow: 0.82, morph: 0.0, fan: 0.0,
        }
    };
    match name {
        "idle" => {
            let mut p = swim(0.06, 1.0, 0.22, 0.0);
            p.blink = bump(0.45, 0.56, t);
            p.fan = 0.12 * a.sin().abs();
            p
        }
        "walk" => swim(0.11, 1.0, 0.24, 0.45),
        "run" => {
            let mut p = swim(0.18, 2.0, 0.28, 0.95);
            p.rx = 0.08; p.fan = 0.35;
            p
        }
        "sit" => {
            // Hovering upright blowing goofy soap bubbles!
            let mut p = swim(0.04, 1.0, 0.16, 0.0);
            p.rx = -0.18; p.hp = -0.12; p.open = 0.35 * bump(0.25, 0.65, t);
            p
        }
        "lie" | "sleep" => {
            // Softly curled up floating asleep inside a giant water bubble!
            let mut p = swim(0.03, 1.0, 0.26, 0.2);
            p.eye = 1.0; p.blush = 0.88; p.rz = 0.16 * a.sin();
            for (i, q) in p.tail.iter_mut().enumerate().skip(1) {
                let f = i as f32 / 6.0;
                let ang = f * 2.2;
                *q = [0.36 * ang.sin(), 0.42, -0.34 - 0.38 * ang.cos() + 0.12 * f];
            }
            p
        }
        "wake" => {
            let mut p = swim(0.10, 1.0, 0.24, 0.0);
            p.open = 0.65 * bump(0.20, 0.60, t); p.rx = -0.22 * bump(0.15, 0.65, t);
            p
        }
        "play" => {
            // Swimming and darting playfully to chomp glowing bubbles!
            let mut p = swim(0.15, 2.0, 0.30, 0.3);
            let snap = bump(0.20, 0.55, (t * 2.0) % 1.0);
            p.lift += 0.18 * snap; p.hp = -0.26 * snap; p.open = 0.75 * snap; p.eye = 2.0; p.blush = 0.92;
            p
        }
        "left" => {
            // Left-click: dives down & forward booping snout directly onto the cursor tip & blowing 'BLUB!' bubbles!
            let mut p = swim(0.10, 1.0, 0.24, 0.15);
            let wind = bump(0.04, 0.34, t);
            let spit = bump(0.28, 0.82, t);
            p.lift *= 1.0 - 0.88 * spit;
            p.h[1] -= 0.18 * spit;
            p.h[2] += -0.06 * wind + 0.24 * spit;
            p.rx = -0.14 * wind + 0.28 * spit;
            p.open = 0.85 * spit; p.fan = 0.65 * spit; p.blush = 0.98;
            shift_z(&mut p, 0.42 * spit);
            p
        }
        "right" => {
            // Right-click: dives down & forward booping cursor tip while flaring all 6 pink frilly gills wide!
            let mut p = swim(0.18, 2.0, 0.28, 0.35);
            let k = bump(0.06, 0.88, t);
            let wig = (a * 3.0).sin();
            p.lift *= 1.0 - 0.88 * k;
            p.h[1] -= 0.18 * k;
            p.rx = 0.26 * k; p.rz = 0.22 * wig * k; p.ry = 0.18 * wig * k;
            p.fan = 1.0 * k; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.46 * k);
            p
        }
        "both" | "double" => {
            // Double-click: 360° dolphin flip launching a shower of rainbow bubbles!
            let mut p = swim(0.14, 2.0, 0.28, 0.65);
            let k = bump(0.06, 0.90, t);
            let spin_u = ((t - 0.08) / 0.80).clamp(0.0, 1.0);
            p.lift += 0.42 * k;
            p.rz = TAU * spin_u * spin_u * (3.0 - 2.0 * spin_u);
            p.open = 0.72 * k; p.fan = 1.0 * k; p.eye = 2.0; p.blush = 1.0;
            p
        }
        "hop" => {
            // Arcing dolphin leap spraying sparkling water droplets!
            let mut p = swim(0.10, 1.0, 0.22, 0.8);
            let k = bump(0.10, 0.85, t);
            p.lift += 0.42 * k; p.rx = if t < 0.5 { -0.42 * k } else { 0.36 * k }; p.eye = 2.0;
            p
        }
        "roll" => {
            // Axolotl performs a CONTINUOUS 360° torpedo barrel spin — silky smooth with zero hitch on continuous scroll!
            let mut p = swim(0.10, 2.0, 0.34, 0.95);
            p.rz = a;
            p.fan = 0.65; p.eye = 2.0; p.blush = 0.95;
            p
        }
        "purr" => { let mut p = swim(0.14, 2.0, 0.28, 0.1); p.eye = 2.0; p.blush = 0.98; p.rz = 0.18 * (a * 2.0).sin(); p }
        "dizzy" => { let mut p = swim(0.14, 2.0, 0.24, 0.2); p.eye = 3.0; p.ry = a * 2.0; p.rz = 0.28 * (a * 3.0).sin(); p.open = 0.5; p }
        "rage" => {
            // Puff up all 6 pink gills & puff cheeks blowing annoyed bubbles!
            let mut p = swim(0.06, 2.0, 0.24, 0.0);
            let k = bump(0.08, 0.90, t);
            p.fan = 1.0 * k; p.grump = 0.85 * k; p.r[0] += 0.04 * k; p.r[1] += 0.04 * k; p.open = 0.5 * k;
            p
        }
        "meow" => {
            let mut p = swim(0.06, 1.0, 0.26, 0.0);
            let k = bump(0.14, 0.82, t);
            p.open = 0.85 * k; p.hp = -0.18 * k; p.fan = 0.65 * k;
            p
        }
        "skid" => { let mut p = swim(0.06, 1.0, 0.22, 0.2); let k = bump(0.0, 0.82, t); p.rx = -0.30 * k; p.fan = 0.7 * k; p }
        "bump" => { let mut p = swim(0.04, 1.0, 0.22, 0.0); let k = bump(0.10, 0.78, t); p.c[2] -= 0.15 * k; p.eye = 3.0; p.open = 0.6 * k; p }
        "chase" => { let mut p = swim(0.16, 2.0, 0.28, 0.7); p.ry = a; p.rz = 0.22; p }
        "hand" => {
            let mut p = swim(0.05, 1.0, 0.24, 0.0);
            p.legs[1][1] = [0.34, 0.54 + 0.08 * (a * 2.0).sin(), 0.34];
            p.hr = 0.14;
            p
        }
        "no" => { let mut p = swim(0.05, 1.0, 0.22, 0.0); p.hy = 0.44 * (a * 2.0).sin(); p.grump = 0.6; p }
        "hold" => { let mut p = swim(0.08, 2.0, 0.24, 0.2); p.rx = 0.14; p }
        "drag" | "file" => {
            // Axolotl swimming while hugging the document / bubble close with both tiny hands!
            let mut p = swim(0.09, 2.0, 0.26, 0.15);
            p.p[2] -= 0.14; p.c[2] -= 0.14; p.h[2] -= 0.14;
            p.legs[0][1] = [-0.14, 0.34 + 0.04 * a.sin(), 0.42];
            p.legs[1][1] = [0.14, 0.34 - 0.04 * a.sin(), 0.42];
            p.rx = 0.08;
            p
        }
        "loading" => { let mut p = swim(0.08, 1.0, 0.26, 0.0); p.rz = 0.14 * a.sin(); p }
        _ => swim(0.06, 1.0, 0.22, 0.0),
    }
}

/// Dedicated 27-animation set for Gojo Cat (fluffy white cat in round black shades + pink blep tongue + left-hand kitchen knife,
/// plus the signature scroll trick SPLITTING Go/Jo at the waist into upper & lower halves counter-rotating 360°!).
pub fn eval_gojo_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    let tail_cloud = |amp: f32, freq: f32, lift: f32| -> [[f32; 3]; 7] {
        // Compact, broad tail spine carrying a soft wave (backbone for the wide fluffy cloud-fan tail matching the reference!)
        let mut pts = [[0.0f32; 3]; 7];
        for (i, q) in pts.iter_mut().enumerate() {
            let f = i as f32 / 6.0;
            let ph = a * freq - f * 2.1;
            let wave_x = ph.sin() * amp * (0.15 + 0.72 * f * f);
            let wave_y = (ph + 0.8).cos() * (amp * 0.36 + 0.025) * f;
            let wave_z = (ph - 0.5).sin() * (amp * 0.28) * f;
            *q = [
                0.10 + 0.42 * (f * 1.35).sin() + wave_x,
                0.24 + 0.42 * f.powf(1.20) + lift * f + wave_y,
                -0.12 - 0.20 * (f * 1.70).sin() + wave_z,
            ];
        }
        pts
    };
    // Standard fluffy chibi Gojo Cat stance (1:1 reference match: left paw holding upright kitchen knife on left, fluffy cloud tail raised right, sturdy wide chibi feet!)
    let stand = || Pose3D {
        p: [0.0, 0.28, -0.05], c: [0.0, 0.52, 0.02], r: [0.27, 0.25],
        h: [0.0, 0.84, 0.06], hy: 0.0, hp: 0.0, hr: 0.0,
        legs: [
            [[-0.24, 0.50, 0.05], [-0.42, 0.52, 0.14]], // Left paw holding upright kitchen knife!
            [[0.22, 0.48, 0.04],  [0.34, 0.36, 0.10]],  // Right fluffy paw relaxed
            [[-0.18, 0.24, -0.04], [-0.26, 0.08, 0.02]], // Left wide chibi foot
            [[0.18, 0.24, -0.04],  [0.26, 0.08, 0.02]],  // Right wide chibi foot
        ],
        rl: [0.095, 0.090, 0.105, 0.105],
        tail: tail_cloud(0.14, 1.0, 0.0),
        grump: 0.0, blink: 0.0, eye: 0.0, open: 0.0, blush: 0.35, ear: 0.0,
        rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.46, lift: 0.0, shadow: 1.0, morph: 0.0, fan: 0.0,
    };
    let sit = || {
        // Levitating meditation pose: 'Throughout Heaven and Earth, I alone am the honored one'!
        let mut p = stand();
        p.lift = 0.20 + 0.045 * a.sin();
        p.legs[0][1] = [-0.42, 0.56 + 0.04 * a.sin(), 0.16];
        p.legs[1][1] = [0.34, 0.44 - 0.03 * a.sin(), 0.16];
        p.legs[2][1] = [-0.16, 0.16, 0.16];
        p.legs[3][1] = [0.16, 0.16, 0.16];
        p.shadow = 0.72;
        p
    };
    let stride = |speed: f32, fast: bool| {
        let mut p = stand();
        let s1 = (a * speed).sin();
        let bounce = (a * speed * 2.0).sin().abs();
        p.lift = (if fast { 0.16 } else { 0.05 }) + bounce * (if fast { 0.10 } else { 0.06 });
        p.rx = if fast { 0.20 } else { 0.07 };
        p.rz = 0.08 * s1;
        p.hr = -0.06 * s1;
        // Knife paw bobs with the stride (tilts knife back at a cool angle while sprinting!)
        p.legs[0][1] = [-0.44, if fast { 0.60 } else { 0.54 } + 0.06 * s1, if fast { 0.06 } else { 0.16 }];
        p.legs[1][1] = [0.34, 0.40 - 0.06 * s1, 0.14];
        p.legs[2][1] = [-0.24, 0.09 + s1.max(0.0) * 0.12, 0.02 + s1 * 0.16];
        p.legs[3][1] = [0.24, 0.09 + (-s1).max(0.0) * 0.12, 0.02 - s1 * 0.16];
        p.ear = if fast { -0.52 - 0.14 * bounce } else { -0.14 + 0.12 * s1 };
        p.tail = tail_cloud(if fast { 0.26 } else { 0.18 }, speed, if fast { 0.14 } else { 0.04 });
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            let b = a.sin();
            p.c[1] += 0.015 * b; p.h[1] += 0.018 * b;
            p.legs[0][1][1] += 0.03 * (a + 0.4).sin();
            p.hr = 0.04 * b;
            p.ear = 0.06 * b;
            p.tail = tail_cloud(0.16, 1.0, 0.02);
            p
        }
        "walk" => stride(1.0, false),
        "run" => stride(2.0, true),
        "skid" => {
            // Hard brake stabbing the knife into the ground throwing sparks!
            let mut p = stand();
            let k = bump(0.0, 0.85, t);
            p.rx = -0.24 * k;
            p.c[1] -= 0.06 * k; p.h[1] -= 0.05 * k;
            p.legs[0][1] = [-0.44, 0.44 - 0.12 * k, 0.28 + 0.10 * k];
            p.legs[2][1][2] += 0.18 * k; p.legs[3][1][2] += 0.18 * k;
            p.ear = 1.75 * k;
            p.tail = tail_cloud(0.22 * k + 0.08, 2.0, 0.12 * k);
            p
        }
        "left" => {
            // VERTICAL 'CHOP!': lunges forward so the kitchen knife blade chops directly onto the cursor tip!
            let mut p = stand();
            let wind = bump(0.02, 0.36, t);
            let slash = bump(0.30, 0.78, t);
            p.rx = -0.16 * wind + 0.28 * slash;
            p.rz = 0.16 * wind - 0.12 * slash;
            p.legs[0][1] = [
                -0.44 + 0.34 * slash,
                0.54 + 0.26 * wind - 0.34 * slash,
                0.14 - 0.08 * wind + 0.42 * slash,
            ];
            p.ear = -0.78 * wind + 1.88 * slash;
            p.hr = 0.10 * wind - 0.14 * slash;
            p.tail = tail_cloud(0.22, 2.0, 0.10 * wind);
            shift_z(&mut p, 0.42 * slash);
            p
        }
        "right" => {
            // STYLISH 360° WRIST 'Knife Flip' while lunging forward to tap RIGHT paw onto the cursor tip!
            let mut p = stand();
            let k = bump(0.08, 0.86, t);
            let spin_u = ((t - 0.06) / 0.82).clamp(0.0, 1.0);
            let spin_eased = spin_u * spin_u * (3.0 - 2.0 * spin_u);
            p.rx = 0.22 * k; p.rz = -0.14 * k; p.hr = 0.20 * k;
            p.legs[0][1] = [-0.46, 0.56 + 0.16 * k, 0.18 + 0.08 * k];
            p.legs[1][1] = [0.16, 0.14 + 0.14 * bump(0.08, 0.34, t), 0.12 + 0.38 * k];
            p.ear = TAU * spin_eased;
            p.tail = tail_cloud(0.20, 2.0, 0.08 * k);
            shift_z(&mut p, 0.34 * k);
            p
        }
        "both" | "double" => {
            // WORLD-CUTTING 'X-SLASH': leap airborne, drop shades revealing Six Eyes, unleash 2 consecutive diagonal slashes!
            let mut p = stand();
            let k = bump(0.06, 0.88, t);
            let s1 = bump(0.12, 0.48, t);
            let s2 = bump(0.46, 0.86, t);
            p.lift = 0.36 * k;
            p.rx = 0.18 * (s1 + s2).min(1.0);
            p.rz = 0.24 * s1 - 0.26 * s2;
            p.ry = -0.35 * s1 + 0.38 * s2;
            p.legs[0][1] = [
                -0.44 + 0.26 * s1 - 0.10 * s2,
                0.62 - 0.14 * s1 - 0.12 * s2,
                0.34 + 0.12 * (s1 + s2).min(1.0),
            ];
            p.legs[1][1] = [0.36, 0.62, 0.30];
            p.ear = 1.95 * s1 + 2.10 * s2 - 0.45 * bump(0.36, 0.56, t);
            p.fan = if name == "double" { 0.92 * k } else { 0.60 * k };
            p.shadow = 1.0 - 0.45 * k;
            p
        }
        "hold" => {
            // READY CHOP STANCE: crouch low with knife tip pointed forward, rumbling ready to strike!
            let mut p = stand();
            p.c[1] -= 0.06; p.h[1] -= 0.05; p.rx = 0.16;
            let wig = (a * 6.0).sin();
            p.p[0] = 0.035 * wig;
            p.legs[0][1] = [-0.42, 0.50 + 0.04 * wig, 0.28];
            p.ear = 0.95 + 0.12 * wig;
            p.tail = tail_cloud(0.24, 3.0, 0.04);
            p
        }
        "rage" => {
            // HOLLOW PURPLE! Levitate, drop sunglasses revealing glowing neon-blue Six Eyes + raise knife skyward charging the orb!
            let mut p = stand();
            let k = bump(0.06, 0.92, t);
            p.lift = 0.26 * k + 0.03 * (a * 6.0).sin();
            p.fan = 0.92 * k; // drop sunglasses to reveal glowing blue Six Eyes!
            p.open = 0.65 * k;
            p.grump = 0.85 * k;
            p.legs[0][1] = [-0.46, 0.68 + 0.04 * (a * 8.0).sin(), 0.22];
            p.legs[1][1] = [0.36, 0.68, 0.34];
            p.rx = -0.10 * k;
            p.ear = -0.35 * k;
            p.tail = tail_cloud(0.28, 3.0, 0.16 * k);
            p.shadow = 0.65;
            p
        }
        "play" => {
            // Juggling Red (Aka) & Blue (Ao) cursed energy orbs + rhythmic knife sway!
            let mut p = stand();
            let w = (a * 2.0).sin();
            p.lift = 0.12 + 0.05 * w.abs();
            p.rz = 0.10 * w; p.hr = -0.10 * w;
            p.legs[0][1] = [-0.42, 0.58 + 0.08 * w, 0.20];
            p.legs[1][1] = [0.36, 0.58 - 0.08 * w, 0.24];
            p.ear = 0.38 * w;
            p.tail = tail_cloud(0.22, 2.0, 0.08);
            p
        }
        "drag" => {
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.10; p.c[2] -= 0.06; p.h[2] -= 0.06;
            p.legs[0][1] = [-0.38, 0.48, 0.30];
            p.legs[1][1] = [0.22, 0.42 + 0.05 * tug, 0.34];
            p.tail = tail_cloud(0.20, 2.0, 0.06);
            p
        }
        "file" => {
            // Holding the document clearly in front of the belly, knife paw angled outward so it never obscures the paper!
            let mut p = stand();
            p.p[2] -= 0.12; p.c[2] -= 0.12; p.h[2] -= 0.12;
            p.legs[0][1] = [-0.44, 0.54, 0.10];
            p.legs[1][1] = [0.16, 0.40 + 0.04 * a.sin(), 0.34];
            p.tail = tail_cloud(0.16, 1.0, 0.04);
            p
        }
        "roll" => {
            // EXCLUSIVE GO/JO SCROLL TRICK: SPLIT BODY AT THE WAIST INTO UPPER (Go) + LOWER (Jo) COUNTER-ROTATING 360° CONTINUOUSLY!
            // p.morph = 1.0 activates the waist slice in the SDF shader; p.ry = a spins the upper half 360°; p.fan = a counter-spins the lower half -a!
            let mut p = stand();
            p.morph = 1.0;
            p.ry = a;
            p.fan = a;
            p.lift = 0.22 + 0.025 * (a * 2.0).sin();
            p.legs[0][1] = [-0.44, 0.58, 0.16];
            p.legs[1][1] = [0.38, 0.52, 0.14];
            p.legs[2][1] = [-0.28, 0.12, 0.06];
            p.legs[3][1] = [0.28, 0.12, -0.06];
            p.tail = tail_cloud(0.20, 2.0, 0.06);
            p.shadow = 0.65;
            p
        }
        "hop" => {
            // Celebratory spring hop + midair 360° knife flip!
            let mut p = stand();
            let k = bump(0.10, 0.84, t);
            let spin_u = ((t - 0.10) / 0.76).clamp(0.0, 1.0);
            p.lift = 0.36 * k; p.rx = -0.14 * k;
            p.legs[0][1][1] += 0.16 * k; p.legs[1][1][1] += 0.14 * k;
            p.ear = TAU * spin_u * spin_u * (3.0 - 2.0 * spin_u);
            p.shadow = 1.0 - 0.45 * k;
            p
        }
        "purr" => {
            let mut p = sit();
            p.rz = 0.10 * (a * 2.0).sin(); p.hr = 0.14 * (a * 2.0).sin();
            p.ear = 0.18 * (a * 2.0).sin();
            p.blush = 0.88;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.eye = 3.0; p.fan = 0.85; // drop sunglasses revealing dizzy X X eyes!
            p.rz = 0.30 * (a * 3.0).sin(); p.hr = 0.28 * (a * 2.0).cos();
            p.ear = 0.65 * (a * 3.0).cos();
            p.open = 0.45;
            p
        }
        "sit" => sit(),
        "lie" | "sleep" => {
            // Floating asleep inside Infinity with the knife tucked neatly down
            let mut p = stand();
            p.p = [0.0, 0.22, -0.08]; p.c = [0.0, 0.34, 0.06]; p.h = [0.0, 0.56, 0.18];
            p.legs[0][1] = [-0.28, 0.18, 0.28];
            p.legs[1][1] = [0.28, 0.18, 0.28];
            p.legs[2][1] = [-0.22, 0.10, -0.16];
            p.legs[3][1] = [0.22, 0.10, -0.16];
            p.eye = 1.0; p.blush = 0.65;
            p.lift = 0.12 + 0.035 * a.sin();
            p.tail = tail_cloud(0.08, 1.0, -0.14);
            p
        }
        "wake" => {
            let mut p = stand();
            let k = bump(0.14, 0.72, t);
            p.rx = -0.22 * k; p.open = 0.72 * k; p.legs[0][1][1] += 0.16 * k; p.legs[1][1][1] += 0.18 * k;
            p.ear = -0.55 * k;
            p
        }
        "meow" => {
            // Smug smirk 'Nah, I'd win!' + confident flick of the knife
            let mut p = stand();
            let k = bump(0.12, 0.84, t);
            p.hp = -0.18 * k; p.hr = 0.14 * k; p.open = 0.55 * k; p.fan = 0.42 * k;
            p.legs[1][1] = [0.36, 0.58 * k + 0.36 * (1.0 - k), 0.24];
            p.ear = -0.35 * k;
            p
        }
        "hand" => {
            // Domain Expansion (Unlimited Void) hand sign with right paw + lowering shades to peek Six Eyes!
            let mut p = stand();
            p.legs[1][1] = [0.30, 0.80 + 0.05 * (a * 2.0).sin(), 0.32];
            p.hr = -0.10; p.fan = 0.72; p.ear = 0.32;
            p
        }
        "no" => {
            // Shake head blocking with Infinity + dismissive knife wave!
            let mut p = stand();
            p.hy = 0.42 * (a * 2.0).sin(); p.grump = 0.5;
            p.ear = 0.50 * (a * 2.0).sin();
            p
        }
        "bump" => {
            let mut p = stand();
            let k = bump(0.10, 0.78, t);
            p.c[2] -= 0.15 * k; p.h[2] -= 0.15 * k; p.eye = 3.0; p.fan = 0.75 * k; p.open = 0.45 * k;
            p.ear = -0.95 * k;
            p
        }
        "chase" => {
            // Cyclone spin slashing horizontally through the air!
            let mut p = stride(2.0, true);
            p.ry = a; p.rz = 0.22; p.ear = 1.48;
            p
        }
        "loading" => {
            let mut p = sit();
            p.hr = 0.14 * a.sin();
            p
        }
        _ => stand(),
    }
}

/// Dedicated 27-animation set for Cinnamoroll (fluffy white cloud pup with flying long wing-ears + cinnamon-roll tail + Baby Milk on head + gold star!).
pub fn eval_cinna_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    const CINNA_TAIL: [[f32; 3]; 7] = [
        [-0.22, 0.24, -0.10], [-0.26, 0.25, -0.12], [-0.28, 0.26, -0.13], [-0.30, 0.27, -0.14],
        [-0.31, 0.27, -0.14], [-0.32, 0.28, -0.15], [-0.33, 0.28, -0.15],
    ];
    // Standard chubby cotton-candy Cinnamoroll stance (1:1 reference match: wide round head, 2 cute paws tucked to chest, stubby feet, long wing-ears splayed out!)
    let stand = || Pose3D {
        p: [0.0, 0.25, -0.04], c: [0.0, 0.44, 0.02], r: [0.24, 0.22],
        h: [0.0, 0.74, 0.06], hy: 0.0, hp: 0.0, hr: 0.0,
        legs: [
            [[-0.17, 0.43, 0.06], [-0.11, 0.42, 0.24]], // Tiny left paw tucked against chest matching reference!
            [[0.17, 0.43, 0.06],  [0.11, 0.42, 0.24]],  // Tiny right paw tucked against chest matching reference!
            [[-0.15, 0.20, -0.02], [-0.17, 0.08, 0.06]],
            [[0.15, 0.20, -0.02],  [0.17, 0.08, 0.06]],
        ],
        rl: [0.072, 0.072, 0.082, 0.082],
        tail: CINNA_TAIL,
        grump: 0.0, blink: 0.0, eye: 0.0, open: 0.0, blush: 0.85, ear: 0.0,
        rx: 0.0, ry: 0.0, rz: 0.0, piv: 0.42, lift: 0.04, shadow: 0.92, morph: 0.0, fan: 0.0,
    };
    let sit_milk = || {
        // Sitting sweetly with Baby Milk riding on head (1:1 match!) — ears drooping softly under gravity
        let mut p = stand();
        p.morph = 1.0;
        p.lift = 0.0;
        p.c[1] = 0.42; p.h[1] = 0.72;
        p.legs[0][1] = [-0.24, 0.36, 0.16];
        p.legs[1][1] = [0.24, 0.36, 0.16];
        p.blush = 0.95;
        p.fan = -0.06 + 0.05 * a.sin();
        p.shadow = 1.0;
        p
    };
    let flutter = |speed: f32, fast: bool| {
        // Cinnamoroll flaps its long wing-ears with BIG clear amplitude (drooping down -> soaring overhead) gliding on clouds!
        let mut p = stand();
        let flap = (a * speed).sin();
        let hover = (a * speed - 0.5).sin();
        p.lift = (if fast { 0.28 } else { 0.14 }) + hover * (if fast { 0.085 } else { 0.065 });
        p.rx = if fast { 0.38 } else { 0.16 };
        p.rz = 0.12 * flap;
        p.hr = -0.08 * flap;
        p.fan = if fast { 0.42 + 0.65 * flap } else { 0.32 + 0.58 * flap };
        p.legs[0][1] = [-0.15, 0.38, 0.22];
        p.legs[1][1] = [0.15, 0.38, 0.22];
        p.legs[2][1] = [-0.14, 0.10, if fast { -0.14 } else { -0.04 }];
        p.legs[3][1] = [0.14, 0.10, if fast { -0.14 } else { -0.04 }];
        p.shadow = if fast { 0.58 } else { 0.74 };
        p
    };
    match name {
        "idle" => {
            // Idle: long ears droop softly beside cheeks and shoulders under gravity, swaying gently with each breath!
            let mut p = stand();
            let b = a.sin();
            p.lift = 0.01 + 0.012 * b;
            p.hr = 0.05 * b;
            p.fan = -0.06 + 0.05 * (a - 0.4).sin();
            p.legs[0][1][1] += 0.018 * b;
            p.legs[1][1][1] += 0.018 * b;
            p
        }
        "walk" => flutter(1.0, false),
        "run" => flutter(2.0, true),
        "skid" => {
            // Midair brake: flare both ears high as airbrakes + rosy puffed cheeks!
            let mut p = stand();
            let k = bump(0.0, 0.85, t);
            p.rx = -0.32 * k; p.lift = 0.16 * k;
            p.fan = 0.82 * k;
            p.blush = 1.0;
            p.legs[0][1] = [-0.22, 0.46, 0.26];
            p.legs[1][1] = [0.22, 0.46, 0.26];
            p
        }
        "left" => {
            // LEFT-CLICK — LEFT-EAR 'BOP!': lunges forward & whips left wing-ear sharply onto the cursor tip!
            let mut p = stand();
            let wind = bump(0.02, 0.36, t);
            let slam = bump(0.30, 0.80, t);
            p.lift = 0.02 + 0.14 * wind;
            p.rx = -0.14 * wind + 0.30 * slam;
            p.rz = -0.18 * wind + 0.24 * slam;
            p.hr = -0.14 * wind + 0.20 * slam;
            p.fan = -0.04;
            p.grump = 1.08 * wind - 1.02 * slam; // left ear winds high -> whips forward to bop!
            p.legs[0][1] = [-0.10, 0.42 + 0.08 * wind - 0.24 * slam, 0.28 + 0.14 * slam];
            p.legs[1][1] = [0.14, 0.42, 0.24];
            p.eye = if slam > 0.25 { 2.0 } else { 0.0 };
            p.blush = 0.96;
            shift_z(&mut p, 0.38 * slam);
            p
        }
        "right" => {
            // RIGHT-CLICK — RIGHT-EAR 'BOP!': lunges forward & whips right wing-ear sharply onto the cursor tip!
            let mut p = stand();
            let wind = bump(0.02, 0.36, t);
            let slam = bump(0.30, 0.80, t);
            p.lift = 0.02 + 0.14 * wind;
            p.rx = -0.14 * wind + 0.30 * slam;
            p.rz = 0.18 * wind - 0.24 * slam;
            p.hr = 0.14 * wind - 0.20 * slam;
            p.fan = -0.04;
            p.ear = 1.08 * wind - 1.02 * slam; // right ear winds high -> whips forward to bop!
            p.legs[0][1] = [-0.14, 0.42, 0.24];
            p.legs[1][1] = [0.10, 0.42 + 0.08 * wind - 0.24 * slam, 0.28 + 0.14 * slam];
            p.eye = if slam > 0.25 { 2.0 } else { 0.0 };
            p.blush = 0.96;
            shift_z(&mut p, 0.38 * slam);
            p
        }
        "both" | "double" => {
            // DOUBLE-CLICK — SPRING HOP SLAPPING BOTH EARS DOWN + SHOWER OF GOLD STARS & PINK HEARTS!
            let mut p = stand();
            let wind = bump(0.04, 0.42, t);
            let slam = bump(0.36, 0.86, t);
            p.lift = 0.40 * wind + 0.10 * slam;
            p.rx = -0.16 * wind + 0.32 * slam;
            p.fan = 1.05 * wind - 0.05;
            p.grump = -0.98 * slam;
            p.ear = -0.98 * slam;
            p.eye = 2.0; p.blush = 1.0;
            p.legs[0][1] = [-0.24, 0.54 * wind + 0.36 * (1.0 - wind), 0.26];
            p.legs[1][1] = [0.24, 0.54 * wind + 0.36 * (1.0 - wind), 0.26];
            p.shadow = 1.0 - 0.48 * wind;
            p
        }
        "hold" => {
            // Hugging the glowing gold star tightly against chest, both ears swaying gently in rhythm!
            let mut p = stand();
            let w = (a * 3.0).sin();
            p.lift = 0.08 + 0.03 * w;
            p.rz = 0.08 * w; p.hr = 0.10 * w;
            p.fan = 0.08 + 0.18 * (a * 2.0).sin();
            p.legs[0][1] = [-0.08, 0.44, 0.32];
            p.legs[1][1] = [0.08, 0.44, 0.32];
            p.eye = 2.0; p.blush = 0.96;
            p
        }
        "rage" => {
            // POUTY PUFFED CHEEKS 'PUFF!': adorable alternating LEFT–RIGHT ear-slap combo!
            let mut p = stand();
            let k = bump(0.06, 0.92, t);
            let alt = (a * 5.0).sin();
            p.lift = 0.16 * k + 0.06 * (a * 5.0).cos().abs();
            p.fan = 0.10;
            p.grump = 0.98 * alt * k;
            p.ear = -0.98 * alt * k;
            p.blush = 1.0; p.open = 0.55 * k;
            p.rz = 0.18 * alt * k;
            p.legs[0][1] = [-0.26, 0.52, 0.22];
            p.legs[1][1] = [0.26, 0.52, 0.22];
            p
        }
        "play" => {
            // Figure-8 aerial glide hugging & juggling the sparkling gold star!
            let mut p = stand();
            let w = (a * 2.0).sin();
            p.lift = 0.18 + 0.07 * (a * 2.0).cos();
            p.rz = 0.16 * w; p.hr = -0.14 * w; p.rx = 0.14;
            p.fan = 0.58 * (a * 3.0).sin();
            p.legs[0][1] = [-0.14, 0.44 + 0.06 * w, 0.28];
            p.legs[1][1] = [0.14, 0.44 - 0.06 * w, 0.28];
            p.eye = 2.0; p.blush = 0.95;
            p.shadow = 0.66;
            p
        }
        "drag" => {
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.lift = 0.12 + 0.04 * tug.abs();
            p.rx = -0.12; p.fan = 0.36 * tug;
            p.legs[0][1] = [-0.08, 0.44, 0.32];
            p.legs[1][1] = [0.08, 0.44, 0.32];
            p
        }
        "file" => {
            // Holding the pastel-blue letter neatly in front of chest, never occluded!
            let mut p = stand();
            p.p[2] -= 0.10; p.c[2] -= 0.10; p.h[2] -= 0.10;
            p.lift = 0.10 + 0.03 * a.sin();
            p.fan = 0.34 * (a * 2.0).sin();
            p.legs[0][1] = [-0.16, 0.40, 0.28];
            p.legs[1][1] = [0.16, 0.40, 0.28];
            p
        }
        "roll" => {
            // EXCLUSIVE CINNAMOROLL SCROLL TRICK: SPREAD WING-EARS WIDE FOR A CONTINUOUS 360° CLOUD BARREL ROLL!
            let mut p = stand();
            p.rz = a;
            p.lift = 0.24 + 0.035 * (a * 2.0).sin();
            p.rx = 0.16;
            p.fan = 0.58 + 0.28 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 0.96;
            p.legs[0][1] = [-0.16, 0.42, 0.24];
            p.legs[1][1] = [0.16, 0.42, 0.24];
            p.shadow = 0.58;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.86, t);
            p.lift = 0.36 * k; p.rx = -0.10 * k;
            p.fan = 0.72 * k;
            p.eye = 2.0; p.shadow = 1.0 - 0.45 * k;
            p
        }
        "purr" => {
            // Snuggling happily with Baby Milk on head + pink hearts filling the sky!
            let mut p = sit_milk();
            p.rz = 0.10 * (a * 2.0).sin(); p.hr = 0.14 * (a * 2.0).sin();
            p.fan = 0.26 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.eye = 3.0; p.blush = 0.95;
            p.rz = 0.28 * (a * 3.0).sin(); p.hr = 0.26 * (a * 2.0).cos();
            p.fan = 0.42 * (a * 3.0).cos();
            p
        }
        "sit" => {
            let mut p = sit_milk();
            p.hr = 0.06 * a.sin();
            p
        }
        "lie" | "sleep" => {
            // Sleeping peacefully on a cloud with Baby Milk curled on head + gentle closed-eye smile!
            let mut p = sit_milk();
            p.p = [0.0, 0.20, -0.06]; p.c = [0.0, 0.34, 0.04]; p.h = [0.0, 0.58, 0.12];
            p.legs[0][1] = [-0.20, 0.18, 0.24];
            p.legs[1][1] = [0.20, 0.18, 0.24];
            p.legs[2][1] = [-0.16, 0.10, -0.10];
            p.legs[3][1] = [0.16, 0.10, -0.10];
            p.eye = 1.0; p.blush = 0.92;
            p.fan = -0.35 + 0.05 * a.sin(); // both ears fold softly around the body while sleeping
            p.lift = 0.10 + 0.03 * a.sin();
            p
        }
        "wake" => {
            let mut p = stand();
            let k = bump(0.14, 0.76, t);
            p.rx = -0.18 * k; p.fan = 0.65 * k; p.open = 0.55 * k; p.eye = 2.0;
            p
        }
        "meow" => {
            let mut p = stand();
            let k = bump(0.10, 0.84, t);
            p.lift = 0.08 + 0.12 * k; p.hp = -0.16 * k; p.hr = 0.14 * k;
            p.fan = 0.55 * k; p.ear = 0.35 * k; p.open = 0.50 * k; p.eye = 2.0;
            p
        }
        "hand" => {
            let mut p = stand();
            p.lift = 0.10 + 0.04 * (a * 2.0).sin();
            p.legs[1][1] = [0.20, 0.74 + 0.04 * (a * 2.0).sin(), 0.28];
            p.ear = 0.45; p.eye = 2.0;
            p
        }
        "no" => {
            // Bashfully hiding cheeks behind ears + shaking head 'NOPE!'
            let mut p = stand();
            p.hy = 0.40 * (a * 2.0).sin();
            p.fan = -0.42; p.blush = 1.0;
            p
        }
        "bump" => {
            let mut p = stand();
            let k = bump(0.10, 0.78, t);
            p.c[2] -= 0.14 * k; p.h[2] -= 0.14 * k; p.eye = 3.0; p.fan = 0.60 * k; p.blush = 1.0;
            p
        }
        "chase" => {
            let mut p = flutter(2.0, true);
            p.ry = a; p.rz = 0.20; p.eye = 2.0;
            p
        }
        "loading" => {
            let mut p = stand();
            p.lift = 0.12 + 0.04 * a.sin();
            p.hr = 0.16 * a.sin();
            p.fan = 0.30 * (a * 2.0).sin();
            p
        }
        _ => stand(),
    }
}

pub type Mat3 = [[f32; 3]; 3];
pub fn rx_m(a: f32) -> Mat3 { [[1.0, 0.0, 0.0], [0.0, a.cos(), -a.sin()], [0.0, a.sin(), a.cos()]] }
pub fn ry_m(a: f32) -> Mat3 { [[a.cos(), 0.0, a.sin()], [0.0, 1.0, 0.0], [-a.sin(), 0.0, a.cos()]] }
pub fn rz_m(a: f32) -> Mat3 { [[a.cos(), -a.sin(), 0.0], [a.sin(), a.cos(), 0.0], [0.0, 0.0, 1.0]] }
pub fn mul3(a: Mat3, b: Mat3) -> Mat3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { o[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]; } }
    o
}
pub fn app3(m: Mat3, v: [f32; 3]) -> [f32; 3] {
    [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2], m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2], m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]]
}
pub fn trans3(m: Mat3) -> Mat3 { [[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]] }

#[derive(Clone, Copy)]
pub struct Placement {
    pub root: Mat3,
    pub piv: f32,
    pub lift: f32,
}

impl Placement {
    pub fn new(p: &Pose3D, yaw: f32) -> Self {
        let root = mul3(ry_m(yaw + p.ry), mul3(rx_m(p.rx), rz_m(p.rz)));
        Placement { root, piv: p.piv, lift: p.lift }
    }
    pub fn inv(&self, v: [f32; 3]) -> [f32; 3] {
        let q = app3(trans3(self.root), [v[0], v[1] - self.piv - self.lift, v[2]]);
        [q[0], q[1] + self.piv, q[2]]
    }
    pub fn dir(&self, v: [f32; 3]) -> [f32; 3] { app3(trans3(self.root), v) }
    pub fn px(&self, v: [f32; 3], scale: f32) -> [f32; 2] {
        let w = app3(self.root, [v[0], v[1] - self.piv, v[2]]);
        let y = w[1] + self.piv + self.lift;
        [(AX + w[0] * PX) * scale, (AY - (y * TILT.cos() - w[2] * TILT.sin()) * PX) * scale]
    }
}

/// Catmull-Rom 7 -> 19 tail points.
pub fn tail_pts(pts: &[[f32; 3]; 7]) -> [f32; 57] {
    let mut out = [0.0f32; 57];
    let mut k = 0;
    for i in 0..7 {
        out[k..k + 3].copy_from_slice(&pts[i]); k += 3;
        if i == 6 { break; }
        let a = pts[i.saturating_sub(1)];
        let p = pts[i];
        let c = pts[i + 1];
        let d = pts[(i + 2).min(6)];
        for u in [1.0 / 3.0, 2.0 / 3.0] {
            for j in 0..3 {
                out[k] = p[j] + 0.5 * u * (c[j] - a[j] + u * (2.0 * a[j] - 5.0 * p[j] + 4.0 * c[j] - d[j] + u * (3.0 * (p[j] - c[j]) + d[j] - a[j])));
                k += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_26_clips_evaluate_cleanly_and_blend() {
        let mut b = PoseBlender::new();
        for c in ALL_CLIPS {
            for i in 0..=4 {
                let p = eval_clip(c, i as f32 / 4.0);
                assert!(p.h[1].is_finite() && p.r[0] > 0.0, "{c}");
                let t = tail_pts(&p.tail);
                assert!(t.iter().all(|v| v.is_finite()), "{c} tail");
            }
            let (blended, _) = b.step(c, 0.25, 0.03);
            assert!(blended.h[1].is_finite());
            // Verify all 26 animations of all 3 cat models & Draco Ferret never detach tails or misalign leg joints
            for i in 0..=4 {
                let cp = eval_clip(c, i as f32 / 4.0);
                let ctd = ((cp.tail[0][0] - cp.p[0]).powi(2) + (cp.tail[0][1] - cp.p[1]).powi(2) + (cp.tail[0][2] - cp.p[2]).powi(2)).sqrt();
                assert!(ctd < 0.42, "cat {c}@{i} tail detached: {ctd}");
                let fp = eval_ferret_clip(c, i as f32 / 4.0);
                let td = ((fp.tail[0][0] - fp.p[0]).powi(2) + (fp.tail[0][1] - fp.p[1]).powi(2) + (fp.tail[0][2] - (fp.p[2] - 0.08)).powi(2)).sqrt();
                assert!(td < 0.25, "ferret {c}@{i} tail detached: {td}");
                for j in [0, 1] {
                    let ld = ((fp.legs[j][0][1] - fp.c[1]).powi(2) + (fp.legs[j][0][2] - fp.c[2]).powi(2)).sqrt();
                    assert!(ld < 0.35, "ferret {c}@{i} front leg {j} detached: {ld}");
                }
                for j in [2, 3] {
                    let ld = ((fp.legs[j][0][1] - fp.p[1]).powi(2) + (fp.legs[j][0][2] - fp.p[2]).powi(2)).sqrt();
                    assert!(ld < 0.35, "ferret {c}@{i} back leg {j} detached: {ld}");
                }
            }
            for skin in [
                0.0f32, 1.0, 2.0, 3.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
                13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0,
                22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0,
            ] {
                let (bl, _) = b.step_for(skin, c, 0.35, 0.016);
                assert!(bl.h[1].is_finite() && bl.r[0] > 0.0, "blend skin={skin} {c}");
            }
        }
        // Verify continuous smoothness for vertical ('roll') and horizontal ('hroll') scroll across ALL 27 built-in models:
        // No seam jump between t=0 and t=1, no repeated vertical bounce, and 360° spinning models must rotate steadily without stalling!
        let wrap = |x: f32| (x + PI).rem_euclid(TAU) - PI;
        for clip in ["roll", "hroll"] {
            for skin in [
                0.0f32, 1.0, 2.0, 3.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
                13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0,
                22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0,
            ] {
                let p0 = eval_skin_clip(skin, clip, 0.0);
                let p1 = eval_skin_clip(skin, clip, 1.0);
                assert!((p0.lift - p1.lift).abs() < 0.02, "skin {skin} {clip} lift seam jump: {} vs {}", p0.lift, p1.lift);
                assert!(wrap(p0.rx - p1.rx).abs() < 0.02 && wrap(p0.ry - p1.ry).abs() < 0.02 && wrap(p0.rz - p1.rz).abs() < 0.02, "skin {skin} {clip} angle seam jump");
                let samples: Vec<Pose3D> = (0..=10).map(|i| eval_skin_clip(skin, clip, i as f32 / 10.0)).collect();
                let min_l = samples.iter().map(|s| s.lift).fold(f32::MAX, f32::min);
                let max_l = samples.iter().map(|s| s.lift).fold(f32::MIN, f32::max);
                assert!(max_l - min_l < 0.18, "skin {skin} {clip} bobs too much vertically ({min_l}..{max_l}) when scrolling continuously");
                // If a model rotates a full 360° on rx/ry/rz, each 10% step must advance steadily >= 0.40 rad (no mid-loop stall!)
                let mut full_spin = false;
                for (axis, get) in [("rx", (|s: &Pose3D| s.rx) as fn(&Pose3D) -> f32), ("ry", |s| s.ry), ("rz", |s| s.rz)] {
                    let sweep = (get(&p1) - get(&p0)).abs();
                    if sweep > PI * 1.5 {
                        full_spin = true;
                        for w in samples.windows(2) {
                            let d = (get(&w[1]) - get(&w[0])).abs();
                            assert!(d >= 0.40, "skin {skin} {clip} {axis} stalled mid-loop: step={d}");
                        }
                    }
                }
                if clip == "hroll" || matches!(skin as i32, 0 | 1 | 2 | 6..=31) {
                    assert!(full_spin, "skin {skin} {clip} must perform a full continuous 360-degree spin");
                }
            }
        }
        // Regression check for spin-reversal bug when starting reverse scroll (t=0.97) or stopping scroll (t=0.75 -> idle):
        // PoseBlender MUST take the shortest angular arc (lerp_ang), never spinning backward 350°!
        let mut rb = PoseBlender::new();
        let _ = rb.step_for(9.0, "idle", 0.0, 0.016);
        let (mid_up, _) = rb.step_for(9.0, "roll", 0.97, 0.05);
        assert!(wrap(mid_up.rx).abs() < 0.35, "entering reverse roll must take shortest arc, got rx={}", mid_up.rx);
        for i in 0..8 { let _ = rb.step_for(9.0, "roll", (0.75 + i as f32 * 0.01) % 1.0, 0.02); }
        let (exit_p, _) = rb.step_for(9.0, "idle", 0.0, 0.05);
        assert!(wrap(exit_p.rx) < 0.0, "exiting roll from 270° must finish shortest arc forward (negative wrapped angle), got {}", wrap(exit_p.rx));
    }

    #[test] fn audit_all_29_skins_32_clips_invariants() {
        let wrap = |x: f32| (x + PI).rem_euclid(TAU) - PI;
        let dist3 = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        for sk in 0..=31 {
            let skin = sk as f32;
            for &clip in &ALL_CLIPS {
                let spec = clip_spec(clip);
                for &t in &[0.0f32, 0.25, 0.5, 0.75, 1.0] {
                    let p = eval_skin_clip(skin, clip, t);
                    let finite3 = |v: [f32; 3]| v.iter().all(|x| x.is_finite());
                    assert!(finite3(p.p) && finite3(p.c) && finite3(p.h), "skin={sk} clip={clip} t={t} non-finite body");
                    assert!(p.r.iter().all(|x| x.is_finite() && *x > 0.0), "skin={sk} clip={clip} t={t} invalid torso radius");
                    assert!(p.legs.iter().all(|l| finite3(l[0]) && finite3(l[1])), "skin={sk} clip={clip} t={t} non-finite legs");
                    assert!(p.tail.iter().all(|pt| finite3(*pt)), "skin={sk} clip={clip} t={t} non-finite tail");
                    assert!([p.hy, p.hp, p.hr, p.rx, p.ry, p.rz, p.lift, p.fan, p.morph, p.open, p.eye, p.blink].iter().all(|x| x.is_finite()),
                        "skin={sk} clip={clip} t={t} non-finite channel");
                    // Tailed species must keep tail[0] anchored near pelvis p across all clips
                    if matches!(sk, 0 | 1 | 2 | 3 | 9 | 10 | 19 | 22 | 25 | 26) {
                        let d = dist3(p.tail[0], p.p);
                        assert!(d < 0.34, "skin={sk} clip={clip} t={t} detached tail root: dist(tail[0], p)={d:.3}");
                    }
                }
                if spec.looped {
                    let p0 = eval_skin_clip(skin, clip, 0.0);
                    let p1 = eval_skin_clip(skin, clip, 1.0);
                    assert!(dist3(p0.p, p1.p) < 0.04 && dist3(p0.c, p1.c) < 0.04 && dist3(p0.h, p1.h) < 0.04,
                        "skin={sk} looped clip={clip} body seam jump: p={:?} vs {:?}", p0.p, p1.p);
                    assert!((p0.lift - p1.lift).abs() < 0.04, "skin={sk} looped clip={clip} lift seam jump: {} vs {}", p0.lift, p1.lift);
                    assert!(wrap(p0.rx - p1.rx).abs() < 0.05 && wrap(p0.ry - p1.ry).abs() < 0.05 && wrap(p0.rz - p1.rz).abs() < 0.05,
                        "skin={sk} looped clip={clip} rot seam jump: ({},{},{}) vs ({},{},{})", p0.rx, p0.ry, p0.rz, p1.rx, p1.ry, p1.rz);
                    for i in 0..4 {
                        assert!(dist3(p0.legs[i][1], p1.legs[i][1]) < 0.06,
                            "skin={sk} looped clip={clip} foot[{i}] seam jump: {:?} vs {:?}", p0.legs[i][1], p1.legs[i][1]);
                    }
                }
            }
        }
        // Species switch must snap cleanly without blending incompatible skeletons
        let mut bl = PoseBlender::new();
        let _ = bl.step_for(3.0, "idle", 0.0, 0.016);
        let (sw, blending) = bl.step_for(13.0, "idle", 0.0, 0.016);
        assert!(!blending, "switching species must snap cleanly");
        assert!(dist3(sw.p, eval_skin_clip(13.0, "idle", 0.0).p) < 1e-4);
    }
}
