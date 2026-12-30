// Poses and animations for Gau. Each clip is a function t (0..1) -> pose. Axes: +x right, +y up, +z forward.
// legs: front-left(-x), front-right(+x), back-left, back-right; each leg is [hip, paw].
const TAU = Math.PI * 2, { sin, cos, max, min, abs, PI } = Math;
const clamp = x => min(1, max(0, x));
const sm = (a, b, x) => { x = clamp((x - a) / (b - a)); return x * x * (3 - 2 * x); };
const bump = (a, b, x) => x > a && x < b ? sin((x - a) / (b - a) * PI) ** 2 : 0;
const copy = o => JSON.parse(JSON.stringify(o));
function mix(a, b, k) {
  if (Array.isArray(a)) return a.map((v, i) => mix(v, b[i], k));
  if (typeof a === 'object') return Object.fromEntries(Object.keys(a).map(q => [q, mix(a[q], b[q], k)]));
  return a + (b - a) * k;
}
// Interpolate between keyframes [[time, pose], ...]; eye mode snaps to the nearest keyframe
function keys(t, list) {
  let i = 0; while (i < list.length - 2 && t >= list[i + 1][0]) i++;
  const [ta, a] = list[i], [tb, b] = list[i + 1], k = sm(ta, tb, t), p = mix(a, b, k);
  p.eye = k < .5 ? a.eye : b.eye; return p;
}
const edit = (p, f) => { p = copy(p); f(p); return p; };

const TAIL_UP = [[0,.56,-.48],[0,.64,-.64],[0,.80,-.74],[.01,.98,-.77],[.03,1.14,-.73],[.06,1.27,-.67],[.09,1.36,-.62]];
const STAND = {
  P: [0,.50,-.28], C: [0,.55,.16], R: [.265,.255], H: [0,.93,.34], hy: 0, hp: .04, hr: 0,
  legs: [[[-.14,.45,.20],[-.14,.075,.24]], [[.14,.45,.20],[.14,.075,.24]], [[-.15,.43,-.34],[-.15,.075,-.36]], [[.15,.43,-.34],[.15,.075,-.36]]],
  RL: [.135,.135,.155,.155], tail: TAIL_UP, grump: .85, blink: 0, eye: 0, open: 0, blush: 0, ear: 0,
  rx: 0, ry: 0, rz: 0, piv: .40, lift: 0, shadow: 1,
};
const SIT = {
  ...copy(STAND), P: [0,.40,-.24], C: [0,.82,.05], R: [.385,.26], H: [0,1.13,.30],
  legs: [[[-.13,.66,.14],[-.12,.075,.28]], [[.13,.66,.14],[.12,.075,.28]], [[-.23,.27,-.14],[-.30,.075,.18]], [[.23,.27,-.14],[.30,.075,.18]]],
  RL: [.15,.15,.24,.24],
  tail: [[0,.16,-.50],[.20,.09,-.68],[.46,.085,-.70],[.68,.11,-.62],[.84,.20,-.50],[.89,.34,-.42],[.82,.47,-.40]],
};
const LIE = {
  ...copy(STAND), P: [0,.27,-.30], C: [0,.29,.14], R: [.275,.255], H: [0,.55,.36], hp: .08,
  legs: [[[-.15,.22,.18],[-.13,.075,.50]], [[.15,.22,.18],[.13,.075,.50]], [[-.20,.20,-.30],[-.31,.075,-.10]], [[.20,.20,-.30],[.31,.075,-.10]]],
  RL: [.13,.13,.19,.19],
  tail: [[0,.18,-.54],[.18,.09,-.68],[.40,.085,-.62],[.54,.085,-.42],[.58,.085,-.20],[.56,.085,.02],[.48,.09,.18]],
};
const SLEEP = edit(LIE, p => { p.H = [.06,.40,.38]; p.hp = .22; p.hr = -.14; p.hy = .18; p.eye = 1; p.C = [0,.26,.12]; });
const BALL = {
  ...copy(STAND), P: [0,.40,-.12], C: [0,.40,.10], R: [.36,.34], H: [0,.50,.24], hp: .55,
  legs: [[[-.16,.32,.18],[-.12,.16,.40]], [[.16,.32,.18],[.12,.16,.40]], [[-.18,.28,-.10],[-.16,.10,.16]], [[.18,.28,-.10],[.16,.10,.16]]],
  RL: [.12,.12,.18,.18], eye: 1,
  tail: [[0,.24,-.44],[.10,.12,-.44],[.22,.06,-.32],[.30,.05,-.14],[.32,.08,.04],[.30,.14,.20],[.24,.22,.32]],
};

