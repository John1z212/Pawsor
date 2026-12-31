//! Dedicated 32-clip mouse-coupled animation evaluators for built-in meme species 22..=28:
//! 22 = OIIA Cat, 23 = Banana Cat, 24 = Bongo Cat, 25 = Pop Cat,
//! 26 = Nyan Cat, 27 = Among Us (Sus), 28 = Untitled Goose.
//!
//! Every single clip out of all 32 Windows cursor actions has its own distinct, logical,
//! species-faithful animation tightly tied to the user's mouse interaction.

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
        *slot = [p[0], p[1] + 0.05 * f, p[2] - 0.10 - 0.42 * f];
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

pub fn eval_meme_skin_clip(sk_i: i32, name: &str, t: f32) -> Option<Pose3D> {
    let t = t.clamp(0.0, 1.0);
    Some(match sk_i {
        22 => eval_oiia_clip(name, t),
        23 => eval_bananacat_clip(name, t),
        24 => eval_bongocat_clip(name, t),
        25 => eval_popcat_clip(name, t),
        26 => eval_nyancat_clip(name, t),
        27 => eval_sus_clip(name, t),
        28 => eval_goose_clip(name, t),
        _ => return None,
    })
}

// ============================================================================
// 22. OIIA CAT — Blank staring tabby loaf + iconic OIIA spin coupled to every mouse trigger!
// ============================================================================
fn eval_oiia_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.36, -0.22];
        let c = [0.0, 0.40, 0.16];
        let h = [0.0, 0.64, 0.32];
        let legs = [
            [[-0.18, 0.28, 0.18], [-0.18, 0.06, 0.22]],
            [[ 0.18, 0.28, 0.18], [ 0.18, 0.06, 0.22]],
            [[-0.18, 0.28, -0.20], [-0.18, 0.06, -0.18]],
            [[ 0.18, 0.28, -0.20], [ 0.18, 0.06, -0.18]],
        ];
        base_pose(p, c, [0.24, 0.24], h, legs, [0.078, 0.078, 0.080, 0.080], zero_tail(p))
    };
    let glide = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.lift = 0.05 + 0.04 * w.sin().abs();
        p.rz = 0.08 * w.sin();
        p.legs[0][1][2] = 0.22 + 0.13 * w.sin();
        p.legs[1][1][2] = 0.22 - 0.13 * w.sin();
        p.legs[2][1][2] = -0.18 - 0.13 * w.sin();
        p.legs[3][1][2] = -0.18 + 0.13 * w.sin();
        p
    };
    let res = match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.012 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => glide(1.0),
        "run" => {
            // Aerodynamic stiff OIIA hover-dash with subtle rave sheen!
            let mut p = glide(2.0);
            p.rx = 0.12; p.lift = 0.12 + 0.03 * (a * 2.0).sin().abs(); p.morph = 0.55;
            p
        }
        "skid" => {
            // Hard brake: digs all 4 white socks forward, leans back wide-eyed!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.32 * k; p.legs[0][1][2] = 0.36; p.legs[1][1][2] = 0.36;
            p.ear = 0.45 * k; p.open = 0.45 * k;
            p
        }
        "left" => {
            // Left click: lunges forward to boop LEFT paw directly onto the cursor tip, THEN snaps a CCW 360° "UIIA!" spin!
            let mut p = stand();
            let tap = pulse(0.04, 0.62, t);
            let spin = sm(0.56, 0.96, t);
            p.ry = spin * TAU;
            p.legs[0][1] = [-0.06 * tap - 0.14 * (1.0 - tap), 0.06, 0.42 * tap + 0.20];
            p.rx = 0.20 * tap; p.lift = 0.12 * bump(0.54, 0.96, t); p.open = 0.80 * tap.max(bump(0.54, 0.96, t)); p.morph = tap.max(bump(0.54, 0.96, t));
            shift_z(&mut p, 0.40 * tap);
            p
        }
        "right" => {
            // Right click: lunges forward to tap RIGHT paw directly onto the cursor tip, THEN snaps a CW 360° "UIIA!" spin!
            let mut p = stand();
            let tap = pulse(0.04, 0.62, t);
            let spin = sm(0.56, 0.96, t);
            p.ry = -spin * TAU;
            p.legs[1][1] = [0.06 * tap + 0.14 * (1.0 - tap), 0.06, 0.42 * tap + 0.20];
            p.rx = 0.20 * tap; p.lift = 0.12 * bump(0.54, 0.96, t); p.open = 0.75 * tap.max(bump(0.54, 0.96, t)); p.morph = tap.max(bump(0.54, 0.96, t));
            shift_z(&mut p, 0.40 * tap);
            p
        }
        "both" => {
            // Middle click: jump-stomp both paws directly onto the cursor tip + rave flash!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.40, 0.62, t));
            let slam = sm(0.48, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.24 * up; p.rx = -0.18 * up + 0.24 * slam;
            p.legs[0][1][2] = 0.22 + 0.24 * slam; p.legs[1][1][2] = 0.22 + 0.24 * slam;
            p.open = 0.90 * slam; p.morph = up.max(slam);
            shift_z(&mut p, 0.36 * slam);
            p
        }
        "double" => {
            // Double click: crisp 1-2 double OIIA spin-tap onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.ry = (sm(0.06, 0.46, t) + sm(0.50, 0.92, t)) * TAU;
            p.lift = 0.14 * k; p.open = 0.90 * k; p.morph = k;
            shift_z(&mut p, 0.34 * k);
            p
        }
        "double_right" => {
            // Double right-click: cheeky 1-2 reverse spin-tap onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.ry = -(sm(0.06, 0.46, t) + sm(0.50, 0.92, t)) * TAU;
            p.hr = 0.18 * (b1 - b2); p.lift = 0.12 * k; p.morph = k;
            shift_z(&mut p, 0.34 * k);
            p
        }
        "hold" => {
            // Holding mouse still: coiled low loaf vibrating with OIIA charge energy!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.30; p.h[1] = 0.54;
            p.rz = 0.06 * (a * 6.0).sin(); p.hp = 0.16; p.morph = 0.35;
            p
        }
        "drag" => {
            // Left-drag: leaning backward tugging hard against the dragged item!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.22 - 0.06 * tug; p.legs[0][1][2] = 0.38; p.legs[1][1][2] = 0.38;
            p.hp = -0.10; p.open = 0.35;
            p
        }
        "right_drag" => {
            // Right-drag: braced sideways tugging tether!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rz = 0.20 + 0.06 * tug; p.rx = -0.14; p.legs[1][1][2] = 0.38;
            p
        }
        "file" => {
            // Carrying a file: proud trotting loaf gripping document in front paws!
            let mut p = glide(1.0);
            p.legs[0][1] = [-0.12, 0.28, 0.40]; p.legs[1][1] = [0.12, 0.28, 0.40];
            p.hp = -0.12; p.eye = 2.0;
            p
        }
        "roll" => {
            // Scroll wheel: seamless TURBO OIIA 360° rave spin!
            let mut p = stand();
            p.ry = a; p.lift = 0.18 + 0.025 * (a * 2.0).sin();
            p.open = 0.55 + 0.35 * (a * 3.0).sin().abs(); p.morph = 1.0; p.shadow = 0.60;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° sideways barrel spin!
            let mut p = stand();
            p.rz = a; p.lift = 0.18 + 0.02 * (a * 2.0).sin();
            p.open = 0.65; p.morph = 1.0; p.shadow = 0.60;
            p
        }
        "hop" => {
            // Back/Forward button: springy loaf hop!
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.rx = -0.18 * sm(0.08, 0.35, t) * (1.0 - sm(0.45, 0.84, t));
            p.eye = 2.0; p.morph = 0.45 * k;
            p
        }
        "purr" => {
            // Gentle wiggle petting: melts happily leaning cheek into hand!
            let mut p = stand();
            p.hr = 0.18 * (a * 2.0).sin(); p.rz = 0.08 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.p[1] = 0.31;
            p
        }
        "nod" => {
            // Vertical shake: enthusiastic UP-DOWN double nod!
            let mut p = stand();
            p.hp = 0.32 * (a * 2.0).sin().max(0.0) - 0.10;
            p.eye = 2.0; p.open = 0.35 * (a * 2.0).sin().max(0.0);
            p
        }
        "dizzy" => {
            // Hard shake: wobbly off-balance spin with X_X eyes!
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.28 * (a * 2.0).cos();
            p.eye = 3.0; p.open = 0.4;
            p
        }
        "chase" => {
            // Circle motion: spinning tightly chasing own tabby tail!
            let mut p = glide(2.0);
            p.ry = a; p.hy = 0.38; p.morph = 0.7;
            p
        }
        "bump" => {
            // Screen edge bonk: nose hits wall -> recoils backward rubbing forehead!
            let mut p = stand();
            let hit = bump(0.05, 0.28, t);
            let rec = pulse(0.24, 0.86, t);
            p.h[2] += 0.10 * hit - 0.08 * rec;
            p.rx = -0.32 * rec; p.lift = 0.08 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            // Hovering hyperlink: eager forward lean raising right paw pointing at link!
            let mut p = stand();
            p.rx = 0.10; p.legs[1][1] = [0.18, 0.48 + 0.06 * (a * 2.0).sin(), 0.42];
            p.hp = -0.10;
            p
        }
        "no" => {
            // Forbidden cursor: shakes head firmly LEFT-RIGHT refusing!
            let mut p = stand();
            p.hy = 0.42 * (a * 3.0).sin(); p.rx = -0.12; p.grump = 0.80;
            p
        }
        "loading" => {
            // System busy: sits looking UP at the spinner tapping front foot!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.34; p.h[1] = 0.60;
            p.hp = -0.36; p.legs[1][1][1] = 0.06 + 0.08 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            // Volume change: head tilted up chanting "OIIA!"!
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.26 * k; p.open = 1.0 * k; p.morph = 0.85 * k;
            p
        }
        "rage" => {
            // Spam clicks: OVERDRIVE HYPER-SPIN OIIA RAVE MELTDOWN!
            let mut p = stand();
            p.ry = a * 2.0; p.lift = 0.16 + 0.08 * (a * 4.0).sin().abs();
            p.open = 0.75 + 0.25 * (a * 4.0).sin().abs(); p.morph = 1.0; p.grump = 1.0;
            p
        }
        "sit" => {
            // Idle 6s: classic compact cat-loaf sit!
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.32; p.h[1] = 0.58 + 0.012 * a.sin();
            p.legs[0][1] = [-0.14, 0.08, 0.14]; p.legs[1][1] = [0.14, 0.08, 0.14];
            p.blink = blink_at(t);
            p
        }
        "play" => {
            // Idle 13s: playful joyful OIIA disco bounce!
            let mut p = stand();
            p.ry = a; p.lift = 0.14 * (a * 2.0).sin().abs();
            p.eye = 2.0; p.blush = 0.85; p.morph = 0.85;
            p
        }
        "lie" => {
            // Idle 25s: flat drowsy loaf chin resting low!
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.24; p.h = [0.0, 0.44, 0.34];
            p.legs[0][1] = [-0.18, 0.05, 0.32]; p.legs[1][1] = [0.18, 0.05, 0.32];
            p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.24 + 0.014 * a.sin(); p.h = [0.0, 0.42, 0.34];
            p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            // Big arched-back morning stretch + yawn -> perks up!
            let mut p = stand();
            let st = pulse(0.06, 0.56, t);
            p.p[1] = 0.36 + 0.12 * st; p.c[1] = 0.40 - 0.10 * st;
            p.legs[0][1][2] = 0.22 + 0.22 * st; p.legs[1][1][2] = 0.22 + 0.22 * st;
            p.open = 0.90 * bump(0.14, 0.52, t); p.eye = if st > 0.2 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            // Tucked shyly into screen corner peeking sideways!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.32; p.h[1] = 0.56;
            p.hy = 0.40 * a.sin(); p.rz = 0.08 * a.sin();
            p
        }
        _ => stand(),
    };
    let mut out = res;
    let d_tail = [out.p[0] - out.tail[0][0], out.p[1] - out.tail[0][1], (out.p[2] - 0.10) - out.tail[0][2]];
    for pt in &mut out.tail { pt[0] += d_tail[0]; pt[1] += d_tail[1]; pt[2] += d_tail[2]; }
    out
}

