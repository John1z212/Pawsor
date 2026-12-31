//! Brain: infers what the pet is doing from mouse input. Pure logic with no Windows dependencies, so it can be unit-tested directly.
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn { Left, Right, Middle, Back, Forward }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev { Down(Btn), Up(Btn), Wheel(i32), HWheel(i32), Volume, Push(i32, i32) }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Shape { #[default] Normal, Busy, Hand, No }

/// What the brain observes on each tick.
#[derive(Clone, Copy, Default)]
pub struct Sense { pub pos: (i32, i32), pub shape: Shape, pub file_drag: bool, pub allow_idle_play: bool, pub corner: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose { pub clip: &'static str, pub dir: u8, pub want_yaw: f32, pub since: u64, pub reverse: bool, pub speed: f32 }

const RUN: f32 = 850.0; // px/sec (a brisk natural mouse swipe triggers running)
const STILL: u64 = 80; // ms without movement before considering the cursor stopped
const SIT_AFTER: u64 = 6_000;
const LIE_AFTER: u64 = 25_000;

pub struct Brain {
    ms: Box<dyn Fn(&str) -> u64 + Send>,
    act: Option<(&'static str, u64, u64)>, // one-shot action: clip name, start time, end time
    cur: (&'static str, u64),
    dir: u8, want: u8, want_yaw: f32, turned: u64,
    pos: Option<(i32, i32)>, tick: u64, vel: (f32, f32), moved: u64, run_since: Option<u64>,
    active: u64,
    down: Option<(u64, Option<(i32, i32)>)>, dragging: bool, right_down: Option<(u64, Option<(i32, i32)>)>, right_dragging: bool,
    downs: VecDeque<u64>, last_down: Option<(u64, Btn, (i32, i32))>,
    wheel: Option<(u64, i32)>, hwheel: Option<(u64, i32)>,
    flips: VecDeque<(u64, f32)>, side: i8, peak: f32, purr_until: u64,
    vflips: VecDeque<(u64, f32)>, vside: i8, vpeak: f32, nod_until: u64,
    turns: VecDeque<(u64, f32)>, heading: Option<f32>, chase_until: u64,
    push: (u64, i32), bumped: Option<u64>,
}

impl Brain {
    pub fn new(now: u64, ms: impl Fn(&str) -> u64 + Send + 'static) -> Self {
        Brain { ms: Box::new(ms), act: None, cur: ("idle", now), dir: 1, want: 1, want_yaw: std::f32::consts::FRAC_PI_4, turned: now, pos: None, tick: now, vel: (0., 0.),
            moved: 0, run_since: None, active: now, down: None, dragging: false, right_down: None, right_dragging: false,
            downs: VecDeque::new(), last_down: None, wheel: None, hwheel: None,
            flips: VecDeque::new(), side: 0, peak: 0., purr_until: 0,
            vflips: VecDeque::new(), vside: 0, vpeak: 0., nod_until: 0,
            turns: VecDeque::new(), heading: None, chase_until: 0, push: (0, 0), bumped: None }
    }

    pub fn set_durations(&mut self, ms: impl Fn(&str) -> u64 + Send + 'static) { self.ms = Box::new(ms); }
    fn start(&mut self, clip: &'static str, now: u64) { self.act = Some((clip, now, now + (self.ms)(clip))); }
    fn busy_with(&self, clips: &[&str]) -> bool { self.act.is_some_and(|a| clips.contains(&a.0)) }
    fn asleep(&self) -> bool { matches!(self.cur.0, "lie" | "sleep") }

    /// Returns the sound name to play, if any.
    pub fn on(&mut self, ev: Ev, now: u64) -> Option<&'static str> {
        let pos = self.pos.unwrap_or_default();
        if !matches!(ev, Ev::Push(..)) { self.active = now; }
        match ev {
            Ev::Down(b) => {
                let chord = (b == Btn::Left && self.right_down.is_some()) || (b == Btn::Right && self.down.is_some());
                if b == Btn::Left { self.down = Some((now, None)); }
                if b == Btn::Right { self.right_down = Some((now, None)); }
                if self.busy_with(&["rage", "dizzy"]) { return None; }
                self.downs.push_back(now);
                while self.downs.front().is_some_and(|&t| now.saturating_sub(t) > 1600) { self.downs.pop_front(); }
                if self.downs.len() >= 7 { self.downs.clear(); self.last_down = None; self.start("rage", now); return Some("rage"); }
                if chord {
                    self.last_down = None;
                    self.start("both", now);
                    return None;
                }
                let twice = self.last_down.is_some_and(|(t, lb, p)| lb == b && now.saturating_sub(t) < 400 && dist(p, pos) < 8.);
                self.last_down = if twice { None } else { Some((now, b, pos)) };
                match b {
                    Btn::Left => self.start(if twice { "double" } else { "left" }, now),
                    Btn::Right => self.start(if twice { "double_right" } else { "right" }, now),
                    Btn::Middle => self.start("both", now),
                    Btn::Back => { self.want = 6; self.dir = 6; self.want_yaw = -std::f32::consts::FRAC_PI_2; self.start("hop", now) }
                    Btn::Forward => { self.want = 2; self.dir = 2; self.want_yaw = std::f32::consts::FRAC_PI_2; self.start("hop", now) }
                }
            }
            Ev::Up(Btn::Left) => { self.down = None; self.dragging = false; }
            Ev::Up(Btn::Right) => { self.right_down = None; self.right_dragging = false; }
            Ev::Up(_) => {}
            Ev::Wheel(d) if d != 0 => {
                self.wheel = Some((now, d));
                self.hwheel = None;
                if self.act.is_some_and(|(c, ..)| !matches!(c, "rage" | "dizzy")) { self.act = None; }
            }
            Ev::Wheel(_) => {}
            Ev::HWheel(d) if d != 0 => {
                self.hwheel = Some((now, d));
                self.wheel = None;
                if self.act.is_some_and(|(c, ..)| !matches!(c, "rage" | "dizzy")) { self.act = None; }
            }
            Ev::HWheel(_) => {}
            Ev::Volume => {
                if self.dragging || self.right_dragging || self.busy_with(&["rage", "dizzy"]) { return None; }
                if self.busy_with(&["meow"]) { return None; }
                self.start("meow", now); return Some("meow");
            }
            Ev::Push(dx, dy) => {
                if now.saturating_sub(self.push.0) > 300 { self.push.1 = 0; }
                self.push = (now, self.push.1.saturating_add(dx.saturating_abs()).saturating_add(dy.saturating_abs()));
                if self.push.1 > 260 && self.bumped.is_none_or(|t| now.saturating_sub(t) > 2500) && self.act.is_none() && !self.dragging && !self.right_dragging {
                    self.want = dir_of(dx as f32, dy as f32); self.dir = self.want; self.want_yaw = (dx as f32).atan2(dy as f32);
                    self.bumped = Some(now); self.push.1 = 0; self.active = now; self.start("bump", now);
                }
            }
        }
        None
    }

    /// Re-anchors the previous cursor position without triggering a fake velocity spike (e.g. on DPI monitor switch).
    pub fn reanchor_pos(&mut self, pos: (i32, i32)) {
        self.pos = Some(pos);
        if let Some((_, anchor)) = &mut self.down { *anchor = Some(pos); }
        if let Some((_, anchor)) = &mut self.right_down { *anchor = Some(pos); }
    }

    pub fn tick(&mut self, now: u64, s: &Sense) -> (Pose, Option<&'static str>) {
        let mut sound = None;
        let was_asleep = self.asleep();
        self.motion(now, s.pos, &mut sound);
        let moving = self.moved > 0 && now.saturating_sub(self.moved) < STILL;
        if let Some((_, anchor)) = &mut self.down {
            let p = *anchor.get_or_insert(s.pos);
            if dist(p, s.pos) > 8. { self.dragging = true; }
        }
        if let Some((_, anchor)) = &mut self.right_down {
            let p = *anchor.get_or_insert(s.pos);
            if dist(p, s.pos) > 8. { self.right_dragging = true; }
        }
        let wheel_now = self.wheel.is_some_and(|(t, _)| now.saturating_sub(t) < 520);
        let hwheel_now = self.hwheel.is_some_and(|(t, _)| now.saturating_sub(t) < 520);
        if was_asleep && self.active == now && self.act.is_none() && !wheel_now && !hwheel_now { self.start("wake", now); }
        if self.act.is_some_and(|(c, t, end)| now >= end || (moving && (c == "skid" || c == "bump" || (c == "wake" && now.saturating_sub(t) > 500)))) { self.act = None; }

        let quiet = now.saturating_sub(self.active);
        let clip = match self.act {
            Some((c @ ("rage" | "dizzy"), ..)) => c,
            _ if self.dragging => if s.file_drag { "file" } else { "drag" },
            _ if self.right_dragging => "right_drag",
            Some((c, ..)) => c,
            None if hwheel_now => "hroll",
            None if wheel_now => "roll",
            None if now < self.purr_until => "purr",
            None if now < self.nod_until => "nod",
            None if now < self.chase_until => "chase",
            None if moving => if self.run_since.is_some() { "run" } else { "walk" },
            None if self.down.is_some_and(|(t, _)| now.saturating_sub(t) >= (self.ms)("left").min(340)) => "hold",
            None => match s.shape {
                Shape::Busy => { self.active = now; "loading" }
                Shape::No => "no",
                Shape::Hand if quiet < LIE_AFTER => "hand",
                _ if s.corner && (800..LIE_AFTER).contains(&quiet) => "corner",
                _ if quiet < SIT_AFTER => "idle",
                _ if s.allow_idle_play && (13_000..15_400).contains(&quiet) => "play",
                _ if quiet < LIE_AFTER => "sit",
                _ if quiet < LIE_AFTER + (self.ms)("lie") => "lie",
                _ => "sleep",
            },
        };
        let since = match self.act { Some((c, t, _)) if c == clip => t, _ if self.cur.0 == clip => self.cur.1, _ => now };
        self.cur = (clip, since);

        // After resting for a moment, smoothly turn to face the user one notch at a time
        if !moving && !self.dragging && !self.right_dragging && self.act.is_none() && quiet > 1200 {
            if !matches!(self.want, 0 | 1 | 7) { self.want = if self.want <= 4 { 1 } else { 7 }; }
            if self.want_yaw.cos() < 0.5 { self.want_yaw = if self.want_yaw.sin() >= 0.0 { std::f32::consts::FRAC_PI_4 } else { -std::f32::consts::FRAC_PI_4 }; }
        }
        if self.dir != self.want && now.saturating_sub(self.turned) >= if quiet > 1000 { 110 } else { 28 } {
            let right = (self.want + 8 - self.dir) % 8 <= 4;
            self.dir = (self.dir + if right { 1 } else { 7 }) % 8;
            self.turned = now;
        }
        let reverse = (clip == "roll" && self.wheel.is_some_and(|(_, d)| d > 0))
            || (clip == "hroll" && self.hwheel.is_some_and(|(_, d)| d < 0));
        let v = self.vel.0.hypot(self.vel.1);
        let speed = match clip { "walk" => (v / 420.).clamp(0.75, 1.55), "run" => (v / 1400.).clamp(0.85, 1.50), _ => 1.0 };
        (Pose { clip, dir: self.dir, want_yaw: self.want_yaw, since, reverse, speed }, sound)
    }

    fn motion(&mut self, now: u64, pos: (i32, i32), sound: &mut Option<&'static str>) {
        let elapsed_ms = now.saturating_sub(self.tick);
        let old = self.pos.replace(pos).unwrap_or(pos);
        self.tick = now;
        // After system sleep/hibernation or long suspend (> 1s), clear stale velocity/gesture history
        if elapsed_ms > 1000 {
            self.vel = (0.0, 0.0);
            self.run_since = None;
            self.heading = None;
            self.flips.clear();
            self.vflips.clear();
            self.turns.clear();
            return;
        }
        let dt = elapsed_ms.max(1) as f32 / 1000.;
        let (dx, dy) = ((pos.0 - old.0) as f32, (pos.1 - old.1) as f32);
        let k = 1. - (-dt / 0.035).exp();
        self.vel.0 += (dx / dt - self.vel.0) * k;
        self.vel.1 += (dy / dt - self.vel.1) * k;
        if (dx, dy) == (0., 0.) {
            if self.run_since.is_some_and(|t| now.saturating_sub(t) > 180)
                && now.saturating_sub(self.moved) >= STILL
                && self.act.is_none()
                && !self.dragging
                && !self.right_dragging
                && now >= self.purr_until
                && now >= self.nod_until
                && now >= self.chase_until
            {
                self.start("skid", now);
            }
            if now.saturating_sub(self.moved) >= STILL { self.run_since = None; self.heading = None; }
            return;
        }
        self.moved = now;
        self.active = now;
        let speed = self.vel.0.hypot(self.vel.1);
        if speed > 40. { self.want = dir_of(self.vel.0, self.vel.1); self.want_yaw = self.vel.0.atan2(self.vel.1); }
        if speed > RUN { self.run_since.get_or_insert(now); } else if speed < RUN * 0.65 { self.run_since = None; }

        // Circling: accumulate angular rotation in the same direction
        if speed > 250. {
            let h = self.vel.0.atan2(self.vel.1);
            if let Some(old) = self.heading {
                let mut d = h - old;
                if d > std::f32::consts::PI { d -= std::f32::consts::TAU } else if d < -std::f32::consts::PI { d += std::f32::consts::TAU }
                if d.abs() < 2. { self.turns.push_back((now, d)); }
            }
            self.heading = Some(h);
        }
        while self.turns.front().is_some_and(|t| now.saturating_sub(t.0) > 1500) { self.turns.pop_front(); }
        let turned = self.turns.iter().map(|t| t.1).sum::<f32>().abs();
        if turned > std::f32::consts::TAU * 2. && !self.dragging && !self.right_dragging { self.chase_until = now + 500; }
        if turned > std::f32::consts::PI { self.flips.clear(); self.vflips.clear(); } // circling also reverses axes repeatedly, so do not treat it as shaking

        // Horizontal shake: rapid left/right direction flips (gentle petting -> purr, hard shake -> dizzy)
        self.peak = self.peak.max(dx.abs() / dt);
        let side = if self.vel.0 > 300. { 1 } else if self.vel.0 < -300. { -1 } else { self.side };
        if side != self.side { if self.side != 0 { self.flips.push_back((now, self.peak)); } self.side = side; self.peak = 0.; }
        while self.flips.front().is_some_and(|f| now.saturating_sub(f.0) > 900) { self.flips.pop_front(); }
        if self.flips.len() >= 4 && !self.dragging && !self.right_dragging && !self.busy_with(&["dizzy", "rage"]) {
            let mean = self.flips.iter().map(|f| f.1).sum::<f32>() / self.flips.len() as f32;
            if self.flips.len() >= 6 && mean > 3800. { self.flips.clear(); self.purr_until = 0; self.nod_until = 0; self.start("dizzy", now); }
            else if self.act.is_none() { if now >= self.purr_until { *sound = Some("purr"); } self.purr_until = now + 1100; self.run_since = None; }
        }

        // Vertical shake: rapid up/down flips -> pet nods in agreement/encouragement ("nod")
        self.vpeak = self.vpeak.max(dy.abs() / dt);
        let vside = if self.vel.1 > 300. { 1 } else if self.vel.1 < -300. { -1 } else { self.vside };
        if vside != self.vside { if self.vside != 0 { self.vflips.push_back((now, self.vpeak)); } self.vside = vside; self.vpeak = 0.; }
        while self.vflips.front().is_some_and(|f| now.saturating_sub(f.0) > 900) { self.vflips.pop_front(); }
        if self.flips.len() >= 3 { self.vflips.clear(); }
        if self.vflips.len() >= 4 && !self.dragging && !self.right_dragging && self.act.is_none() && now >= self.purr_until {
            self.nod_until = now + 950;
            self.run_since = None;
            self.want = 0;
            self.want_yaw = 0.0;
        }
    }
}

fn dist(a: (i32, i32), b: (i32, i32)) -> f32 { ((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32) }

/// 0 = down, 1 = down-right, 2 = right, ... counter-clockwise.
fn dir_of(dx: f32, dy: f32) -> u8 { ((dx.atan2(dy) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as u8 }

#[cfg(test)]
mod tests {
    use super::*;

    struct Sim { b: Brain, now: u64, s: Sense, seen: Vec<&'static str>, sounds: Vec<&'static str> }
    impl Sim {
        fn new() -> Self {
            let b = Brain::new(1000, |c| match c { "left" | "right" => 340, "dizzy" => 2600, "rage" => 1100, "wake" => 1300, _ => 480 });
            Sim { b, now: 1000, s: Sense::default(), seen: vec![], sounds: vec![] }
        }
        fn step(&mut self) -> Pose {
            self.now += 7;
            let (p, snd) = self.b.tick(self.now, &self.s);
            if self.seen.last() != Some(&p.clip) { self.seen.push(p.clip); }
            self.sounds.extend(snd);
            p
        }
        fn wait(&mut self, ms: u64) -> Pose { let end = self.now + ms; loop { let p = self.step(); if self.now >= end { return p; } } }
        fn go(&mut self, vx: f32, vy: f32, ms: u64) -> Pose {
            let (x, y, t0) = (self.s.pos.0 as f32, self.s.pos.1 as f32, self.now);
            loop { let t = (self.now + 7 - t0) as f32 / 1000.; self.s.pos = ((x + vx * t) as i32, (y + vy * t) as i32); let p = self.step(); if self.now >= t0 + ms { return p; } }
        }
        fn ev(&mut self, e: Ev) { let n = self.now; self.sounds.extend(self.b.on(e, n)); }
        fn click(&mut self, b: Btn) { self.ev(Ev::Down(b)); self.wait(30); self.ev(Ev::Up(b)); }
    }

    #[test] fn slow_walks_fast_runs_then_skids() {
        let mut s = Sim::new();
        let w = s.go(300., 0., 300); assert_eq!(w.clip, "walk");
        let w2 = s.go(650., 0., 200); assert_eq!(w2.clip, "walk"); assert!(w2.speed > w.speed);
        assert_eq!(s.go(1100., 0., 300).clip, "run");
        assert_eq!(s.wait(120).clip, "skid");
        assert_eq!(s.wait(600).clip, "idle");
    }
    #[test] fn faces_all_eight_directions() {
        for (d, (x, y)) in [(0., 1.), (1., 1.), (1., 0.), (1., -1.), (0., -1.), (-1., -1.), (-1., 0.), (-1., 1.)].into_iter().enumerate() {
            assert_eq!(Sim::new().go(x * 600., y * 600., 500).dir, d as u8, "direction {d}");
        }
    }
    #[test] fn turns_one_notch_at_a_time() {
        let mut s = Sim::new(); s.go(600., 0., 400);
        let mut last = 2;
        for _ in 0..80 { let d = s.go(-600., 0., 7).dir; let gap = (d + 8 - last) % 8; assert!(matches!(gap, 0 | 1 | 7)); last = d; }
        assert_eq!(last, 6);
    }
    #[test] fn each_button_has_its_move() {
        for (b, clip) in [(Btn::Left, "left"), (Btn::Right, "right"), (Btn::Middle, "both"), (Btn::Back, "hop"), (Btn::Forward, "hop")] {
            let mut s = Sim::new(); s.ev(Ev::Down(b)); assert_eq!(s.step().clip, clip); s.ev(Ev::Up(b)); assert_eq!(s.wait(900).clip, "idle");
        }
    }
    #[test] fn double_click_pounces_and_spam_makes_rage() {
        let mut s = Sim::new(); s.click(Btn::Left); s.wait(80); s.click(Btn::Left); assert_eq!(s.step().clip, "double");
        for _ in 0..6 { s.wait(90); s.click(Btn::Left); }
        assert_eq!(s.step().clip, "rage"); assert!(s.sounds.contains(&"rage"));
        s.click(Btn::Left); assert_eq!(s.step().clip, "rage", "clicking must not interrupt rage");
    }
    #[test] fn holding_still_wiggles_but_dragging_pulls_yarn_or_file() {
        let mut s = Sim::new(); s.ev(Ev::Down(Btn::Left)); assert_eq!(s.wait(700).clip, "hold");
        assert!(!s.seen.contains(&"idle"), "must not flicker back to idle between left and hold: {:?}", s.seen);
        assert_eq!(s.go(300., 0., 200).clip, "drag");
        s.s.file_drag = true; assert_eq!(s.step().clip, "file");
        assert_eq!(s.wait(500).clip, "file", "pausing mid-drag still counts as dragging");
        s.ev(Ev::Up(Btn::Left)); s.s.file_drag = false; assert_eq!(s.wait(200).clip, "idle");
    }
    #[test] fn wheel_rolls_both_ways() {
        let mut s = Sim::new(); s.ev(Ev::Wheel(1)); let p = s.step(); assert_eq!((p.clip, p.reverse), ("roll", true));
        s.ev(Ev::Wheel(-1)); assert!(!s.step().reverse); assert_eq!(s.wait(600).clip, "idle");
        // Scrolling right after a click or while asleep must roll immediately without getting blocked by left/wake
        s.click(Btn::Left); assert_eq!(s.step().clip, "left");
        s.ev(Ev::Wheel(-120)); assert_eq!(s.step().clip, "roll");
        s.wait(30_000); assert_eq!(s.step().clip, "sleep");
        s.ev(Ev::Wheel(120)); assert_eq!(s.step().clip, "roll");
    }
    #[test] fn volume_meows_once_per_meow() {
        let mut s = Sim::new(); for _ in 0..4 { s.ev(Ev::Volume); s.wait(50); }
        assert_eq!(s.sounds, ["meow"]);
    }
    #[test] fn gentle_shake_purrs_hard_shake_makes_dizzy() {
        let mut s = Sim::new(); for i in 0..8 { s.go(if i % 2 == 0 { 1000. } else { -1000. }, 0., 130); }
        assert!(s.seen.contains(&"purr") && !s.seen.contains(&"dizzy"), "{:?}", s.seen); assert_eq!(s.sounds, ["purr"]);
        let mut s = Sim::new(); for i in 0..10 { s.go(if i % 2 == 0 { 6000. } else { -6000. }, 0., 90); }
        assert!(s.seen.contains(&"dizzy"), "{:?}", s.seen);
    }
    #[test] fn circling_chases_tail_but_a_curve_does_not() {
        let circle = |turns: f32| { let mut s = Sim::new(); let n = (turns * 60.) as i32;
            for i in 0..n { let a = i as f32 / 60. * std::f32::consts::TAU; s.s.pos = ((a.cos() * 90.) as i32, (a.sin() * 90.) as i32); s.step(); } s.seen };
        assert!(circle(3.5).contains(&"chase")); assert!(!circle(1.0).contains(&"chase"));
    }
    #[test] fn fast_circles_are_not_shakes() {
        for steps in [30, 45, 70] { // 4.8 / 3.2 / 2 revolutions per second
            let mut s = Sim::new();
            for i in 0..steps * 6 { let a = i as f32 / steps as f32 * std::f32::consts::TAU; s.s.pos = ((a.cos() * 150.) as i32, (a.sin() * 150.) as i32); s.step(); }
            assert!(s.seen.contains(&"chase") && !s.seen.contains(&"purr") && !s.seen.contains(&"dizzy"), "{steps}: {:?}", s.seen);
        }
    }
    #[test] fn cursor_shapes() {
        for (sh, clip) in [(Shape::Busy, "loading"), (Shape::Hand, "hand"), (Shape::No, "no")] {
            let mut s = Sim::new(); s.s.shape = sh; assert_eq!(s.wait(200).clip, clip); assert_eq!(s.go(400., 0., 200).clip, "walk");
        }
    }
    #[test] fn falls_asleep_and_wakes_up() {
        let mut s = Sim::new(); s.wait(40_000); assert_eq!(s.seen, ["idle", "sit", "lie", "sleep"]);
        assert_eq!(s.go(100., 0., 60).clip, "wake"); s.go(300., 0., 700); assert_eq!(s.seen.last(), Some(&"walk"));
    }
    #[test] fn turns_to_face_user_when_resting() {
        let mut s = Sim::new(); s.go(0., -600., 500); assert_eq!(s.wait(3000).dir, 1);
    }
    #[test] fn pushing_screen_edge_bumps_with_cooldown() {
        let mut s = Sim::new(); for _ in 0..30 { s.ev(Ev::Push(20, 0)); s.step(); }
        assert_eq!(s.seen.iter().filter(|c| **c == "bump").count(), 1);
    }
    #[test] fn left_right_chord_triggers_both() {
        let mut s = Sim::new();
        s.ev(Ev::Down(Btn::Left)); s.wait(20); s.ev(Ev::Down(Btn::Right));
        assert_eq!(s.step().clip, "both");
        s.ev(Ev::Up(Btn::Right)); s.ev(Ev::Up(Btn::Left));
        assert_eq!(s.wait(900).clip, "idle");
    }
    #[test] fn double_right_click_and_right_drag() {
        let mut s = Sim::new();
        s.click(Btn::Right); s.wait(80); s.click(Btn::Right);
        assert_eq!(s.step().clip, "double_right");
        let mut d = Sim::new();
        d.ev(Ev::Down(Btn::Right)); d.wait(40); d.go(200., 0., 120);
        assert_eq!(d.step().clip, "right_drag");
        d.ev(Ev::Up(Btn::Right)); assert_eq!(d.wait(400).clip, "idle");
    }
    #[test] fn horizontal_wheel_hrolls_both_ways() {
        let mut s = Sim::new();
        s.ev(Ev::HWheel(120)); let a = s.step(); assert_eq!((a.clip, a.reverse), ("hroll", false));
        s.ev(Ev::HWheel(-120)); let b = s.step(); assert_eq!((b.clip, b.reverse), ("hroll", true));
        assert_eq!(s.wait(600).clip, "idle");
    }
    #[test] fn vertical_shake_nods_and_corner_peeks() {
        let mut s = Sim::new();
        for i in 0..8 { s.go(0., if i % 2 == 0 { 1000. } else { -1000. }, 130); }
        assert!(s.seen.contains(&"nod") && !s.seen.contains(&"purr"), "{:?}", s.seen);
        let mut c = Sim::new(); c.s.corner = true;
        assert_eq!(c.wait(1200).clip, "corner");
        assert_eq!(c.go(400., 0., 200).clip, "walk");
    }
}