// --- additive motions ---
const wag = (p, a, t, n = 1) => p.tail.forEach((q, i) => { q[0] += sin(t * TAU * n - i * .55) * a * (i / 6) ** 1.3; });
const thump = (p, k) => p.tail.forEach((q, i) => { q[1] += k * .24 * (max(0, i - 2) / 4) ** 2; });
const bob = (p, y) => { p.P[1] += y; p.C[1] += y; p.H[1] += y; for (const l of p.legs) l[0][1] += y; p.tail.forEach(q => q[1] += y); };
const breathe = (p, t, a = .010) => { p.R[0] += a * sin(t * TAU); p.R[1] += a * sin(t * TAU); p.H[1] += a * 1.2 * sin(t * TAU); };
const foot = (p, i, x, y, z) => { p.legs[i][1] = [x, y, z]; };

function gait(t, stride, lift, phase, bounce, lean) {
  const p = copy(STAND);
  [0, 1, 2, 3].forEach(i => {
    const a = (t + phase[i]) * TAU, f = p.legs[i][1];
    f[2] += cos(a) * stride; f[1] += max(0, -sin(a)) * lift;
    p.legs[i][0][2] += cos(a) * stride * .18;
  });
  bob(p, abs(sin(t * TAU)) * bounce);
  p.H[2] += lean; p.C[2] += lean * .4; p.H[1] -= lean * .5; wag(p, .10, t);
  return p;
}

// Paw swat: wind up, strike click point (z = 0.56), hold, recover
function swat(t, side) {
  const i = side < 0 ? 0 : 1, x = .15 * side;
  const up = edit(STAND, p => { foot(p, i, x * 2.8, .92, .36); p.legs[i][0] = [x, .52, .22]; p.hr = -.16 * side; p.H[0] -= .06 * side; p.P[1] -= .02; p.C[1] += .06; p.H[1] += .05; p.grump = 1; });
  const hit = edit(STAND, p => { foot(p, i, .04 * side, .075, .53); p.legs[i][0] = [x, .42, .26]; p.hr = .10 * side; p.hp = .22; p.H[1] -= .10; p.H[2] += .08; p.C[1] -= .07; p.grump = 1; p.ear = .6; });
  return keys(t, [[0, STAND], [.30, up], [.48, hit], [.66, hit], [1, STAND]]);
}
const REAR = edit(STAND, p => {
  p.P = [0,.42,-.22]; p.C = [0,.84,-.04]; p.H = [0,1.20,.14]; p.grump = 1;
  p.legs[0] = [[-.17,.84,.08],[-.38,1.12,.34]]; p.legs[1] = [[.17,.84,.08],[.38,1.12,.34]];
  p.legs[2] = [[-.17,.32,-.20],[-.20,.075,.02]]; p.legs[3] = [[.17,.32,-.20],[.20,.075,.02]]; p.RL = [.13,.13,.20,.20];
  p.tail = p.tail.map(([x, y, z], i) => [x + i * .05, y - .30 + i * .0, z + .02]);
});
const SLAM = edit(STAND, p => { foot(p, 0, -.12, .075, .53); foot(p, 1, .12, .075, .53); p.C[1] -= .12; p.H[1] -= .18; p.H[2] += .10; p.hp = .24; p.P[1] += .06; p.grump = 1; p.ear = .7; });
const CROUCH = edit(STAND, p => {              // crouch: chest low, hips raised
  p.C = [0,.32,.20]; p.P = [0,.50,-.30]; p.H = [0,.60,.44]; p.grump = 1; p.hp = -.04;
  p.legs[0] = [[-.16,.28,.24],[-.18,.075,.52]]; p.legs[1] = [[.16,.28,.24],[.18,.075,.52]];
});
const TUG = edit(CROUCH, p => {                // tug: shift body back so yarn/file aligns with click point (z = 0.56)
  p.P = [0,.48,-.46]; p.C = [0,.32,.02]; p.H = [0,.58,.22];
  p.legs[0] = [[-.16,.28,.06],[-.12,.14,.42]]; p.legs[1] = [[.16,.28,.06],[.12,.14,.42]];
  p.legs[2] = [[-.15,.41,-.50],[-.15,.075,-.52]]; p.legs[3] = [[.15,.41,-.50],[.15,.075,-.52]];
  p.tail = p.tail.map(([x, y, z]) => [x, y, z - .16]);
});
const ARCH = edit(STAND, p => {                // rage: arched back, puffed tail
  p.P = [0,.62,-.20]; p.C = [0,.66,.08]; p.R = [.29,.28]; p.H = [0,.80,.38]; p.hp = .02; p.grump = 1.8; p.ear = 1; p.open = .9;
  p.legs.forEach((l, i) => { l[0][1] += .08; l[1][0] *= 1.35; });
  p.tail = p.tail.map(([x, y, z]) => [x, y + .12, z + .06]);
});