// ============================================================================
// 23. BANANA CAT — Iconic crying 3D waterfall tears (WAAAAH!) <-> HAPPY HAPPY HAPPY!
// ============================================================================
fn eval_bananacat_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.36, -0.02];
        let c = [0.0, 0.60, 0.02];
        let h = [0.0, 0.72, 0.08];
        let legs = [
            [[-0.24, 0.50, 0.12], [-0.26, 0.36, 0.22]],
            [[ 0.24, 0.50, 0.12], [ 0.26, 0.36, 0.22]],
            [[-0.14, 0.24, -0.02], [-0.14, 0.06, 0.02]],
            [[ 0.14, 0.24, -0.02], [ 0.14, 0.06, 0.02]],
        ];
        base_pose(p, c, [0.24, 0.24], h, legs, [0.075, 0.075, 0.080, 0.080], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.14 * w.sin();
        p.lift = 0.07 * w.sin().abs();
        p.legs[2][1][2] = 0.02 + 0.15 * w.sin();
        p.legs[3][1][2] = 0.02 - 0.15 * w.sin();
        p.legs[0][1][1] = 0.42 + 0.10 * w.cos();
        p.legs[1][1][1] = 0.42 - 0.10 * w.cos();
        p.fan = 0.35 + 0.25 * w.sin().abs();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.014 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            let mut p = waddle(2.0);
            p.rx = 0.16; p.fan = 0.80;
            p
        }
        "skid" => {
            // Sudden brake: banana slips slightly backward, peel petals flare up!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.fan = 0.95 * k;
            p.legs[0][1] = [-0.30, 0.64, 0.18]; p.legs[1][1] = [0.30, 0.64, 0.18];
            p.open = 0.65 * k;
            p
        }
        "left" => {
            // Left click: hops forward & pokes LEFT paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.legs[0][1] = [-0.08 * k - 0.14 * (1.0 - k), 0.36 - 0.22 * k, 0.22 + 0.24 * k];
            p.rx = 0.24 * k; p.rz = -0.10 * k; p.eye = if k > 0.3 { 2.0 } else { 0.0 }; p.blush = 0.85 * k;
            shift_z(&mut p, 0.42 * k);
            p
        }
        "right" => {
            // Right click: hops forward & gives a startled sniffle poke with RIGHT paw onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.legs[1][1] = [0.08 * k + 0.14 * (1.0 - k), 0.36 - 0.22 * k, 0.22 + 0.24 * k];
            p.rx = 0.24 * k; p.rz = 0.10 * k; p.morph = 0.65 * k; p.open = 0.50 * k;
            shift_z(&mut p, 0.42 * k);
            p
        }
        "both" => {
            // Middle click: big happy two-paw jump slam directly onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let slam = sm(0.48, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.26 * up; p.fan = 0.90 * up; p.rx = 0.24 * slam;
            p.legs[0][1] = [-0.12, 0.34 + 0.30 * up - 0.20 * slam, 0.24 + 0.22 * slam];
            p.legs[1][1] = [ 0.12, 0.34 + 0.30 * up - 0.20 * slam, 0.24 + 0.22 * slam];
            p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.42 * slam);
            p
        }
        "double" => {
            // Double click: joyful 1-2 double tap hop right onto the cursor tip ("HAPPY HAPPY!")
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let jp = b1.max(b2);
            p.lift = 0.18 * jp; p.rx = 0.22 * jp; p.eye = 2.0; p.blush = 1.0; p.fan = 0.85 * jp;
            p.legs[0][1] = [-0.12, 0.36 - 0.18 * b1, 0.24 + 0.20 * b1];
            p.legs[1][1] = [ 0.12, 0.36 - 0.18 * b2, 0.24 + 0.20 * b2];
            shift_z(&mut p, 0.40 * jp);
            p
        }
        "double_right" => {
            // Double right-click: dramatic 1-2 sniffle tap leaning onto the cursor tip!
            let mut p = stand();
            let k = bump(0.08, 0.46, t).max(bump(0.50, 0.92, t));
            p.morph = 0.95; p.open = 0.90 * k; p.rx = 0.20 * k; p.rz = 0.14 * (a * 4.0).sin();
            p.legs[0][1] = [-0.16, 0.56, 0.26]; p.legs[1][1] = [0.16, 0.56, 0.26];
            shift_z(&mut p, 0.38 * k);
            p
        }
        "hold" => {
            // Holding mouse still: crouches low gripping peel edges ready to hop!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.50; p.h[1] = 0.62;
            p.rz = 0.06 * (a * 5.0).sin(); p.fan = 0.45;
            p
        }
        "drag" => {
            // Left-drag: leaning back pulling hard with both tiny paws!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.22 - 0.06 * tug;
            p.legs[0][1] = [-0.18, 0.44, 0.38]; p.legs[1][1] = [0.18, 0.44, 0.38];
            p.morph = 0.35; // straining slightly!
            p
        }
        "right_drag" => {
            // Right-drag: braced sideways tugging tether!
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14;
            p.legs[1][1] = [0.20, 0.46, 0.38];
            p
        }
        "file" => {
            // Dragging a Windows file: proudly hugging & trotting with the paper!
            let mut p = waddle(1.0);
            p.legs[0][1] = [-0.14, 0.44, 0.38]; p.legs[1][1] = [0.14, 0.44, 0.38];
            p.eye = 2.0; p.blush = 0.9;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° peeled-banana helicopter spin!
            let mut p = stand();
            p.ry = a; p.fan = 0.95; p.eye = 2.0; p.blush = 0.95;
            p.lift = 0.18 + 0.025 * (a * 2.0).sin(); p.shadow = 0.62;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° sideways banana cartwheel!
            let mut p = stand();
            p.rz = a; p.fan = 0.75; p.eye = 2.0;
            p.lift = 0.18 + 0.02 * (a * 2.0).sin(); p.shadow = 0.62;
            p
        }
        "hop" => {
            // Mouse Back/Forward: joyful "HAPPY!" spring leap!
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.30 * k; p.eye = 2.0; p.blush = 1.0; p.fan = 0.95 * k;
            p.legs[0][1] = [-0.28, 0.70, 0.16]; p.legs[1][1] = [0.28, 0.70, 0.16];
            p
        }
        "purr" => {
            // Gentle petting: stops crying, melts happily smiling!
            let mut p = stand();
            p.hr = 0.18 * (a * 2.0).sin(); p.rz = 0.10 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.morph = 0.0;
            p
        }
        "nod" => {
            // Vertical shake: enthusiastic happy double nod!
            let mut p = stand();
            p.hp = 0.30 * (a * 2.0).sin().max(0.0) - 0.08;
            p.eye = 2.0; p.blush = 0.9;
            p
        }
        "dizzy" => {
            // Hard shake: wobbly crying spin with X_X eyes!
            let mut p = stand();
            p.rz = 0.26 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos();
            p.eye = 3.0; p.morph = 0.85; p.open = 0.7;
            p
        }
        "chase" => {
            // Circle motion: spinning happily chasing peel petals!
            let mut p = waddle(2.0);
            p.ry = a; p.eye = 2.0; p.fan = 0.9;
            p
        }
        "bump" => {
            // Screen edge bonk: bonks nose -> instantly bursts into 3D waterfall tears!
            let mut p = stand();
            let hit = bump(0.05, 0.25, t);
            let cry = pulse(0.22, 0.92, t);
            p.rx = -0.26 * cry; p.h[2] += 0.08 * hit;
            p.morph = cry; p.open = cry;
            p.legs[0][1] = [-0.18, 0.64, 0.26]; p.legs[1][1] = [0.18, 0.64, 0.26];
            p
        }
        "hand" => {
            // Hovering link: reaches eager right paw forward toward the link!
            let mut p = stand();
            p.rx = 0.08; p.legs[1][1] = [0.22, 0.56 + 0.06 * (a * 2.0).sin(), 0.38];
            p.eye = 2.0;
            p
        }
        "no" => {
            // Forbidden cursor: shakes head LEFT-RIGHT pouting with teary eyes!
            let mut p = stand();
            p.hy = 0.42 * (a * 3.0).sin(); p.morph = 0.75; p.open = 0.4;
            p
        }
        "loading" => {
            // System busy: looks UP impatiently at loader, tiny foot tap & mild sniffle!
            let mut p = stand();
            p.hp = -0.34; p.morph = 0.45;
            p.legs[3][1][1] = 0.06 + 0.08 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            // Volume change: head tilted up crying out "WAAAAH!"!
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.hp = -0.24 * k; p.morph = 1.0 * k; p.open = 1.0 * k;
            p
        }
        "rage" => {
            // Spam clicks: FULL TSUNAMI WATERFALL CRYING MELTDOWN!
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.morph = 1.0; p.open = 1.0; p.fan = 0.75;
            p.lift = 0.12 * sh.abs(); p.rz = 0.15 * sh;
            p.legs[0][1] = [-0.20, 0.70, 0.26]; p.legs[1][1] = [0.20, 0.70, 0.26];
            p
        }
        "sit" => {
            // Idle 6s: cozy seated banana plump rest!
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.50; p.h[1] = 0.62 + 0.014 * a.sin();
            p.fan = 0.30; p.blink = blink_at(t);
            p
        }
        "play" => {
            // Idle 13s: ICONIC "HAPPY HAPPY HAPPY!" jumping dance!
            let mut p = stand();
            let jp = (a * 2.0).sin().abs();
            p.lift = 0.26 * jp; p.eye = 2.0; p.blush = 1.0; p.fan = 0.90; p.morph = 0.0;
            p.legs[0][1] = [-0.28, 0.74, 0.18]; p.legs[1][1] = [0.28, 0.74, 0.18];
            p.rz = 0.14 * (a * 2.0).sin();
            p
        }
        "lie" => {
            // Idle 25s: tilted drowsily resting on peeled banana cushion!
            let mut p = stand();
            p.rx = 0.24; p.p[1] = 0.24; p.c[1] = 0.46; p.h[1] = 0.56;
            p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.rx = 0.30; p.p[1] = 0.22; p.c[1] = 0.44 + 0.014 * a.sin(); p.h[1] = 0.54;
            p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            // Stretch arms high + cute yawn!
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.legs[0][1] = [-0.26, 0.36 + 0.38 * st, 0.18];
            p.legs[1][1] = [0.26, 0.36 + 0.38 * st, 0.18];
            p.open = 0.85 * bump(0.14, 0.52, t); p.eye = if st > 0.2 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            // Shyly peeking out from screen corner!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.52; p.h[1] = 0.64;
            p.hy = 0.42 * a.sin(); p.fan = 0.25;
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 24. BONGO CAT — Left/Right slapping paws + 3D twin wooden bongos coupled to every click!
// ============================================================================
fn eval_bongocat_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.34, -0.04];
        let c = [0.0, 0.46, 0.04];
        let h = [0.0, 0.74, 0.08];
        let legs = [
            [[-0.24, 0.42, 0.14], [-0.22, 0.24, 0.36]],
            [[ 0.24, 0.42, 0.14], [ 0.22, 0.24, 0.36]],
            [[-0.20, 0.22, -0.06], [-0.20, 0.06, -0.02]],
            [[ 0.20, 0.22, -0.06], [ 0.20, 0.06, -0.02]],
        ];
        base_pose(p, c, [0.28, 0.28], h, legs, [0.095, 0.095, 0.090, 0.090], zero_tail(p))
    };
    let hop_walk = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.lift = 0.09 * w.sin().abs();
        p.rz = 0.11 * w.sin();
        p.grump = 0.42 * w.sin().max(0.0);
        p.ear = 0.42 * (-w.sin()).max(0.0);
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.016 * a.sin(); p.blink = blink_at(t);
            p.grump = 0.14 + 0.08 * a.sin(); p.ear = 0.14 - 0.08 * a.sin();
            p
        }
        "walk" => hop_walk(1.0),
        "run" => {
            // Sprinting while drumming on the go!
            let mut p = hop_walk(2.0);
            p.rx = 0.14; p.morph = 0.90;
            p.grump = 0.90 * (a * 4.0).sin().max(0.0); p.ear = 0.90 * (-(a * 4.0).sin()).max(0.0);
            p
        }
        "skid" => {
            // Hard brake: throws BOTH paws up to stop, leans back!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.grump = 1.0 * k; p.ear = 1.0 * k; p.open = 0.55 * k;
            p
        }
        "left" => {
            // Left click: scoots forward so LEFT PAW & LEFT BONGO DRUM slam directly onto the cursor tip!
            let mut p = stand();
            let raise = sm(0.04, 0.24, t) * (1.0 - sm(0.28, 0.42, t));
            let slam = sm(0.36, 0.48, t) * (1.0 - sm(0.76, 0.94, t));
            p.morph = 1.0; p.grump = raise * 1.10 - slam * 0.38; p.ear = 0.48;
            p.rx = 0.16 * slam; p.hr = -0.12 * slam; p.hp = 0.16 * slam; p.eye = if slam > 0.3 { 2.0 } else { 0.0 };
            shift_z(&mut p, 0.36 * slam);
            p
        }
        "right" => {
            // Right click: scoots forward so RIGHT PAW & RIGHT BONGO DRUM slam directly onto the cursor tip!
            let mut p = stand();
            let raise = sm(0.04, 0.24, t) * (1.0 - sm(0.28, 0.42, t));
            let slam = sm(0.36, 0.48, t) * (1.0 - sm(0.76, 0.94, t));
            p.morph = 1.0; p.ear = raise * 1.10 - slam * 0.38; p.grump = 0.48;
            p.rx = 0.16 * slam; p.hr = 0.12 * slam; p.hp = 0.16 * slam; p.eye = if slam > 0.3 { 2.0 } else { 0.0 };
            shift_z(&mut p, 0.36 * slam);
            p
        }
        "both" => {
            // Middle click: BOTH PAWS raise high & THUNDER-SLAM BOTH BONGOS directly onto the cursor tip!
            let mut p = stand();
            let raise = sm(0.04, 0.30, t) * (1.0 - sm(0.34, 0.48, t));
            let slam = sm(0.42, 0.56, t) * (1.0 - sm(0.78, 0.96, t));
            p.morph = 1.0; p.grump = raise * 1.15 - slam * 0.42; p.ear = raise * 1.15 - slam * 0.42;
            p.lift = 0.12 * raise; p.rx = 0.18 * slam; p.hp = 0.18 * slam; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.36 * slam);
            p
        }
        "double" => {
            // Double left-click: crisp LEFT-RIGHT 1-2 double bongo beat right onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.08, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.morph = 1.0;
            p.grump = 0.85 * b1 - 0.30 * b2;
            p.ear = 0.85 * b2 - 0.30 * b1;
            p.rx = 0.14 * k; p.hr = 0.12 * (b2 - b1); p.eye = 2.0; p.blush = 0.9;
            shift_z(&mut p, 0.34 * k);
            p
        }
        "double_right" => {
            // Double right-click: rapid right-paw double rimshot on the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.44, t);
            let b2 = bump(0.48, 0.90, t);
            let k = b1.max(b2);
            p.morph = 1.0; p.ear = 1.0 * k - 0.25; p.grump = 0.50;
            p.rx = 0.14 * k; p.hr = 0.14 * k; p.eye = 2.0;
            shift_z(&mut p, 0.34 * k);
            p
        }
        "hold" => {
            // Holding mouse still: hovers BOTH paws high over bongos trembling ready to slam!
            let mut p = stand();
            p.morph = 1.0;
            p.grump = 0.90 + 0.10 * (a * 6.0).sin(); p.ear = 0.90 - 0.10 * (a * 6.0).sin();
            p.hp = 0.12;
            p
        }
        "drag" => {
            // Left-drag: leaning backward tugging hard with both paws!
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.grump = 0.30; p.ear = 0.30;
            p
        }
        "right_drag" => {
            // Right-drag: braced sideways tugging tether!
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.ear = 0.45;
            p
        }
        "file" => {
            // Dragging file: holds document proudly between both white paws!
            let mut p = hop_walk(1.0);
            p.grump = 0.45; p.ear = 0.45; p.eye = 2.0; p.blush = 0.85;
            p
        }
        "roll" => {
            // Scroll wheel: seamless 360° DJ Bongo Turntable Spin!
            let mut p = stand();
            p.morph = 1.0; p.ry = a;
            p.grump = 0.5 + 0.45 * (a * 4.0).sin(); p.ear = 0.5 - 0.45 * (a * 4.0).sin();
            p.lift = 0.16 + 0.025 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 0.95; p.shadow = 0.62;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° sideways marshmallow cartwheel!
            let mut p = stand();
            p.rz = a; p.grump = 0.6; p.ear = 0.6; p.eye = 2.0;
            p.lift = 0.16 + 0.02 * (a * 2.0).sin(); p.shadow = 0.62;
            p
        }
        "hop" => {
            // Back/Forward: joyous spring hop clapping paws!
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.26 * k; p.grump = 0.95 * k; p.ear = 0.95 * k; p.eye = 2.0;
            p
        }
        "purr" => {
            // Gentle petting: melts happily swaying cheeks!
            let mut p = stand();
            p.hr = 0.18 * (a * 2.0).sin(); p.rz = 0.09 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0; p.grump = 0.22; p.ear = 0.22;
            p
        }
        "nod" => {
            // Vertical shake: enthusiastic head-bop nod to the beat!
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.morph = 1.0; p.hp = 0.30 * b - 0.08; p.grump = 0.6 * b; p.ear = 0.6 * b; p.eye = 2.0;
            p
        }
        "dizzy" => {
            // Hard shake: wobbly off-balance marshmallow with X_X eyes!
            let mut p = stand();
            p.rz = 0.25 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos();
            p.grump = 0.85; p.ear = 0.85; p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = hop_walk(2.0);
            p.ry = a; p.eye = 2.0;
            p
        }
        "bump" => {
            // Screen edge bonk: nose hits wall -> recoils clutching head!
            let mut p = stand();
            let rec = pulse(0.20, 0.86, t);
            p.rx = -0.30 * rec; p.grump = 0.95 * rec; p.ear = 0.95 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            // Hovering link: lifts eager right paw pointing right at the link!
            let mut p = stand();
            p.ear = 0.95 + 0.12 * (a * 2.0).sin(); p.grump = 0.10; p.rx = 0.08; p.eye = 2.0;
            p
        }
        "no" => {
            // Forbidden cursor: crosses paws & shakes head LEFT-RIGHT!
            let mut p = stand();
            p.hy = 0.42 * (a * 3.0).sin(); p.grump = 0.65; p.ear = 0.65;
            p
        }
        "loading" => {
            // System busy: looks UP at loader while lightly tapping bongo rhythm!
            let mut p = stand();
            p.morph = 1.0; p.hp = -0.34;
            p.grump = 0.35 * (a * 3.0).sin().max(0.0); p.ear = 0.35 * (-(a * 3.0).sin()).max(0.0);
            p
        }
        "meow" => {
            // Volume change: head tilted up singing + cymbal paw tap!
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.morph = 1.0; p.hp = -0.22 * k; p.open = 0.90 * k; p.grump = 0.8 * k; p.ear = 0.8 * k;
            p
        }
        "rage" => {
            // Spam clicks: INSANE HYPER-SPEED DOUBLE-PAW BONGO FURY!
            let mut p = stand();
            let beat = (a * 7.0).sin();
            p.morph = 1.0; p.grump = 0.50 + 0.65 * beat; p.ear = 0.50 - 0.65 * beat;
            p.hr = 0.15 * beat; p.lift = 0.08 * beat.abs(); p.eye = 3.0; p.open = 0.90;
            p
        }
        "sit" => {
            // Idle 6s: perched cutely behind twin 3D bongos tapping lightly!
            let mut p = stand();
            p.morph = 1.0; p.grump = 0.22 + 0.16 * a.sin(); p.ear = 0.22 - 0.16 * a.sin(); p.blink = blink_at(t);
            p
        }
        "play" => {
            // Idle 13s: joyful musical bongo jam session!
            let mut p = stand();
            let beat = (a * 4.0).sin();
            p.morph = 1.0; p.grump = 0.45 + 0.55 * beat; p.ear = 0.45 - 0.55 * beat;
            p.hr = 0.12 * beat; p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            // Idle 25s: melting flat marshmallow!
            let mut p = stand();
            p.p[1] = 0.24; p.c[1] = 0.34; p.h[1] = 0.58; p.grump = 0.0; p.ear = 0.0;
            p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.32 + 0.014 * a.sin(); p.h[1] = 0.56;
            p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.grump = 1.0 * st; p.ear = 1.0 * st; p.open = 0.85 * bump(0.14, 0.52, t);
            p.eye = if st > 0.2 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.66; p.hy = 0.40 * a.sin(); p.grump = 0.35;
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 25. POP CAT — Smug closed mouth <-> GIANT 3D CARVED 'O' POP MOUTH on every click!
// ============================================================================
fn eval_popcat_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.36, -0.20];
        let c = [0.0, 0.44, 0.14];
        let h = [0.0, 0.72, 0.28];
        let legs = [
            [[-0.18, 0.30, 0.16], [-0.18, 0.06, 0.20]],
            [[ 0.18, 0.30, 0.16], [ 0.18, 0.06, 0.20]],
            [[-0.18, 0.28, -0.18], [-0.18, 0.06, -0.16]],
            [[ 0.18, 0.28, -0.18], [ 0.18, 0.06, -0.16]],
        ];
        base_pose(p, c, [0.24, 0.25], h, legs, [0.080, 0.080, 0.082, 0.082], zero_tail(p))
    };
    let stride = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.lift = 0.06 * w.sin().abs();
        p.legs[0][1][2] = 0.20 + 0.14 * w.sin();
        p.legs[1][1][2] = 0.20 - 0.14 * w.sin();
        p.legs[2][1][2] = -0.16 - 0.14 * w.sin();
        p.legs[3][1][2] = -0.16 + 0.14 * w.sin();
        p
    };
    let res = match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.014 * a.sin(); p.blink = blink_at(t); p.open = 0.0;
            p
        }
        "walk" => stride(1.0),
        "run" => {
            // Sprinting with rhythmic "pop-pop" excited bounces!
            let mut p = stride(2.0);
            p.rx = 0.14; p.open = sm(0.25, 0.65, (a * 2.0).sin().abs());
            p
        }
        "skid" => {
            // Hard brake: digs paws forward, jaw drops wide open in shock!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.32 * k; p.legs[0][1][2] = 0.36; p.legs[1][1][2] = 0.36; p.open = 1.0 * k;
            p
        }
        "left" => {
            // Left click: lunges forward tapping LEFT paw directly onto cursor tip + CRISP "POP!"!
            let mut p = stand();
            let pop = pulse(0.08, 0.82, t);
            p.open = pop; p.rx = 0.18 * pop; p.hp = -0.10 * pop; p.lift = 0.06 * pop; p.ear = 0.35 * pop;
            p.legs[0][1] = [-0.08 * pop - 0.14 * (1.0 - pop), 0.06, 0.20 + 0.34 * pop];
            shift_z(&mut p, 0.30 * pop);
            p
        }
        "right" => {
            // Right click: lunges forward tapping RIGHT paw directly onto cursor tip + tilted "POP!"!
            let mut p = stand();
            let pop = pulse(0.08, 0.82, t);
            p.open = pop; p.rx = 0.18 * pop; p.hr = 0.18 * pop; p.hp = -0.08 * pop;
            p.legs[1][1] = [0.08 * pop + 0.14 * (1.0 - pop), 0.06, 0.20 + 0.34 * pop];
            shift_z(&mut p, 0.30 * pop);
            p
        }
        "both" => {
            // Middle click: MEGA JAW-DROP JUMP-STOMP POP directly onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.40, 0.62, t));
            let slam = sm(0.46, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.24 * up; p.open = 1.0 * up.max(slam); p.rx = 0.20 * slam; p.hp = -0.16 * up;
            p.legs[0][1][2] = 0.20 + 0.30 * slam; p.legs[1][1][2] = 0.20 + 0.30 * slam;
            shift_z(&mut p, 0.30 * slam);
            p
        }
        "double" => {
            // Double click: unmistakable 1-2 "POP! POP!" tapping the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.44, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.open = sm(0.08, 0.24, k);
            p.legs[0][1][2] = 0.20 + 0.30 * b1; p.legs[1][1][2] = 0.20 + 0.30 * b2;
            p.rx = 0.16 * k; p.lift = 0.10 * k; p.hp = -0.12 * p.open;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "double_right" => {
            let mut p = stand();
            let b1 = bump(0.06, 0.44, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.open = sm(0.08, 0.24, k);
            p.rx = 0.16 * k; p.hr = 0.20 * (b1 - b2); p.lift = 0.08 * k;
            shift_z(&mut p, 0.30 * k);
            p
        }
        "hold" => {
            // Holding mouse still: tight smug closed mouth trembling ready to POP!
            let mut p = stand();
            p.p[1] = 0.28; p.c[1] = 0.34; p.h[1] = 0.62; p.open = 0.0;
            p.rz = 0.05 * (a * 6.0).sin(); p.hp = 0.12;
            p
        }
        "drag" => {
            // Left-drag: leaning backward biting & tugging hard!
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.open = 0.55;
            p.legs[0][1][2] = 0.36; p.legs[1][1][2] = 0.36;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.open = 0.45;
            p
        }
        "file" => {
            // Dragging file: gripping the document carefully in mouth & paws while trotting!
            let mut p = stride(1.0);
            p.legs[0][1] = [-0.12, 0.28, 0.38]; p.legs[1][1] = [0.12, 0.28, 0.38];
            p.open = 0.35; p.eye = 2.0;
            p
        }
        "roll" => {
            // Scroll wheel: seamless 360° Giant Open-Mouth Kirby-Pop Somersault!
            let mut p = stand();
            p.rx = a; p.open = 1.0; p.piv = 0.48;
            p.lift = 0.22 + 0.025 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° POP-POP-POP turntable spin!
            let mut p = stand();
            p.ry = a; p.open = 0.55 + 0.45 * (a * 3.0).sin().abs();
            p.lift = 0.18 + 0.02 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.open = 1.0 * k; p.hp = -0.16 * k;
            p
        }
        "purr" => {
            // Gentle petting: smug closed blissful smile!
            let mut p = stand();
            p.hr = 0.18 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 1.0; p.open = 0.0;
            p
        }
        "nod" => {
            // Vertical shake: rhythmic UP-DOWN POP nod!
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.hp = 0.30 * b - 0.08; p.open = b;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.hr = 0.24 * (a * 2.0).cos();
            p.eye = 3.0; p.open = 1.0;
            p
        }
        "chase" => {
            let mut p = stride(2.0);
            p.ry = a; p.open = 0.85;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.20, 0.86, t);
            p.rx = -0.32 * rec; p.open = 1.0 * rec; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            // Hovering link: points right paw + tiny surprised "o" mouth!
            let mut p = stand();
            p.legs[1][1] = [0.18, 0.50 + 0.06 * (a * 2.0).sin(), 0.40]; p.open = 0.45; p.rx = 0.08;
            p
        }
        "no" => {
            // Forbidden cursor: tightly closed mouth shaking head LEFT-RIGHT!
            let mut p = stand();
            p.hy = 0.42 * (a * 3.0).sin(); p.open = 0.0; p.grump = 0.8;
            p
        }
        "loading" => {
            // System busy: looks UP at loader popping rhythmically with the spinner!
            let mut p = stand();
            p.hp = -0.36; p.open = sm(0.2, 0.6, (a * 2.0).sin().abs());
            p
        }
        "meow" => {
            // Volume change: massive skyward "POP!"!
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.hp = -0.26 * k; p.open = 1.0 * k; p.ear = 0.4 * k;
            p
        }
        "rage" => {
            // Spam clicks: MACHINE-GUN POP-POP-POP!!
            let mut p = stand();
            let pop = (a * 6.0).sin().abs();
            p.open = sm(0.15, 0.45, pop); p.hp = -0.20 * p.open;
            p.lift = 0.14 * pop; p.ear = 0.50 * p.open;
            p
        }
        "sit" => {
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.38; p.h[1] = 0.68 + 0.012 * a.sin(); p.open = 0.0; p.blink = blink_at(t);
            p
        }
        "play" => {
            // Idle 13s: happy rhythmic popping dance!
            let mut p = stand();
            let pop = (a * 3.0).sin().abs();
            p.open = sm(0.2, 0.5, pop); p.hr = 0.16 * (a * 3.0).sin();
            p.lift = 0.10 * pop; p.eye = 2.0; p.blush = 0.8;
            p
        }
        "lie" => {
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.26; p.h = [0.0, 0.48, 0.32];
            p.open = 0.0; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            // Snoring softly with rhythmic tiny sleeping POP!
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.26 + 0.014 * a.sin(); p.h = [0.0, 0.46, 0.32];
            p.eye = 1.0; p.blink = 1.0; p.open = 0.35 * a.sin().max(0.0);
            p
        }
        "wake" => {
            // Big arched stretch + giant morning yawn POP!
            let mut p = stand();
            let st = pulse(0.06, 0.56, t);
            p.p[1] = 0.36 + 0.12 * st; p.c[1] = 0.44 - 0.10 * st;
            p.open = 1.0 * bump(0.14, 0.54, t); p.eye = if st > 0.2 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            let mut p = stand();
            p.p[1] = 0.28; p.h[1] = 0.64; p.hy = 0.40 * a.sin(); p.open = 0.0;
            p
        }
        _ => stand(),
    };
    let mut out = res;
    let d_tail = [out.p[0] - out.tail[0][0], out.p[1] - out.tail[0][1], (out.p[2] - 0.10) - out.tail[0][2]];
    for pt in &mut out.tail { pt[0] += d_tail[0]; pt[1] += d_tail[1]; pt[2] += d_tail[2]; }
    out
}

