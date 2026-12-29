//! Động tác 3D của Gấu & Mèo Cam (port từ tools/bake/poses.js) + bộ blend mượt giữa các trạng thái.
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
        "both" => ClipSpec { ms: 460, looped: false, fx: "impact" },
        "double" => ClipSpec { ms: 480, looped: false, fx: "impact" },
        "hold" => ClipSpec { ms: 700, looped: true, fx: "hold" },
        "file" => ClipSpec { ms: 620, looped: true, fx: "file" },
        "drag" => ClipSpec { ms: 620, looped: true, fx: "yarn" },
        "roll" => ClipSpec { ms: 480, looped: true, fx: "roll" },
        "meow" => ClipSpec { ms: 900, looped: false, fx: "meow" },
        "purr" => ClipSpec { ms: 1100, looped: true, fx: "purr" },
        "dizzy" => ClipSpec { ms: 2600, looped: false, fx: "dizzy" },
        "hop" => ClipSpec { ms: 420, looped: false, fx: "hop" },
        "rage" => ClipSpec { ms: 1100, looped: false, fx: "rage" },
        "chase" => ClipSpec { ms: 760, looped: true, fx: "chase" },
        "hand" => ClipSpec { ms: 1300, looped: true, fx: "hand" },
        "no" => ClipSpec { ms: 900, looped: true, fx: "no" },
        "skid" => ClipSpec { ms: 420, looped: false, fx: "dust" },
        "bump" => ClipSpec { ms: 620, looped: false, fx: "bump" },
        "play" => ClipSpec { ms: 2200, looped: true, fx: "play" },
        _ => ClipSpec { ms: 3200, looped: true, fx: "" },
    }
}

pub const ALL_CLIPS: [&str; 27] = [
    "idle", "walk", "run", "sit", "loading", "lie", "sleep", "wake", "left", "right", "both", "double", "hold",
    "file", "drag", "roll", "meow", "purr", "dizzy", "hop", "rage", "chase", "hand", "no", "skid", "bump", "play",
];

fn sm(a: f32, b: f32, x: f32) -> f32 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn bump(a: f32, b: f32, x: f32) -> f32 {
    if x > a && x < b { ((x - a) / (b - a) * PI).sin().powi(2) } else { 0.0 }
}
fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn lerp3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)] }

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
        open: lerp(a.open, b.open, k), blush: lerp(a.blush, b.blush, k), ear: lerp(a.ear, b.ear, k),
        rx: lerp(a.rx, b.rx, k), ry: lerp(a.ry, b.ry, k), rz: lerp(a.rz, b.rz, k),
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

const TAIL_UP: [[f32; 3]; 7] = [
    [0.0, 0.56, -0.48], [0.0, 0.64, -0.64], [0.0, 0.80, -0.74], [0.01, 0.98, -0.77],
    [0.03, 1.14, -0.73], [0.06, 1.27, -0.67], [0.09, 1.36, -0.62],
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
    p.tail = [[0.0, 0.16, -0.50], [0.20, 0.09, -0.68], [0.46, 0.085, -0.70], [0.68, 0.11, -0.62], [0.84, 0.20, -0.50], [0.89, 0.34, -0.42], [0.82, 0.47, -0.40]];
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
    p.tail = [[0.0, 0.18, -0.54], [0.18, 0.09, -0.68], [0.40, 0.085, -0.62], [0.54, 0.085, -0.42], [0.58, 0.085, -0.20], [0.56, 0.085, 0.02], [0.48, 0.09, 0.18]];
    p
}

fn sleep_pose() -> Pose3D {
    let mut p = lie_pose();
    p.h = [0.06, 0.40, 0.38]; p.hp = 0.22; p.hr = -0.14; p.hy = 0.18; p.eye = 1.0; p.c = [0.0, 0.26, 0.12];
    p
}

fn ball_pose() -> Pose3D {
    let mut p = STAND;
    p.p = [0.0, 0.40, -0.12]; p.c = [0.0, 0.40, 0.10]; p.r = [0.36, 0.34]; p.h = [0.0, 0.50, 0.24]; p.hp = 0.55;
    p.legs = [
        [[-0.16, 0.32, 0.18], [-0.12, 0.16, 0.40]], [[0.16, 0.32, 0.18], [0.12, 0.16, 0.40]],
        [[-0.18, 0.28, -0.10], [-0.16, 0.10, 0.16]], [[0.18, 0.28, -0.10], [0.16, 0.10, 0.16]],
    ];
    p.rl = [0.12, 0.12, 0.18, 0.18]; p.eye = 1.0;
    p.tail = [[0.0, 0.24, -0.44], [0.10, 0.12, -0.44], [0.22, 0.06, -0.32], [0.30, 0.05, -0.14], [0.32, 0.08, 0.04], [0.30, 0.14, 0.20], [0.24, 0.22, 0.32]];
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
    for (i, q) in p.tail.iter_mut().enumerate() { q[0] += i as f32 * 0.05; q[1] -= 0.30; q[2] += 0.02; }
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
    for q in &mut p.tail { q[1] += 0.12; q[2] += 0.06; }
    p
}