const CLIPS = {
  idle:    { n: 50, ms: 3200, loop: 1, f: t => { const p = copy(STAND); breathe(p, t); wag(p, .10, t); p.blink = bump(.60, .70, t); p.ear = bump(.30, .37, t); return p; } },
  walk:    { n: 24, ms: 640, loop: 1, f: t => gait(t, .15, .13, [0, .5, .5, 0], .025, .02) },
  run:     { n: 18, ms: 380, loop: 1, f: t => { const p = gait(t, .30, .17, [.06, 0, .56, .50], .07, .10); p.hp = -.02; p.grump = 1; p.ear = .8; p.tail = p.tail.map(([x, y, z], i) => [x, y - .07 * i, z - .05 * i]); return p; } },
  sit:     { n: 50, ms: 3400, loop: 1, f: t => { const p = copy(SIT); breathe(p, t); thump(p, bump(.10, .25, t) + .7 * bump(.27, .39, t)); p.blink = bump(.62, .71, t); p.ear = bump(.45, .53, t); p.hy = .10 * sin(t * TAU); return p; } },
  loading: { n: 44, ms: 1800, loop: 1, fx: 'loading', f: t => { const p = copy(SIT); breathe(p, t); thump(p, bump(0, .22, t) + bump(.25, .47, t) + bump(.5, .72, t) + bump(.75, .97, t)); p.grump = 1; p.blink = .22; p.ear = .5; return p; } },
  lie:     { n: 24, ms: 900, loop: 0, f: t => keys(t, [[0, SIT], [.6, LIE], [1, LIE]]) },
  sleep:   { n: 48, ms: 3600, loop: 1, fx: 'sleep', f: t => { const p = copy(SLEEP); breathe(p, t, .016); p.ear = .4 * bump(.70, .78, t); return p; } },
  wake:    { n: 36, ms: 1300, loop: 0, f: t => {
    const st = edit(CROUCH, p => { p.C[1] = .22; p.H = [0,.46,.42]; p.P[1] = .64; p.open = 1; p.eye = 1; p.hp = -.26; foot(p, 0, -.16, .075, .56); foot(p, 1, .16, .075, .56); p.tail = p.tail.map(([x, y, z], i) => [x, y + .16 + .03 * i, z + .04 * i]); });
    return keys(t, [[0, SLEEP], [.32, st], [.66, st], [1, STAND]]); } },
  left:    { n: 18, ms: 340, loop: 0, fx: 'tap', f: t => swat(t, 1) },
  right:   { n: 18, ms: 340, loop: 0, fx: 'tap', f: t => swat(t, -1) },
  both:    { n: 22, ms: 460, loop: 0, fx: 'impact', f: t => keys(t, [[0, STAND], [.32, REAR], [.54, SLAM], [.72, SLAM], [1, STAND]]) },
  double:  { n: 24, ms: 480, loop: 0, fx: 'impact', f: t => { const air = edit(REAR, p => { p.lift = .34; p.rx = .25; p.shadow = .6; }); return keys(t, [[0, CROUCH], [.18, CROUCH], [.42, air], [.58, SLAM], [.74, SLAM], [1, STAND]]); } },
  hold:    { n: 24, ms: 700, loop: 1, f: t => { const p = copy(CROUCH), k = sin(t * TAU * 2) * .07; p.P[0] += k; p.legs[2][0][0] += k; p.legs[3][0][0] += k; p.tail.forEach((q, i) => q[0] += k * (1 + i * .5)); return p; } },
  file:    { n: 22, ms: 620, loop: 1, fx: 'file', f: t => { const p = copy(TUG); [2, 3].forEach(i => { const a = (t + (i - 2) * .5) * TAU; p.legs[i][1][2] += cos(a) * .12; p.legs[i][1][1] += max(0, sin(a)) * .10; }); p.H[2] -= .03 * sin(t * TAU * 2); p.hr = .07 * sin(t * TAU); wag(p, .12, t); return p; } },
  drag:    { n: 22, ms: 620, loop: 1, fx: 'yarn', f: t => { const p = copy(TUG); [2, 3].forEach(i => { const a = (t + (i - 2) * .5) * TAU; p.legs[i][1][2] += cos(a) * .12; p.legs[i][1][1] += max(0, sin(a)) * .10; }); p.legs[0][1][1] += .05 * sin(t * TAU); p.legs[1][1][1] -= .05 * sin(t * TAU); p.hr = .10 * sin(t * TAU); p.grump = .55; wag(p, .14, t); return p; } },
  roll:    { n: 22, ms: 480, loop: 1, f: t => { const p = copy(BALL); p.rx = t * TAU; p.piv = .40; return p; } },
  meow:    { n: 26, ms: 900, loop: 0, fx: 'meow', f: t => { const m = edit(STAND, p => { p.open = 1; p.hp = -.28; p.H[1] += .04; p.grump = .9; p.C[1] += .03; }); return keys(t, [[0, STAND], [.16, m], [.70, m], [1, STAND]]); } },
  purr:    { n: 32, ms: 1100, loop: 1, fx: 'purr', f: t => { const p = copy(SIT); p.eye = 2; p.blush = 1; p.grump = .25; p.hr = .15 * sin(t * TAU); p.hy = .18 * sin(t * TAU); p.H[0] += .06 * sin(t * TAU); breathe(p, t * 3 % 1, .008); wag(p, .10, t); return p; } },
  dizzy:   { n: 50, ms: 2600, loop: 0, fx: 'dizzy', f: t => {
    const back = edit(STAND, p => { p.rz = 1.57; p.piv = .30; p.eye = 3; p.open = .55; p.grump = .3; p.legs[0][1] = [-.26,.10,.34]; p.legs[1][1] = [.28,.06,.18]; p.legs[2][1] = [-.26,.06,-.46]; p.legs[3][1] = [.28,.10,-.26]; p.lift = .04; });
    if (t < .30) { const p = edit(STAND, p => { p.eye = 3; p.open = .3; }); p.ry = sm(0, 1, t / .30) * TAU * 2; p.rz = .16 * sin(t * 60); return p; }
    const p = keys(t, [[.30, edit(STAND, p => { p.eye = 3; p.open = .3; })], [.42, back], [.88, back], [1, STAND]]);
    if (t > .42 && t < .88) p.legs.forEach((l, i) => l[1][1] += .05 * sin(t * 70 + i * 2));
    if (t > .94) p.eye = 0; return p; } },
  hop:     { n: 18, ms: 420, loop: 0, f: t => { const up = edit(STAND, p => { p.lift = .32; p.shadow = .6; p.ear = -.5; p.legs.forEach(l => { l[1][1] += .09; }); }), dn = edit(STAND, p => { bob(p, -.10); }); return keys(t, [[0, STAND], [.16, dn], [.46, up], [.76, dn], [1, STAND]]); } },
  rage:    { n: 32, ms: 1100, loop: 0, fx: 'rage', f: t => { const p = keys(t, [[0, STAND], [.14, ARCH], [.84, ARCH], [1, STAND]]); if (t > .1 && t < .88) { const k = .022 * sin(t * 150); p.P[0] += k; p.C[0] -= k; p.H[0] += k; wag(p, .05, t, 9); } return p; } },
  chase:   { n: 32, ms: 760, loop: 1, f: t => { const p = gait(t * 2 % 1, .16, .13, [0, .5, .5, 0], .03, 0); p.hy = .75; p.H[0] += .14; p.tail = p.tail.map(([x, y, z], i) => [x + .11 * i, .52 + .02 * i, z + .10 * i]); p.ry = t * TAU; return p; } },
  hand:    { n: 32, ms: 1300, loop: 1, f: t => { const p = copy(STAND); foot(p, 1, .06, .19 + .055 * sin(t * TAU * 2), .52); p.legs[1][0] = [.14,.46,.24]; p.C[1] -= .04; p.H[1] -= .04; p.H[2] += .04; p.hp = .18; p.hr = -.10; breathe(p, t); wag(p, .10, t); p.ear = -.3; p.grump = .55; return p; } },
  no:      { n: 26, ms: 900, loop: 1, fx: 'no', f: t => { const p = copy(SIT); p.hy = .50 * sin(t * TAU * 2); p.grump = 1; p.blink = .30; p.ear = .5; return p; } },
  skid:    { n: 18, ms: 420, loop: 0, fx: 'dust', f: t => { const s = edit(STAND, p => { p.P[2] -= .10; p.C[2] -= .08; p.C[1] -= .02; p.P[1] -= .12; p.H[2] -= .10; p.legs.forEach((l, i) => { l[1][2] += i < 2 ? .26 : .22; }); p.grump = .4; p.ear = -.4; p.open = .25; }); return keys(t, [[0, s], [.55, s], [1, STAND]]); } },
  bump:    { n: 22, ms: 620, loop: 0, fx: 'bump', f: t => { const h = edit(STAND, p => { p.H[2] += .10; p.H[1] -= .06; p.hp = .35; p.blink = .9; p.C[2] += .05; }), b = edit(STAND, p => { p.H[2] -= .10; p.C[2] -= .08; p.P[2] -= .05; p.eye = 3; p.hp = -.12; }); return keys(t, [[0, STAND], [.24, h], [.46, b], [.76, b], [1, STAND]]); } },
};