// ============================================================================
// 26. NYAN CAT — 3D Pink-Frosted Pop-Tart Cat trailing 6-color rainbow & pixel stars!
// ============================================================================
fn eval_nyancat_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.42, -0.20];
        let c = [0.0, 0.44, 0.18];
        let h = [0.0, 0.54, 0.42];
        let legs = [
            [[-0.18, 0.24, 0.22], [-0.18, 0.08, 0.26]],
            [[ 0.18, 0.24, 0.22], [ 0.18, 0.08, 0.26]],
            [[-0.18, 0.24, -0.22], [-0.18, 0.08, -0.20]],
            [[ 0.18, 0.24, -0.22], [ 0.18, 0.08, -0.20]],
        ];
        base_pose(p, c, [0.22, 0.22], h, legs, [0.072, 0.072, 0.072, 0.072], zero_tail(p))
    };
    let nyan_fly = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.lift = 0.12 + 0.06 * (w * 2.0).sin().abs();
        p.h[1] += 0.04 * (w * 2.0).cos();
        p.legs[0][1][2] = 0.26 + 0.12 * w.sin();
        p.legs[1][1][2] = 0.26 - 0.12 * w.sin();
        p.legs[2][1][2] = -0.20 - 0.12 * w.sin();
        p.legs[3][1][2] = -0.20 + 0.12 * w.sin();
        p.blush = 0.9;
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.lift = 0.08 + 0.03 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => nyan_fly(1.0),
        "run" => {
            let mut p = nyan_fly(2.0);
            p.rx = 0.10; p.lift += 0.05;
            p
        }
        "skid" => {
            // Retro space brake: nose pitches up sharply!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.32 * k; p.lift = 0.14 * k; p.open = 0.6 * k;
            p
        }
        "left" => {
            // Left click: darts forward poking LEFT paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.legs[0][1] = [-0.08 * k - 0.14 * (1.0 - k), 0.06, 0.26 + 0.28 * k];
            p.rx = 0.18 * k; p.rz = -0.14 * k; p.lift = 0.08 * k; p.eye = 2.0; p.open = 0.5 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "right" => {
            // Right click: darts forward poking RIGHT paw directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.legs[1][1] = [0.08 * k + 0.14 * (1.0 - k), 0.06, 0.26 + 0.28 * k];
            p.rx = 0.18 * k; p.rz = 0.14 * k; p.lift = 0.08 * k; p.eye = 2.0;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "both" => {
            // Middle click: airborne Pop-Tart star-stomp directly onto the cursor tip!
            let mut p = stand();
            let up = sm(0.06, 0.36, t) * (1.0 - sm(0.42, 0.62, t));
            let slam = sm(0.48, 0.64, t) * (1.0 - sm(0.80, 0.96, t));
            p.lift = 0.26 * up + 0.04; p.rx = 0.22 * slam; p.eye = 2.0; p.blush = 1.0;
            shift_z(&mut p, 0.28 * slam);
            p
        }
        "double" => {
            // Double click: 1-2 double rainbow bounce right onto the cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.lift = 0.16 * k + 0.04; p.rx = 0.18 * k; p.eye = 2.0; p.open = 0.7 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "double_right" => {
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.92, t);
            let k = b1.max(b2);
            p.rz = 0.20 * (b1 - b2); p.rx = 0.16 * k; p.lift = 0.14 * k + 0.04; p.eye = 2.0;
            shift_z(&mut p, 0.26 * k);
            p
        }
        "hold" => {
            // Hovering low revving up rainbow boosters!
            let mut p = stand();
            p.lift = 0.05; p.rz = 0.06 * (a * 6.0).sin(); p.hp = 0.12;
            p
        }
        "drag" => {
            let mut p = nyan_fly(1.0);
            p.rx = -0.20;
            p
        }
        "right_drag" => {
            let mut p = nyan_fly(1.0);
            p.rz = 0.22; p.rx = -0.12;
            p
        }
        "file" => {
            // Flying proudly delivering the document!
            let mut p = nyan_fly(2.0);
            p.legs[0][1] = [-0.14, 0.26, 0.44]; p.legs[1][1] = [0.14, 0.26, 0.44]; p.eye = 2.0;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Rainbow Pop-Tart Barrel Roll!
            let mut p = stand();
            p.rz = a; p.piv = 0.46; p.eye = 2.0; p.blush = 1.0;
            p.lift = 0.20 + 0.025 * (a * 2.0).sin(); p.shadow = 0.58;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° Rainbow Tornado Spin!
            let mut p = stand();
            p.ry = a; p.eye = 2.0; p.blush = 1.0;
            p.lift = 0.20 + 0.02 * (a * 2.0).sin(); p.shadow = 0.58;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.30 * k + 0.06; p.eye = 2.0; p.open = 0.5 * k;
            p
        }
        "purr" => {
            let mut p = stand();
            p.lift = 0.12 + 0.04 * (a * 2.0).sin(); p.hr = 0.16 * (a * 2.0).sin();
            p.eye = 2.0; p.blush = 1.0;
            p
        }
        "nod" => {
            let mut p = stand();
            p.lift = 0.10; p.hp = 0.30 * (a * 2.0).sin().max(0.0) - 0.08; p.eye = 2.0;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.lift = 0.12; p.rz = 0.28 * (a * 2.0).sin(); p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = nyan_fly(2.0);
            p.ry = a;
            p
        }
        "bump" => {
            let mut p = stand();
            let rec = pulse(0.20, 0.86, t);
            p.rx = -0.32 * rec; p.lift = 0.10; p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            let mut p = stand();
            p.lift = 0.10; p.legs[1][1] = [0.20, 0.44 + 0.06 * (a * 2.0).sin(), 0.44]; p.eye = 2.0;
            p
        }
        "no" => {
            let mut p = stand();
            p.lift = 0.08; p.hy = 0.42 * (a * 3.0).sin(); p.rx = -0.10;
            p
        }
        "loading" => {
            let mut p = stand();
            p.lift = 0.08 + 0.03 * (a * 2.0).sin(); p.hp = -0.34;
            p
        }
        "meow" => {
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.lift = 0.14 * k + 0.06; p.hp = -0.22 * k; p.open = 1.0 * k;
            p
        }
        "rage" => {
            // Turbo sugar-rush Pop-Tart rage shake!
            let mut p = stand();
            p.lift = 0.18 + 0.06 * (a * 5.0).sin().abs();
            p.rz = 0.20 * (a * 5.0).sin(); p.open = 0.95; p.eye = 3.0;
            p
        }
        "sit" => {
            let mut p = stand();
            p.lift = 0.02; p.blink = blink_at(t);
            p
        }
        "play" => {
            // Idle 13s: joyful looping rainbow flight!
            let mut p = nyan_fly(2.0);
            p.rz = 0.18 * (a * 2.0).sin(); p.eye = 2.0; p.blush = 1.0;
            p
        }
        "lie" => {
            let mut p = stand();
            p.lift = 0.0; p.rx = 0.10; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            let mut p = stand();
            p.lift = 0.0; p.h[1] = 0.50 + 0.012 * a.sin(); p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            let mut p = stand();
            let st = pulse(0.08, 0.58, t);
            p.lift = 0.16 * st; p.open = 0.85 * bump(0.14, 0.52, t); p.eye = if st > 0.2 { 2.0 } else { 0.0 };
            p
        }
        "corner" => {
            let mut p = stand();
            p.lift = 0.06; p.hy = 0.40 * a.sin();
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 27. AMONG US (SUS) — Vent-popping Crewmate/Impostor + 360° Space Ejection!
// ============================================================================
fn eval_sus_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.36, 0.0];
        let c = [0.0, 0.58, 0.0];
        let h = [0.0, 0.72, 0.02];
        let legs = [
            [[-0.14, 0.44, 0.0], [-0.14, 0.30, 0.0]],
            [[ 0.14, 0.44, 0.0], [ 0.14, 0.30, 0.0]],
            [[-0.14, 0.26, 0.0], [-0.15, 0.06, 0.0]],
            [[ 0.14, 0.26, 0.0], [ 0.15, 0.06, 0.0]],
        ];
        base_pose(p, c, [0.28, 0.28], h, legs, [0.08, 0.08, 0.115, 0.115], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.14 * w.sin();
        p.lift = 0.07 * w.sin().abs();
        p.legs[2][1][2] = 0.18 * w.sin();
        p.legs[3][1][2] = -0.18 * w.sin();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.012 * a.sin(); p.hy = 0.10 * a.sin();
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            let mut p = waddle(2.0);
            p.rx = 0.18;
            p
        }
        "skid" => {
            // Emergency task brake: leans far back planting stubby boots!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.30 * k; p.legs[2][1][2] = 0.22 * k; p.legs[3][1][2] = 0.22 * k; p.grump = 0.7 * k;
            p
        }
        "left" => {
            // Left click: steps forward & taps LEFT shoe directly onto the cursor tip like an Emergency Button!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.grump = 0.80 * k; p.rx = 0.28 * k; p.legs[2][1][2] = 0.28 * k;
            shift_z(&mut p, 0.46 * k);
            p
        }
        "right" => {
            // Right click: steps forward with sly sus glance & taps RIGHT shoe onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.grump = 0.90 * k; p.rx = 0.26 * k; p.hy = 0.22 * k; p.rz = 0.12 * k; p.legs[3][1][2] = 0.28 * k;
            shift_z(&mut p, 0.46 * k);
            p
        }
        "both" => {
            // Middle click: IMPOSTOR JUMP-SLAM + sharp tongue strike directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.lift = 0.20 * bump(0.06, 0.52, t); p.fan = 1.0 * k; p.grump = 1.0; p.rx = 0.26 * k;
            shift_z(&mut p, 0.44 * k);
            p
        }
        "double" => {
            // Double click: 1-2 Impostor double-jab tongue strike right onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.44, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.fan = 1.0 * k; p.grump = 1.0; p.rx = 0.24 * k; p.lift = 0.10 * k;
            shift_z(&mut p, 0.44 * k);
            p
        }
        "double_right" => {
            // Double right-click: rapid sus vent-check tap onto cursor tip!
            let mut p = stand();
            let k = bump(0.06, 0.46, t).max(bump(0.50, 0.92, t));
            p.morph = 1.0; p.hy = 0.32 * (a * 2.0).sin(); p.rx = 0.20 * k; p.grump = 0.85;
            shift_z(&mut p, 0.40 * k);
            p
        }
        "hold" => {
            // Holding mouse still: crouches low scanning suspiciously!
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.48; p.h[1] = 0.62; p.grump = 0.85;
            p.rz = 0.05 * (a * 5.0).sin();
            p
        }
        "drag" => {
            // Left-drag: leaning backward dragging a task cable!
            let mut p = stand();
            p.rx = -0.22 - 0.06 * (a * 2.0).sin(); p.grump = 0.65;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.grump = 0.70;
            p
        }
        "file" => {
            // Dragging a Windows file: stealthy Impostor waddling away with your file!
            let mut p = waddle(2.0);
            p.grump = 0.65; p.rx = 0.10;
            p
        }
        "roll" => {
            // Scroll wheel: seamless 360° SPACE EJECTION TUMBLE!
            let mut p = stand();
            p.rz = a; p.rx = 0.24; p.piv = 0.50;
            p.lift = 0.22 + 0.025 * (a * 2.0).sin(); p.shadow = 0.52;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° zero-G spin!
            let mut p = stand();
            p.ry = a; p.rx = 0.14;
            p.lift = 0.20 + 0.02 * (a * 2.0).sin(); p.shadow = 0.55;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.28 * k; p.rz = 0.12 * (a * 2.0).sin();
            p
        }
        "purr" => {
            // Gentle petting: happy Crewmate bouncing sprouting leaf!
            let mut p = stand();
            p.rz = 0.12 * (a * 2.0).sin(); p.lift = 0.06 * (a * 2.0).sin().abs(); p.grump = 0.0;
            p
        }
        "nod" => {
            // Vertical shake: Crewmate nods YES!
            let mut p = stand();
            p.rx = 0.24 * (a * 2.0).sin().max(0.0) - 0.06;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.26 * (a * 2.0).sin(); p.rx = 0.14 * (a * 2.0).cos();
            p
        }
        "chase" => {
            let mut p = waddle(2.0);
            p.ry = a; p.fan = 0.65;
            p
        }
        "bump" => {
            // Screen edge bonk: visor smacks glass -> recoils backward!
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.32 * rec; p.lift = 0.08 * rec; p.grump = 0.9 * rec;
            p
        }
        "hand" => {
            // Hovering link: leans forward aiming visor directly at the link!
            let mut p = stand();
            p.rx = 0.16; p.grump = 0.45;
            p
        }
        "no" => {
            // Forbidden cursor: shakes whole bean body LEFT-RIGHT ("NOT SUS!")
            let mut p = stand();
            p.ry = 0.42 * (a * 3.0).sin(); p.grump = 0.85;
            p
        }
        "loading" => {
            // System busy: uploading task data looking UP impatiently tapping foot!
            let mut p = stand();
            p.rx = -0.18; p.legs[3][1][1] = 0.06 + 0.08 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            // Volume change: calls out "SUS!" hopping!
            let mut p = stand();
            let k = pulse(0.10, 0.86, t);
            p.grump = 0.90 * k; p.lift = 0.14 * k; p.rx = -0.12 * k;
            p
        }
        "rage" => {
            // Spam clicks: EMERGENCY MEETING IMPOSTOR TONGUE REVEAL!
            let mut p = stand();
            let sh = (a * 5.0).sin();
            p.fan = 0.90 + 0.10 * sh.abs(); p.grump = 1.0;
            p.lift = 0.12 * sh.abs(); p.rz = 0.12 * sh;
            p
        }
        "sit" => {
            // Idle 6s: sitting right on top of the 3D metallic floor vent!
            let mut p = stand();
            p.morph = 1.0; p.p[1] = 0.26; p.c[1] = 0.48; p.h[1] = 0.62 + 0.015 * a.sin();
            p
        }
        "play" => {
            // Idle 13s: playfully hopping in & out of the 3D metallic vent!
            let mut p = stand();
            let jp = (a * 2.0).sin().abs();
            p.morph = 1.0; p.lift = 0.22 * jp; p.rz = 0.12 * (a * 2.0).sin();
            p
        }
        "lie" => {
            // Idle 25s: lounging lazily half-tucked in the vent!
            let mut p = stand();
            p.morph = 1.0; p.p[1] = 0.20; p.c[1] = 0.40; p.h[1] = 0.54; p.rx = 0.16;
            p
        }
        "sleep" => {
            let mut p = stand();
            p.morph = 1.0; p.p[1] = 0.20; p.c[1] = 0.38 + 0.014 * a.sin(); p.h[1] = 0.52; p.rx = 0.20;
            p
        }
        "wake" => {
            // Pops up out of the vent ready for tasks!
            let mut p = stand();
            let k = bump(0.08, 0.72, t);
            p.morph = 1.0 - sm(0.55, 0.90, t); p.lift = 0.22 * k;
            p
        }
        "corner" => {
            // Sus vent peek in the corner of the screen!
            let mut p = stand();
            p.morph = 1.0; p.p[1] = 0.24; p.c[1] = 0.46; p.h[1] = 0.60;
            p.hy = 0.42 * a.sin(); p.grump = 0.75;
            p
        }
        _ => stand(),
    }
}