/// Đuôi uốn sóng hình số 8 trong không gian 3D (lan truyền từ gốc ra ngọn có độ trễ pha cả X, Y, Z).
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
/// Nhịp thở hữu cơ có độ trễ giữa ngực (phồng trước) và bụng (phồng sau 0.45 rad).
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

/// Nhịp bước chân bất đối xứng kiểu thú thật: 58% thời gian đạp chắc mặt đất đẩy thân, 42% vung chân nhanh có vòng cung.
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
    // Dồn trọng tâm hông/vai theo nhịp chân + giữ đầu ổn định chống rung kiểu mèo thật (Head Stabilization)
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
    // Lấy đà sâu (anticipation): rụt vai, dồn trọng tâm sang chân trụ, nghiêng đầu nhắm
    let mut up = STAND;
    up.legs[i] = [[x, 0.54, 0.18], [x * 3.1, 0.98, 0.34]];
    up.rz = -0.10 * side; up.hr = -0.22 * side; up.h[0] -= 0.08 * side; up.p[1] -= 0.04; up.c[1] += 0.08; up.h[1] += 0.07; up.grump = 1.0; up.ear = -0.2;
    // Vung vả nhanh + ép dẹt tiếp lực (snap impact)
    let mut hit = STAND;
    hit.legs[i] = [[x, 0.40, 0.36], [0.03 * side, 0.075, 0.78]];
    hit.rz = 0.09 * side; hit.hr = 0.15 * side; hit.hp = 0.26; hit.h[1] -= 0.12; hit.h[2] += 0.18; hit.c[1] -= 0.09; hit.c[2] += 0.12; hit.grump = 1.0; hit.ear = 0.72;
    // Bật hồi đàn hồi (elastic follow-through)
    let mut rec = STAND;
    rec.c[1] += 0.03; rec.h[1] += 0.04; rec.hr = -0.04 * side;
    keys(t, &[(0.0, STAND), (0.28, up), (0.44, hit), (0.64, hit), (0.86, rec), (1.0, STAND)])
}