// ============================================================================
// 28. UNTITLED GOOSE — Chaotic HONK + 3D Metallic Knife in Beak + File Thief!
// ============================================================================
fn eval_goose_clip(name: &str, t: f32) -> Pose3D {
    let a = t * TAU;
    let stand = || {
        let p = [0.0, 0.36, -0.22];
        let c = [0.0, 0.44, 0.12];
        let h = [0.0, 0.92, 0.22];
        let legs = [
            [[-0.22, 0.42, 0.0], [-0.26, 0.38, -0.06]],
            [[ 0.22, 0.42, 0.0], [ 0.26, 0.38, -0.06]],
            [[-0.14, 0.24, -0.04], [-0.14, 0.05, 0.02]],
            [[ 0.14, 0.24, -0.04], [ 0.14, 0.05, 0.02]],
        ];
        base_pose(p, c, [0.24, 0.24], h, legs, [0.08, 0.08, 0.06, 0.06], zero_tail(p))
    };
    let waddle = |spd: f32| {
        let mut p = stand();
        let w = a * spd;
        p.rz = 0.12 * w.sin();
        p.lift = 0.05 * w.sin().abs();
        p.legs[2][1][2] = 0.02 + 0.18 * w.sin();
        p.legs[3][1][2] = 0.02 - 0.18 * w.sin();
        p.h[2] = 0.26 + 0.08 * spd.min(1.8);
        p.h[1] = 0.88 - 0.08 * spd.min(1.5);
        p.fan = 0.30 + 0.28 * w.sin().abs();
        p
    };
    match name {
        "idle" => {
            let mut p = stand();
            p.h[1] += 0.018 * a.sin(); p.hy = 0.16 * a.sin(); p.blink = blink_at(t);
            p
        }
        "walk" => waddle(1.0),
        "run" => {
            // Iconic chaotic neck-stretched wing-flapping knife sprint!
            let mut p = waddle(2.0);
            p.h = [0.0, 0.68, 0.52]; p.fan = 0.85; p.morph = 1.0;
            p
        }
        "skid" => {
            // Hard brake: wings spread wide to air-brake, neck thrown back!
            let mut p = stand();
            let k = pulse(0.06, 0.88, t);
            p.rx = -0.28 * k; p.fan = 1.0 * k; p.open = 0.85 * k;
            p.h = [0.0, 0.98, 0.10];
            p
        }
        "left" => {
            // Left click: lunges forward & dips orange beak straight down to PECK the cursor tip ("HONK!")!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.h = [0.0, 0.84 - 0.32 * k, 0.22 + 0.30 * k];
            p.rx = 0.24 * k; p.hp = 0.24 * k; p.open = 1.0 * k; p.fan = 0.60 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "right" => {
            // Right click: lunges forward & jabs metal butter-knife beak directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.10, 0.84, t);
            p.morph = 1.0 * k; p.hy = 0.18 * k; p.rx = 0.22 * k; p.hp = 0.22 * k; p.fan = 0.55 * k;
            p.h = [0.0, 0.84 - 0.28 * k, 0.22 + 0.26 * k];
            shift_z(&mut p, 0.28 * k);
            p
        }
        "both" => {
            // Middle click: TWIN-WING CHAOTIC KNIFE POUNCE directly onto the cursor tip!
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.morph = 1.0; p.fan = 1.0 * k; p.lift = 0.18 * bump(0.06, 0.58, t);
            p.rx = 0.24 * k; p.hp = 0.22 * k; p.h = [0.0, 0.84 - 0.28 * k, 0.22 + 0.28 * k];
            shift_z(&mut p, 0.28 * k);
            p
        }
        "double" => {
            // Double click: 1-2 rapid double HONK-PECK directly onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.h = [0.0, 0.86 - 0.30 * k, 0.22 + 0.28 * k];
            p.rx = 0.22 * k; p.hp = 0.22 * k; p.open = 1.0 * k; p.fan = 0.75 * k;
            shift_z(&mut p, 0.28 * k);
            p
        }
        "double_right" => {
            // Double right-click: 1-2 sassy knife-beak jab directly onto the cursor tip!
            let mut p = stand();
            let b1 = bump(0.06, 0.46, t);
            let b2 = bump(0.50, 0.90, t);
            let k = b1.max(b2);
            p.morph = 1.0; p.hy = 0.24 * (b1 - b2); p.rx = 0.20 * k; p.hp = 0.20 * k; p.fan = 0.80 * k;
            p.h = [0.0, 0.84 - 0.26 * k, 0.22 + 0.26 * k];
            shift_z(&mut p, 0.26 * k);
            p
        }
        "hold" => {
            // Holding mouse still: lowers long neck stealthily stalking target!
            let mut p = stand();
            p.h = [0.0, 0.66, 0.46]; p.rz = 0.05 * (a * 5.0).sin(); p.fan = 0.25;
            p
        }
        "drag" => {
            // Left-drag: clamping beak onto dragged item & leaning backward tugging!
            let mut p = stand();
            let tug = (a * 2.0).sin();
            p.rx = -0.22 - 0.06 * tug; p.h = [0.0, 0.72, 0.44]; p.fan = 0.50;
            p
        }
        "right_drag" => {
            let mut p = stand();
            p.rz = 0.20 + 0.05 * (a * 2.0).sin(); p.rx = -0.14; p.h = [0.0, 0.74, 0.42]; p.fan = 0.55;
            p
        }
        "file" => {
            // Dragging file: literally STEALING your file in its beak & sprinting away!
            let mut p = waddle(2.0);
            p.h = [0.0, 0.76, 0.46]; p.open = 0.28; p.fan = 0.65;
            p
        }
        "roll" => {
            // Vertical scroll: seamless 360° Chaotic Goose-Neck Knife Tornado!
            let mut p = stand();
            p.ry = a; p.morph = 1.0; p.fan = 0.90; p.h = [0.0, 0.84, 0.34];
            p.lift = 0.18 + 0.025 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hroll" => {
            // Horizontal scroll: seamless 360° flapping sideways roll!
            let mut p = stand();
            p.rz = a; p.fan = 0.70; p.piv = 0.48;
            p.lift = 0.20 + 0.02 * (a * 2.0).sin(); p.shadow = 0.60;
            p
        }
        "hop" => {
            let mut p = stand();
            let k = bump(0.08, 0.84, t);
            p.lift = 0.26 * k; p.fan = 0.95 * k; p.open = 0.6 * k;
            p
        }
        "purr" => {
            // Gentle petting: surprisingly happy goose ruffling wings gently!
            let mut p = stand();
            p.hr = 0.16 * (a * 2.0).sin(); p.fan = 0.35 + 0.15 * (a * 2.0).sin().abs();
            p.eye = 2.0; p.blush = 0.85;
            p
        }
        "nod" => {
            // Vertical shake: enthusiastic long-neck UP-DOWN double nod!
            let mut p = stand();
            let b = (a * 2.0).sin().max(0.0);
            p.h[1] = 0.92 - 0.16 * b; p.hp = 0.32 * b - 0.08;
            p
        }
        "dizzy" => {
            let mut p = stand();
            p.rz = 0.24 * (a * 2.0).sin(); p.h[0] = 0.14 * (a * 2.0).cos(); p.fan = 0.80;
            p.eye = 3.0;
            p
        }
        "chase" => {
            let mut p = waddle(2.0);
            p.ry = a; p.morph = 1.0; p.fan = 0.90;
            p
        }
        "bump" => {
            // Screen edge bonk: beak bonks wall -> neck recoils back honking!
            let mut p = stand();
            let rec = pulse(0.18, 0.86, t);
            p.rx = -0.28 * rec; p.h = [0.0, 0.96, 0.08]; p.open = 0.90 * rec; p.fan = 0.85 * rec;
            p.eye = if rec > 0.2 { 3.0 } else { 0.0 };
            p
        }
        "hand" => {
            // Hovering link: extends curious beak right toward the hyperlink!
            let mut p = stand();
            p.h = [0.0, 0.82, 0.44 + 0.05 * (a * 2.0).sin()]; p.fan = 0.35;
            p
        }
        "no" => {
            // Forbidden cursor: shakes long neck vigorously LEFT-RIGHT honking NO!
            let mut p = stand();
            p.hy = 0.48 * (a * 3.0).sin(); p.h[0] = 0.10 * (a * 3.0).sin(); p.open = 0.7;
            p
        }
        "loading" => {
            // System busy: tilts beak UP watching spinner, impatient orange webbed-foot tap!
            let mut p = stand();
            p.hp = -0.36; p.legs[3][1][1] = 0.05 + 0.09 * (a * 3.0).sin().max(0.0);
            p
        }
        "meow" => {
            // Volume change: skyward neck-stretched mega "HONK!"!
            let mut p = stand();
            let k = pulse(0.08, 0.86, t);
            p.h = [0.0, 0.98 + 0.08 * k, 0.24]; p.hp = -0.30 * k; p.open = 1.0 * k; p.fan = 0.70 * k;
            p
        }
        "rage" => {
            // Spam clicks: PEACE WAS NEVER AN OPTION — knife in beak + furious wing flaps!
            let mut p = stand();
            let fl = (a * 5.0).sin().abs();
            p.morph = 1.0; p.fan = 0.75 + 0.25 * fl;
            p.h = [0.0, 0.78, 0.42]; p.lift = 0.12 * fl; p.rz = 0.12 * (a * 5.0).sin();
            p
        }
        "sit" => {
            // Idle 6s: tucked floating pond-goose sit!
            let mut p = stand();
            p.p[1] = 0.26; p.c[1] = 0.34; p.h[1] = 0.80 + 0.015 * a.sin(); p.blink = blink_at(t);
            p
        }
        "play" => {
            // Idle 13s: strutting proudly showing off its stolen shiny knife!
            let mut p = waddle(1.0);
            p.morph = 1.0; p.h = [0.0, 0.86, 0.34]; p.fan = 0.65; p.eye = 2.0;
            p
        }
        "lie" => {
            // Idle 25s: resting flat, neck lowered drowsily!
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.28; p.h = [0.0, 0.62, 0.26]; p.blink = 0.55 + 0.35 * a.sin().abs();
            p
        }
        "sleep" => {
            // Classic sleeping goose: head tucked neatly back over wing!
            let mut p = stand();
            p.p[1] = 0.22; p.c[1] = 0.28 + 0.014 * a.sin(); p.h = [0.12, 0.54, 0.06]; p.hy = 0.88; p.eye = 1.0; p.blink = 1.0;
            p
        }
        "wake" => {
            // Big wing stretch + wake-up honk!
            let mut p = stand();
            let st = pulse(0.08, 0.60, t);
            p.fan = 1.0 * st; p.open = 0.85 * bump(0.16, 0.54, t); p.h[1] = 0.92 + 0.06 * st;
            p
        }
        "corner" => {
            // Menacingly peeking out of screen corner with knife in beak!
            let mut p = stand();
            p.p[1] = 0.28; p.h = [0.0, 0.78, 0.32]; p.morph = 1.0; p.hy = 0.42 * a.sin();
            p
        }
        _ => stand(),
    }
}