pub fn eval_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    match name {
        "idle" => {
            let mut p = STAND; breathe(&mut p, t, 0.012); wag(&mut p, 0.13, t, 1.0);
            // Ngó nghiêng tò mò nhẹ nhàng để lúc đứng yên vẫn có hồn, không bị đơ
            let look = bump(0.18, 0.56, t) - bump(0.68, 0.94, t) * 0.65;
            p.hy = 0.14 * look;
            p.hr = -0.07 * look;
            p.blink = bump(0.60, 0.70, t); p.ear = 0.45 * bump(0.30, 0.38, t); p
        }
        "walk" => {
            let mut p = gait(t, 0.19, 0.16, [0.0, 0.5, 0.5, 0.0], 0.042, 0.032);
            p.rx = 0.055 * (t * TAU).sin();
            p
        }
        "run" => {
            // Bật nhảy chạy nước rút siêu dẻo dai kiểu mèo thật (airborne hang-time + uốn thân + ngẩng/cúi theo nhịp bật)
            let a = t * TAU;
            let mut p = gait(t, 0.50, 0.28, [0.06, 0.0, 0.56, 0.50], 0.145, 0.19);
            let stretch = a.cos() * 0.11;
            let air = (-a.cos()).max(0.0);
            p.c[2] += stretch; p.h[2] += stretch * 1.15; p.p[2] -= stretch;
            p.lift = 0.185 * air;
            p.shadow = 1.0 - 0.42 * air;
            p.rx = 0.185 * a.sin();
            p.hp = -0.06 - 0.10 * a.sin(); p.grump = 1.0; p.ear = 0.85;
            for (i, q) in p.tail.iter_mut().enumerate() { q[1] -= 0.06 * i as f32; q[2] -= 0.06 * i as f32; }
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
            // Đuôi khẽ co giật mơ màng trong lúc ngủ
            let tw = bump(0.22, 0.34, t) * (t * 48.0).sin() * 0.045;
            for (i, q) in p.tail.iter_mut().enumerate().skip(2) { q[0] += tw * (i as f32 / 6.0); }
            p
        }
        "wake" => {
            let mut st = crouch_pose();
            st.c[1] = 0.22; st.h = [0.0, 0.46, 0.42]; st.p[1] = 0.64; st.open = 1.0; st.eye = 1.0; st.hp = -0.26;
            st.legs[0][1] = [-0.16, 0.075, 0.56]; st.legs[1][1] = [0.16, 0.075, 0.56];
            for (i, q) in st.tail.iter_mut().enumerate() { q[1] += 0.16 + 0.03 * i as f32; q[2] += 0.04 * i as f32; }
            keys(t, &[(0.0, sleep_pose()), (0.32, st), (0.66, st), (1.0, STAND)])
        }
        "left" => swat(t, 1.0),
        "right" => swat(t, -1.0),
        "both" => keys(t, &[(0.0, STAND), (0.32, rear_pose()), (0.54, slam_pose()), (0.72, slam_pose()), (1.0, STAND)]),
        "double" => {
            // Lắc mông rình mồi -> bật vọt duỗi dài trên không -> đập ép dẹt -> nhún nảy đứng dậy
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
        "roll" => { let mut p = ball_pose(); p.rx = t * TAU; p.piv = 0.40; p }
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
            back.rz = 1.57; back.piv = 0.30; back.eye = 3.0; back.open = 0.55; back.grump = 0.3; back.lift = 0.04;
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
            // Ép dẹt lấy đà (deep squash) -> duỗi dài phóng cao (stretch) -> tiếp đất ép dẹt -> nảy nhẹ hồi dáng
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
            for (i, q) in p.tail.iter_mut().enumerate() { q[0] += 0.11 * i as f32; q[1] = 0.52 + 0.02 * i as f32; q[2] += 0.10 * i as f32; }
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
            // Phanh gấp: ngả người về sau, 4 chân duỗi ra trước đạp phanh, đuôi văng ngược về trước theo quán tính, rồi bật hồi
            let mut s = STAND;
            s.rx = -0.22; s.p[2] -= 0.12; s.c[2] -= 0.09; s.c[1] -= 0.03; s.p[1] -= 0.15; s.h[2] -= 0.12; s.hp = 0.18;
            for (i, l) in s.legs.iter_mut().enumerate() { l[1][2] += if i < 2 { 0.30 } else { 0.25 }; }
            for (i, q) in s.tail.iter_mut().enumerate() { q[1] += 0.06 * i as f32; q[2] += 0.07 * i as f32; }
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
            // Tự bày trò chơi vồ & tát bóng nảy qua lại vui vẻ (hoàn toàn riêng biệt, không giống drag file!)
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

/// Quintic C2 smoothstep (khớp mượt cả vị trí lẫn vận tốc khi chuyển động tác).
fn quintic(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (10.0 - 15.0 * u + 6.0 * u * u)
}

/// Pha mượt giữa hai động tác bằng Quintic Inertialization: bảo toàn cả vị trí lẫn đà vận tốc
/// của tư thế cũ rồi triệt tiêu mượt bậc 5 (C2), không bị khựng khi cắt ngang chạy sang click/lăn/phanh.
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
        let sk = if skin > 4.5 { 3 } else if skin > 3.5 { 2 } else if skin > 2.5 { 1 } else { 0 };
        if clip != self.clip || sk != self.skin_key {
            let inv = (1.0 / self.prev_dt.max(0.008)).min(60.0);
            let clamp_v = |v: f32| v.clamp(-2.4, 2.4);
            for i in 0..3 {
                self.vel_p[i] = clamp_v((self.last.p[i] - self.prev.p[i]) * inv);
                self.vel_c[i] = clamp_v((self.last.c[i] - self.prev.c[i]) * inv);
                self.vel_h[i] = clamp_v((self.last.h[i] - self.prev.h[i]) * inv);
            }
            self.vel_lift = clamp_v((self.last.lift - self.prev.lift) * inv);
            self.vel_rx = clamp_v((self.last.rx - self.prev.rx) * inv);
            self.vel_rz = clamp_v((self.last.rz - self.prev.rz) * inv);
            self.from = self.last;
            self.clip = clip;
            self.skin_key = sk;
            self.blend = 0.0;
            self.dur = match clip {
                "left" | "right" | "both" | "double" | "hop" | "skid" | "bump" | "rage" => 0.085,
                "sit" | "lie" | "sleep" | "wake" | "idle" => 0.21,
                _ => 0.135,
            };
        }
        let target = match sk {
            3 => eval_manta_clip(clip, t),
            2 => eval_kitsune_clip(clip, t),
            1 => eval_ferret_clip(clip, t),
            _ => eval_clip(clip, t),
        };
        let mut out = if self.blend < 1.0 {
            self.blend = (self.blend + dt / self.dur).min(1.0);
            let u = self.blend;
            let mut m = mix(&self.from, &target, quintic(u));
            // Xung đà vận tốc triệt tiêu mượt bậc 5: h(u) = u * (1 - u)^3 * dur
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

/// Bộ 26 hoạt ảnh thiết kế riêng cho Draco Ferret (chồn sương trắng thân sợi mì dài thấp, cổ cong dài, chân ngắn cũn, không giống mèo).
pub fn eval_ferret_clip(name: &str, t: f32) -> Pose3D {
    let t = t.clamp(0.0, 1.0);
    let a = t * TAU;
    // Đuôi chồn sương bông xù uốn chữ S kéo dài sát sàn rồi cong vút ở chóp
    const F_TAIL: [[f32; 3]; 7] = [
        [0.0, 0.22, -0.64], [0.04, 0.16, -0.82], [0.10, 0.15, -0.98],
        [0.14, 0.22, -1.10], [0.12, 0.34, -1.16], [0.06, 0.46, -1.14], [0.02, 0.56, -1.06],
    ];
    // Dáng chồn sương chuẩn: thân ống siêu dài nằm thấp sát mặt đất, 4 chân ngắn cũn, cổ dài vươn cao đánh hơi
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
        // Đứng nhòm thẳng đứng đặc trưng chồn sương (Periscoping / Meerkat pose)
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
        p.tail = [[0.0, 0.14, -0.32], [0.20, 0.10, -0.54], [0.46, 0.10, -0.60], [0.70, 0.15, -0.54], [0.88, 0.26, -0.40], [0.94, 0.40, -0.26], [0.88, 0.52, -0.18]];
        p
    };
    let sleep_p = || -> Pose3D {
        // Ferret Dead Sleep: cuộn tròn thành bánh rán trắng mềm xèo
        let mut p = F_STAND;
        p.p = [0.0, 0.17, -0.38]; p.c = [0.0, 0.18, 0.20]; p.h = [0.14, 0.22, 0.44];
        p.hp = 0.22; p.hr = -0.20; p.hy = 0.36; p.eye = 1.0;
        p.legs[0][1] = [-0.12, 0.05, 0.42]; p.legs[1][1] = [0.12, 0.05, 0.42];
        p.legs[2][1] = [-0.18, 0.05, -0.22]; p.legs[3][1] = [0.18, 0.05, -0.22];
        p.tail = [[0.0, 0.13, -0.50], [0.24, 0.10, -0.58], [0.44, 0.10, -0.44], [0.52, 0.10, -0.18], [0.48, 0.10, 0.08], [0.36, 0.12, 0.26], [0.22, 0.14, 0.36]];
        p
    };
    let war_hop = |phase: f32, high: f32| -> Pose3D {
        // Weasel War Dance: cong vòm lưng cao, nhảy ngang tưng tưng, há miệng cười toe, đuôi xù chổi chai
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
        p.tail = [[0.0, 0.46, -0.44], [0.08 * side, 0.68, -0.60], [0.16 * side, 0.90, -0.66], [0.20 * side, 1.12, -0.60], [0.16 * side, 1.28, -0.48], [0.08 * side, 1.38, -0.36], [0.0, 1.44, -0.28]];
        p
    };

    let mut p = match name {
        "idle" => {
            // Dáng chồn sương tò mò: cổ vươn cong đánh hơi, mũi nhấp nhẹ, đuôi lắc mềm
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
            // Đi kiểu sâu đo kết hợp lắc thân uốn sóng mềm kiểu chồn sương (ferret noodle bound)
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
            // Gắn khớp hông theo lưng cong để chân luôn liền mạch 100%
            for i in [0, 1] { p.legs[i][0][0] += p.c[0]; p.legs[i][0][1] = p.c[1] - 0.05; p.legs[i][0][2] = p.c[2] + 0.02; }
            for i in [2, 3] { p.legs[i][0][0] += p.p[0]; p.legs[i][0][1] = p.p[1] - 0.04; p.legs[i][0][2] = p.p[2] + 0.02; }
            // 2 chân trước bước cặp, 2 chân sau thu cặp kiểu chồn thật với nhịp đạp bất đối xứng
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
            // Ferret Zoomies: bật vọt sợi mì cực dẻo, uốn sóng thân, bay lên không trung, há miệng vui & xù đuôi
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
            // Duỗi thân sợi mì siêu dài vươn vai
            let mut st = F_STAND;
            st.p = [0.0, 0.44, -0.58]; st.c = [0.0, 0.22, 0.34]; st.h = [0.0, 0.42, 0.64];
            st.open = 0.85; st.eye = 1.0; st.hp = -0.22;
            st.legs[0] = [[-0.12, 0.20, 0.34], [-0.14, 0.06, 0.66]];
            st.legs[1] = [[0.12, 0.20, 0.34], [0.14, 0.06, 0.66]];
            st.legs[2][0] = [-0.13, 0.40, -0.56]; st.legs[3][0] = [0.13, 0.40, -0.56];
            for q in &mut st.tail { q[1] += 0.22; }
            keys(t, &[(0.0, sleep_p()), (0.35, st), (0.70, st), (1.0, F_STAND)])
        }
        "left" | "right" => {
            // Boop nhanh đầy năng lượng bằng chân trước
            let side = if name == "left" { 1.0 } else { -1.0 };
            let i = if side < 0.0 { 0 } else { 1 };
            let x = 0.12 * side;
            let mut up = F_STAND;
            up.c[1] += 0.10; up.h[1] += 0.10; up.hr = -0.14 * side; up.blush = 0.75;
            up.legs[i] = [[x, up.c[1] - 0.02, 0.28], [x * 2.0, 0.66, 0.46]];
            let mut hit = F_STAND;
            hit.c[2] += 0.10; hit.h[2] += 0.14; hit.hp = 0.18; hit.hr = 0.10 * side; hit.open = 0.4;
            hit.legs[i] = [[x, hit.c[1] - 0.02, 0.36], [0.04 * side, 0.06, 0.74]];
            keys(t, &[(0.0, F_STAND), (0.28, up), (0.48, hit), (0.68, hit), (1.0, F_STAND)])
        }
        "both" | "double" => {
            // Malfoy Bounce! Tưng cao lên không trung vẫy chân như trong Harry Potter!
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
            // Ép thân sợi mì sát sàn rình mồi, ngoáy mông
            let mut p = F_STAND;
            p.p[1] = 0.24; p.c[1] = 0.22; p.h[1] = 0.46; p.h[2] = 0.58;
            let k = (a * 2.0).sin() * 0.08;
            p.p[0] += k; p.legs[2][0][0] += k; p.legs[3][0][0] += k;
            for (i, q) in p.tail.iter_mut().enumerate() { q[0] += k * (1.0 + i as f32 * 0.5); }
            p
        }
        "drag" | "file" => {
            // Chồn sương ăn trộm kéo đồ lấp lánh (Golden Snitch / Thư Hogwarts)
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
            // Lăn tròn kiểu sợi mì dẻo (barrel-roll): thu gọn 4 chân + cuộn đuôi liền khít theo mông
            let mut p = F_STAND;
            p.p = [0.0, 0.34, -0.30]; p.c = [0.0, 0.34, 0.20]; p.h = [0.0, 0.48, 0.44];
            p.legs = [
                [[-0.12, 0.30, 0.22], [-0.14, 0.16, 0.32]], [[0.12, 0.30, 0.22], [0.14, 0.16, 0.32]],
                [[-0.13, 0.30, -0.30], [-0.14, 0.16, -0.36]], [[0.13, 0.30, -0.30], [0.14, 0.16, -0.36]],
            ];
            p.tail = [
                [0.0, 0.34, -0.38], [0.06, 0.30, -0.54], [0.14, 0.28, -0.68],
                [0.20, 0.34, -0.78], [0.18, 0.44, -0.82], [0.10, 0.54, -0.78], [0.02, 0.60, -0.70],
            ];
            p.rz = a; p.piv = 0.34; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "meow" => {
            // Kêu DOOK! ngẩng đầu cười rạng rỡ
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
            // Weasel War Dance xù lông đuôi giận dỗi siêu cưng
            let mut p = war_hop(t * 1.5, 0.26);
            p.open = 0.9; p.ear = 0.8; p.blush = 0.9;
            p
        }
        "dizzy" => {
            let mut back = F_STAND;
            back.rz = 1.57; back.piv = 0.26; back.eye = 3.0; back.open = 0.5; back.lift = 0.04;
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
            for (i, q) in p.tail.iter_mut().enumerate() { q[0] += 0.12 * i as f32; q[1] = 0.36 + 0.02 * i as f32; q[2] += 0.14 * i as f32; }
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
            for (i, q) in sk.tail.iter_mut().enumerate() { q[1] += 0.14 * i as f32; }
            keys(t, &[(0.0, sk), (0.60, sk), (1.0, F_STAND)])
        }
        "bump" => {
            let mut bn = F_STAND;
            bn.c[2] -= 0.14; bn.h[2] -= 0.18; bn.h[1] += 0.08; bn.eye = 3.0; bn.open = 0.6;
            keys(t, &[(0.0, F_STAND), (0.25, bn), (0.65, bn), (1.0, F_STAND)])
        }
        "play" => {
            // Draco Ferret đứng nhòm nhảy vồ trái Golden Snitch bay lượn hình số 8 trên đầu!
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
    // Khóa gốc đuôi bám sát mông p.p trong mọi động tác (không bao giờ bị đứt đuôi khi lăn/chạy/vươn vai!)
    let dx = p.p[0] - p.tail[0][0];
    let dy = p.p[1] - p.tail[0][1];
    let dz = (p.p[2] - 0.08) - p.tail[0][2];
    if dx * dx + dy * dy + dz * dz > 0.015 {
        for q in &mut p.tail { q[0] += dx; q[1] += dy; q[2] += dz; }
    }
    p
}

/// Bộ 27 hoạt ảnh 3D sáng tạo riêng 100% cho Hồ Ly Cửu Vĩ (không bê động tác mèo):
/// - Quạt 9 đuôi xòe mềm mại (`fan: 0.35..1.0`)
/// - HÓA NGƯỜI tiểu hồ ly tinh áo đỏ tóc trắng-hồng (`morph: 1.0`) trong `sit` (thổi sáo), `purr` (cười tim bay), `meow`, `loading`, `dizzy`
/// - Chạy lướt bay linh thú, xoay lưng vẩy đuôi, xòe 9 đuôi hình tim, nâng bát lửa, lướt vòng không trung!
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
        // Biến hình mượt có búp khói trắng: 0..0.14 hóa người, 0.14..0.86 giữ dáng tiểu hồ ly ngồi xếp bằng rõ chân & tay áo rộng, 0.86..1.0 biến lại cáo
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
            // 2 tay áo rộng tách rõ khỏi thân + 2 chân ngồi xếp bằng có đầu gối & bàn chân ló rõ dưới vạt váy đỏ!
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
            // Đứng linh thú thanh thoát, khẽ bồng bềnh & từ từ xòe quạt 9 đuôi theo nhịp thở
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
            // Bước kiệu cáo kiêu sa (Fox Prance): chân nhấc cao duyên dáng, đầu giữ vững, 9 đuôi lượn mềm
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
            // Lướt bay linh thú (Spirit Hover-Dash): bay là là trên không, 4 chân thu gọn, 9 đuôi xòe quạt rực rỡ!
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
            // HÓA NGƯỜI ngồi xếp bằng thổi sáo ngang (có búp khói biến hình vào/ra + rõ chân & tay áo rộng)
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
            // HÓA NGƯỜI cười híp mắt, nghiêng đầu hạnh phúc, giơ 2 tay áo + tim hồng bay!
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
            // Xoay người trong 9 đuôi -> HÓA NGƯỜI cười tươi vẫy tay chào!
            let mut p = maiden(2.0, 0.65 * bump(0.16, 0.84, t), 0.85);
            p.ry = TAU * bump(0.04, 0.22, t);
            if p.morph > 0.3 {
                p.legs[1][1] = lerp3(p.legs[1][1], [0.34, 0.96 + 0.10 * (a * 3.0).sin(), 0.22], p.morph);
                p.lift = 0.06 * bump(0.16, 0.84, t);
            }
            p
        }
        "loading" => {
            // HÓA NGƯỜI ngồi ôm quả đào / cầu linh hồn chờ đợi
            let mut p = maiden(2.0, 0.0, 0.60);
            if p.morph > 0.3 {
                p.legs[0][1] = lerp3(p.legs[0][1], [-0.10, 0.54 + 0.03 * (a * 2.0).sin(), 0.30], p.morph);
                p.legs[1][1] = lerp3(p.legs[1][1], [0.10, 0.54 + 0.03 * (a * 2.0).sin(), 0.30], p.morph);
            }
            p
        }
        "dizzy" => {
            // HÓA NGƯỜI choáng váng, ôm cốc trà lắc lư + hoa mắt
            let mut p = maiden(3.0, 0.45, 0.55);
            if p.morph > 0.3 {
                p.rz = 0.22 * (a * 3.0).sin() * p.morph;
                p.hr = -0.18 * (a * 3.0).cos() * p.morph;
                p.hy = 0.24 * (a * 2.0).sin() * p.morph;
            }
            p
        }
        "left" => {
            // Nhún người vung chân phải phóng tia lửa hồ ly + bung quạt 9 đuôi!
            let mut up = K_STAND;
            up.fan = 1.0; up.lift = 0.10; up.rz = -0.10; up.hr = -0.14;
            up.legs[1][1] = [0.28, 0.82, 0.48];
            let mut cast = K_STAND;
            cast.fan = 1.0; cast.c[2] += 0.12; cast.h[2] += 0.14; cast.hp = 0.16; cast.open = 0.45;
            cast.legs[1][1] = [0.04, 0.16, 0.74];
            keys(t, &[(0.0, K_STAND), (0.28, up), (0.50, cast), (0.74, cast), (1.0, K_STAND)])
        }
        "right" => {
            // Xoay lưng 180° tinh nghịch vẩy quạt 9 đuôi quét điểm click rồi quay lại (y hệt bản gốc!)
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
            // Nhảy bật lên tụ lửa hồ ly đập 2 chân trước kèm 9 đuôi bung cực đại
            let mut air = fox_sit();
            air.fan = 1.0; air.lift = 0.26; air.rx = -0.14; air.open = 0.55; air.shadow = 0.6;
            air.legs[0][1] = [-0.24, 0.84, 0.46]; air.legs[1][1] = [0.24, 0.84, 0.46];
            let mut hit = K_STAND;
            hit.fan = 1.0; hit.c[1] -= 0.10; hit.h[1] -= 0.12; hit.legs[0][1] = [-0.14, 0.075, 0.68]; hit.legs[1][1] = [0.14, 0.075, 0.68];
            keys(t, &[(0.0, K_STAND), (0.34, air), (0.56, hit), (0.76, hit), (1.0, K_STAND)])
        }
        "double" => {
            // Quay lưng xòe trọn 9 đuôi tạo hình trái tim hồng khổng lồ rồi bật xoay lại (y hệt bản gốc!)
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
            // Ngồi thẳng 2 chân trước nâng chiếc bát lửa hồ ly đỏ-vàng niệm chú (y hệt bản gốc!)
            let mut p = fox_sit();
            p.fan = 0.85;
            p.eye = 1.0; p.hp = 0.12;
            p.legs[0][1] = [-0.10, 0.48 + 0.03 * (a * 2.0).sin(), 0.46];
            p.legs[1][1] = [0.10, 0.48 + 0.03 * (a * 2.0).sin(), 0.46];
            wag(&mut p, 0.12, t, 1.5);
            p
        }
        "drag" | "file" => {
            // Ngồi giữa quạt 9 đuôi xòe rộng, ôm cuộn chỉ / chiếu chỉ đỏ lắc nhẹ duyên dáng
            let mut p = fox_sit();
            p.fan = 1.0;
            p.hr = 0.12 * a.sin();
            p.legs[0][1] = [-0.12, 0.36 + 0.05 * a.sin(), 0.48];
            p.legs[1][1] = [0.12, 0.36 - 0.05 * a.sin(), 0.48];
            wag(&mut p, 0.16, t, 2.0);
            p
        }
        "roll" => {
            // Quả cầu cáo lửa xoay tròn 360° kèm 9 đuôi quấn lửa hồ ly!
            let mut p = K_STAND;
            p.fan = 0.95; p.eye = 2.0; p.lift = 0.16; p.rx = a; p.piv = 0.42;
            p.p = [0.0, 0.38, -0.12]; p.c = [0.0, 0.40, 0.10]; p.h = [0.0, 0.56, 0.24];
            p
        }
        "hop" => {
            // Nhảy bay giữa vòng tròn 6 ngọn lửa hồ ly đỏ-xanh (y hệt bản gốc!)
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
            // Nổi giận linh thú: 9 đuôi dựng phồng cực đại, mắt sắc, phun lửa hồ ly đỏ & xanh!
            let mut p = fox_sit();
            p.fan = 1.0; p.grump = 1.2; p.open = 0.85; p.ear = 0.95; p.blush = 0.85;
            p.lift = 0.12 + 0.04 * (a * 6.0).sin().abs();
            p.p[0] += 0.025 * (a * 12.0).sin(); p.c[0] -= 0.025 * (a * 12.0).sin();
            wag(&mut p, 0.24, t, 5.0);
            p
        }
        "chase" => {
            // Lướt bay xoay vòng trên không trung như tiên hồ ly duỗi dài (y hệt bản gốc!)
            let mut p = K_STAND;
            p.fan = 1.0; p.lift = 0.32 + 0.06 * (a * 2.0).sin(); p.shadow = 0.50;
            p.ry = a; p.rz = 0.28; p.rx = 0.18; p.hy = 0.45;
            p.legs[0][1] = [-0.14, 0.28, 0.48]; p.legs[1][1] = [0.14, 0.28, 0.48];
            p.legs[2][1] = [-0.14, 0.26, -0.52]; p.legs[3][1] = [0.14, 0.26, -0.52];
            p
        }
        "skid" => {
            // Trượt phanh nghiêng thân duyên dáng, 9 đuôi văng ngang giữ thăng bằng
            let mut s = K_STAND;
            s.fan = 1.0; s.rx = -0.20; s.rz = 0.22; s.p[1] -= 0.12; s.c[2] -= 0.08; s.ear = -0.4; s.open = 0.30;
            for l in &mut s.legs { l[1][2] += 0.28; }
            keys(t, &[(0.0, s), (0.58, s), (1.0, K_STAND)])
        }
        "bump" => {
            // Giật lùi xòe bung 9 đuôi che thân, hoa mắt sao vàng
            let mut b = fox_sit();
            b.fan = 1.0; b.c[2] -= 0.12; b.h[2] -= 0.14; b.eye = 3.0; b.open = 0.55; b.hp = -0.18;
            keys(t, &[(0.0, K_STAND), (0.25, b), (0.72, b), (1.0, K_STAND)])
        }
        "hand" => {
            // Ngồi nghiêng duyên dáng đưa 1 chân chỉ + vẫy đuôi nhẹ
            let mut p = fox_sit();
            p.fan = 0.65;
            p.legs[1][1] = [0.22, 0.46 + 0.06 * (a * 2.0).sin(), 0.56];
            p.hy = 0.18; p.hr = -0.12;
            wag(&mut p, 0.14, t, 1.0);
            p
        }
        "no" => {
            // Ngồi khoanh chân lắc đầu phụng phịu chau mày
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
            // Cuộn tròn ngủ say với quạt 9 đuôi ôm sau lưng làm chiếc gối lông khổng lồ!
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
            // Bung mạnh 9 đuôi vươn vai ngẩng đầu dậy
            let mut st = K_STAND;
            st.fan = 1.0; st.c[1] = 0.26; st.p[1] = 0.62; st.h = [0.0, 0.54, 0.40]; st.open = 0.85; st.eye = 1.0; st.hp = -0.24;
            keys(t, &[(0.0, fox_sit()), (0.38, st), (0.72, st), (1.0, K_STAND)])
        }
        "play" => {
            // Điệu múa Hồ Ly tung hứng 3 ngọn lửa hồ ly đỏ-xanh, xoay nhún nhẹ, 9 đuôi xòe lượn sóng!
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

/// Bộ 27 hoạt ảnh 3D bơi lượn dành riêng cho Cá Đuối Manta:
/// - 2 cánh vỗ sóng hình sin 3D + đuôi roi dài uốn lò xo
/// - Giữ trọn đặc trưng BÉ MÈO NÂU 3D NẰM TRÊN ĐẦU (`morph = 1.0`) trong `sit`, `lie`, `sleep`, `wake`, `purr`, `chase`, `file`, `play`!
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
            // Bé mèo nâu RƠI TỪ TRÊN TRỜI XUỐNG ĐẦU CÁ ĐUỐI -> nảy nhẹ -> Manta nhún xẹp đón lấy rồi cả hai thư giãn!
            let drop_u = (t / 0.24).clamp(0.0, 1.0);
            let bounce = if t > 0.24 && t < 0.36 { ((t - 0.24) / 0.12 * PI).sin() * 0.14 } else { 0.0 };
            let squish = bump(0.20, 0.34, t);
            let mut p = make_manta(a, 0.05, 1.0, 0.10 - 0.06 * squish, true);
            p.morph = sm(0.02, 0.10, t);
            p.fan = (1.0 - drop_u * drop_u) * 0.95 + bounce;
            p.r[0] *= 1.0 + 0.08 * squish;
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
            // Manta giật mình ngáp tròn miệng bật cánh -> HẤT BÉ MÈO NÂU NHẢY VỌT LÊN TRỜI VÀ RỜI ĐI (đúng y bản gốc!)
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
            let mut p = make_manta(a, 0.10, 1.0, 0.24, false);
            p.rz = a;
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
            // Manta chở bé mèo nâu bơi nhún nhảy đuổi đàn cá nhỏ & bong bóng!
            let mut p = make_manta(a, 0.20, 2.0, 0.20, true);
            let h = (a * 2.0).sin().abs();
            p.lift += 0.18 * h;
            p.rz = 0.16 * a.sin();
            p.eye = 2.0; p.open = 0.40;
            p
        }
        "purr" => {
            // Bé mèo nâu RƠI NHẢY TỪ TRÊN XUỐNG ĐẦU MANTA -> hạ cánh êm ái -> cả hai cười híp mắt tim bay!
            let drop_u = (t / 0.25).clamp(0.0, 1.0);
            let bounce = if t > 0.25 && t < 0.38 { ((t - 0.25) / 0.13 * PI).sin() * 0.15 } else { 0.0 };
            let squish = bump(0.21, 0.35, t);
            let mut p = make_manta(a, 0.11, 2.0, 0.18 - 0.06 * squish, true);
            p.morph = sm(0.02, 0.12, t);
            p.fan = (1.0 - drop_u * drop_u) * 0.95 + bounce;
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
            // Bé mèo nâu cưỡi lưng Manta xoay vòng đuổi đàn cá cam & xanh!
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
            // Bé mèo nâu ôm tờ giấy nằm trên lưng Manta chở đi!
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

/// Catmull-Rom 7 -> 19 điểm đuôi.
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
            // Kiểm tra toàn bộ 26 động tác của cả 3 model mèo & Draco Ferret không bao giờ đứt đuôi hay lệch khớp chân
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
            for skin in [0.0f32, 1.0, 2.0, 3.0] {
                let (bl, _) = b.step_for(skin, c, 0.35, 0.016);
                assert!(bl.h[1].is_finite() && bl.r[0] > 0.0, "blend skin={skin} {c}");
            }
        }
    }
}
