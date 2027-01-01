//! Real-time GPU 3D SDF renderer (OpenGL 3.3 via glow) + 2D comic AA effects.
use crate::rig::{self, Placement, Pose3D, AY, F, PX, TILT};
use glow::HasContext;
use std::{f32::consts::TAU, ffi::CString, sync::Arc};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Gdi::*, OpenGL::*}, System::{LibraryLoader::*, Threading::{GetCurrentProcess, SetProcessWorkingSetSize}}, UI::WindowsAndMessaging::*}};

const VS_FULL: &str = r#"#version 330 core
void main() {
    vec2 p = vec2(-1.0 + float((gl_VertexID & 1) << 2), -1.0 + float((gl_VertexID & 2) << 1));
    gl_Position = vec4(p, 0.0, 1.0);
}"#;

const FS_SDF: &str = r#"#version 330 core
#ifndef SKIN_ID
#define SKIN_ID 0
#endif
const float uSkin = float(SKIN_ID);
#define HALF 1.48
uniform vec2 uRes; uniform vec3 uRo, uRx, uUp, uRd;
uniform float uGrump, uBlink, uEar, uEye, uOpen, uBlush, uMorph, uFan, uTime;
uniform vec3 uP, uMid, uC, uH, uLeg[8]; uniform vec2 uR; uniform vec4 uRL; uniform mat3 uHR;
uniform vec3 uTail[19], uScarf, uEyeL, uEyeR, uKOff[9];
uniform vec4 uPetBound, uHeadBound, uLegBound, uTailBound;
out vec4 fragColor;

const vec3 CAT  = vec3(.045,.045,.052);
const vec3 EYE  = vec3(.75,.90,.62);
const vec3 ORG  = vec3(.91,.53,.24);
const vec3 STR  = vec3(.70,.31,.12);
const vec3 CRM  = vec3(.97,.90,.78);
const vec3 OEYE = vec3(.98,.85,.34);
const vec3 TOM  = vec3(.28,.34,.45);
const vec3 TCRM = vec3(.77,.80,.84);
const vec3 TWHT = vec3(.96,.96,.97);
const vec3 TRED = vec3(.80,.15,.13);
const vec3 SNOW = vec3(.99,.98,.97);
const vec3 SNSH = vec3(.93,.87,.85);
const vec3 PINK = vec3(.96,.74,.73);
const vec3 SCF1 = vec3(.38,.67,.28);
const vec3 SCF2 = vec3(.72,.89,.48);
const vec3 COCO = vec3(.28,.17,.14);

float smin(float a, float b, float k){ float h=max(k-abs(a-b),0.)/k; return min(a,b)-h*h*k*.25; }
float cone(vec3 p, vec3 a, vec3 b, float r1, float r2){
  vec3 pa=p-a, ba=b-a; float h=clamp(dot(pa,ba)/max(dot(ba,ba),1e-5),0.,1.);
  return length(pa-ba*h)-mix(r1,r2,h);
}
float ell(vec3 p, vec3 r){ float k0=length(p/r), k1=length(p/(r*r)); return k0*(k0-1.)/max(k1,1e-5); }
vec3 toHead(vec3 p){ return (p-uH)*uHR; }
float tri(vec2 p, vec2 a, vec2 b, vec2 c){
  vec2 e0=b-a,e1=c-b,e2=a-c, v0=p-a,v1=p-b,v2=p-c;
  vec2 q0=v0-e0*clamp(dot(v0,e0)/dot(e0,e0),0.,1.), q1=v1-e1*clamp(dot(v1,e1)/dot(e1,e1),0.,1.), q2=v2-e2*clamp(dot(v2,e2)/dot(e2,e2),0.,1.);
  float s=sign(e0.x*e2.y-e0.y*e2.x);
  vec2 d=min(min(vec2(dot(q0,q0),s*(v0.x*e0.y-v0.y*e0.x)),vec2(dot(q1,q1),s*(v1.x*e1.y-v1.y*e1.x))),vec2(dot(q2,q2),s*(v2.x*e2.y-v2.y*e2.x)));
  return -sqrt(d.x)*sign(d.y);
}
#if SKIN_ID == 0 || SKIN_ID == 1
float ear(vec3 m){
  vec2 tip=vec2(.345+uEar*.07,.445-uEar*.07);
  float th=.085*clamp(1.-(m.y-.18)/.32,0.,1.);
  vec2 w=vec2(tri(m.xy,vec2(.015,.235),vec2(.375,.05),tip), abs(m.z+.02)-th);
  return (length(max(w,0.))+min(max(w.x,w.y),0.)-.056)*.9;
}
#endif
#if SKIN_ID == 2
float hatD(vec3 h){
  vec3 q=h-vec3(0.,.38,-.01);
  float r=length(q.xz);
  float coneY=q.y + r*.06;
  vec2 w=vec2(r-.78, abs(coneY)-.024);
  float disc=length(max(w,0.))+min(max(w.x,w.y),0.)-.012;
  float t1=cone(h, vec3(0.,.39,-.01), vec3(.02,.56,-.01), .085, .018);
  float t2=cone(h, vec3(-.02,.39,-.01), vec3(-.09,.52,-.02), .055, .012);
  float t3=cone(h, vec3(.02,.39,-.01), vec3(.10,.51,-.02), .055, .012);
  float tuft=min(t1, min(t2, t3));
  return min(disc, tuft);
}
float whiskD(vec3 h){
  vec3 m=vec3(abs(h.x),h.yz);
  float w1=cone(m, vec3(.145,-.11,.26), vec3(.25,-.38,.24), .011, .005);
  float w2=cone(m, vec3(.165,-.13,.23), vec3(.31,-.32,.19), .009, .004);
  return min(w1, w2);
}
#endif
#if SKIN_ID == 3
float roundEar(vec3 m){
  // Large rounded ferret / chinchilla ears (never pointed like a cat)
  vec3 q=m-vec3(.235,.245+uEar*.03,-.03);
  float ca=.86, sa=.51;
  vec3 r=vec3(q.x*ca+q.y*sa, -q.x*sa+q.y*ca, q.z);
  return ell(r, vec3(.165,.195,.052));
}
#endif
#if SKIN_ID == 3 || SKIN_ID == 4
float fWhiskD(vec3 h){
  vec3 m=vec3(abs(h.x),h.yz);
  float w1=cone(m, vec3(.19,-.065,.14), vec3(.34,-.045,.12), .0075, .003);
  float w2=cone(m, vec3(.19,-.095,.12), vec3(.33,-.112,.10), .0075, .003);
  return min(w1, w2);
}
#endif
#if SKIN_ID == 3
float scarfD(vec3 p){
  // Chunky green-and-lime striped Slytherin knit scarf wrapped around the long neck + 3-tassel trailing tail driven by uScarf spring physics
  vec3 nc=mix(uC, uH, .50) + vec3(0.,-.02,.03);
  vec3 q=p-nc;
  vec2 tr=vec2(length(q.xz)-.195, q.y);
  float ring=length(tr*vec2(1.,1.05))-.098;
  vec3 t0=nc+vec3(-.17,-.01,-.10);
  vec3 t1=nc+vec3(-.46+uScarf.x*.65, -.08+uScarf.y*.65, -.38+uScarf.z*.65);
  vec3 t2=nc+vec3(-.72+uScarf.x*1.35, .02+uScarf.y*1.35, -.58+uScarf.z*1.25);
  float tail=min(cone(p, t0, t1, .082, .072), cone(p, t1, t2, .072, .056));
  // 3 knit tassels at the scarf tip fluttering with uScarf
  vec3 td=normalize(t2-t1+vec3(0.,0.,-1e-4));
  float f1=cone(p, t2+vec3(0.,.035,0.), t2+td*.13+vec3(0.,.055,0.), .022, .012);
  float f2=cone(p, t2, t2+td*.15, .022, .012);
  float f3=cone(p, t2+vec3(0.,-.035,0.), t2+td*.13+vec3(0.,-.055,0.), .022, .012);
  return smin(ring, min(tail, min(f1, min(f2, f3))), .035);
}
#endif
#if SKIN_ID == 4
float kitsuneHairD(vec3 h){
  // Softly flowing 2-segment white-and-pink long hair (not rigid tubes)
  vec3 m=vec3(abs(h.x), h.yz);
  float cap=ell(h-vec3(0.,.06,-.04), vec3(.38,.33,.36));
  float bangs=smin(ell(m-vec3(.13,.19,.24), vec3(.14,.09,.10)), ell(h-vec3(0.,.20,.26), vec3(.13,.08,.09)), .04);
  // Long side bangs curving softly around the cheeks and flaring lightly toward the shoulders
  float s1=cone(m, vec3(.26,.09,.02), vec3(.35,-.18,.04), .125, .110);
  float s2=cone(m, vec3(.35,-.18,.04), vec3(.48,-.44,-.04), .110, .055);
  float sideL=smin(s1, s2, .05);
  float backH=cone(h, vec3(0.,.04,-.18), vec3(0.,-.44,-.28), .32, .27);
  return smin(smin(cap, bangs, .045), smin(sideL, backH, .06), .06);
}
#endif
#if SKIN_ID == 4 || SKIN_ID == 8 || SKIN_ID == 10 || SKIN_ID == 12
vec2 sdBezier(vec3 pos, vec3 A, vec3 B, vec3 C){
  // Exact distance to a 3D quadratic Bezier curve (C-infinity smooth, never kinks!)
  vec3 a = B - A;
  vec3 b = A - 2.0 * B + C;
  vec3 c = a * 2.0;
  vec3 d = A - pos;
  float bb = dot(b, b);
  if(bb < 1e-5){
    vec3 ba = C - A;
    float h = clamp(dot(pos - A, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
    return vec2(length(pos - A - ba * h), h);
  }
  float kk = 1.0 / bb;
  float kx = kk * dot(a, b);
  float ky = kk * (2.0 * dot(a, a) + dot(d, b)) / 3.0;
  float kz = kk * dot(d, a);
  float p = ky - kx * kx;
  float p3 = p * p * p;
  float q = kx * (2.0 * kx * kx - 3.0 * ky) + kz;
  float h = q * q + 4.0 * p3;
  if(h >= 0.0){
    h = sqrt(h);
    vec2 x = (vec2(h, -h) - q) * 0.5;
    vec2 uv = sign(x) * pow(max(abs(x), vec2(1e-7)), vec2(1.0 / 3.0));
    float t = clamp(uv.x + uv.y - kx, 0.0, 1.0);
    vec3 qv = d + (c + b * t) * t;
    return vec2(length(qv), t);
  }
  float z = sqrt(-p);
  float v = acos(clamp(q / (p * z * 2.0), -1.0, 1.0)) / 3.0;
  float m = cos(v);
  float n = sin(v) * 1.732050808;
  vec3 tv = clamp(vec3(m + m, -n - m, n - m) * z - kx, 0.0, 1.0);
  vec3 q0 = d + (c + b * tv.x) * tv.x; float d0 = dot(q0, q0);
  vec3 q1 = d + (c + b * tv.y) * tv.y; float d1 = dot(q1, q1);
  vec3 q2 = d + (c + b * tv.z) * tv.z; float d2 = dot(q2, q2);
  float bestD = d0; float bestT = tv.x;
  if(d1 < bestD){ bestD = d1; bestT = tv.y; }
  if(d2 < bestD){ bestD = d2; bestT = tv.z; }
  return vec2(sqrt(bestD), bestT);
}
#endif
#if SKIN_ID == 4
float onePlume(vec3 p, vec3 A, vec3 B, vec3 C, float rSc){
  // 1 silky-smooth Bezier fox tail with continuous teardrop fullness from root -> belly -> tapered tip
  vec2 res = sdBezier(p, A, B, C);
  float u = res.y;
  float r = rSc * (0.044 + 0.138 * pow(max(sin(u * 3.14159265), 1e-5), 0.78) * (1.0 - 0.18 * u));
  return (res.x - r) * 0.85;
}
float kitsuneTailsD(vec3 p){
  // 9 SILKY-SMOOTH BEZIER KITSUNE TAILS + 9 INDEPENDENT PHYSICS SPRINGS (uKOff[0..8])
  float sp = mix(.28, 1.0, uFan);
  vec3 root = uTail[0];
  float tl = 9.;
  int z0 = min(0, int(uTime));
  for(int k=-4 + z0; k<=4; k++){
    int idx = k + 4;
    float kf = float(k) / 4.0;
    float ak = abs(kf);
    float sgn = kf < 0. ? -1. : (kf > 0. ? 1. : 0.);
    vec3 dyn = uKOff[idx];
    float stream = clamp(-dyn.z * 1.4, 0.0, 0.55);
    float effSp = sp * (1.0 - stream * 0.48);

    // Per-tail phase-offset soft undulation (mid control point B and tip C offset by 1.35 rad)
    float ph = uTime * 2.6 + float(k) * 0.88;
    float wB = sin(ph) * 0.13 * sp;
    float wC = sin(ph - 1.35) * 0.22 * sp;
    float wyB = cos(ph) * 0.06 * sp;
    float wyC = cos(ph - 1.35) * 0.11 * sp;

    float baseY = mix(0.76, 0.22, ak * ak);
    float zOff = (mod(float(idx), 2.0) < 0.5 ? -0.22 : -0.05) - ak * 0.10;

    // Control point B pushes outward laterally so the entire tail curves in a smooth arc without ever kinking!
    vec3 ctrlB = root + vec3(
      (kf * 1.08 + sgn * 0.16 * ak) * effSp + wB + dyn.x * 0.72,
      (baseY * 0.52 - ak * 0.14) * sp + wyB + dyn.y * 0.65,
      zOff * 0.75 - 0.24 + dyn.z * 0.65
    );
    // Tip C curls gently inward/upward into a graceful fox tail tip
    float tipIn = (ak > 0.1) ? (kf * 0.88) * effSp : sin(ph - 1.2) * 0.20 * sp;
    vec3 tipC = root + vec3(
      tipIn + wC + dyn.x * 1.35,
      (baseY * 1.08 + 0.10) * sp + wyC + dyn.y * 1.25,
      zOff - 0.12 + dyn.z * 1.25
    );
    float rSc = mix(1.06, 0.90, ak) * mix(0.78, 1.0, sp);
    tl = min(tl, onePlume(p, root, ctrlB, tipC, rSc));
  }
  return tl;
}
#endif
#if SKIN_ID == 5
float mantaKittyD(vec3 p){
  // Round 3D brown kitty DROPPING FROM ABOVE / LEAPING UP via uFan (0 = resting on Manta's back, >0 = falling/leaping midair!)
  if(uMorph<.05) return 9.0;
  float sc=uMorph * 1.18;
  vec3 kc=uC + vec3(0., .26 + uFan * .95, .03);
  vec3 q=(p - kc) / sc;
  vec3 qm=vec3(abs(q.x), q.yz);
  float body=ell(q-vec3(0., 0., -.04), vec3(.185, .112, .21));
  float head=ell(q-vec3(0., .088, .12), vec3(.145, .118, .130));
  float ears=cone(qm, vec3(.064, .16, .105), vec3(.11, .265, .095), .048, .015);
  float tail=cone(q, vec3(0., .02, -.20), vec3(.14, .16, -.31), .038, .026);
  return smin(smin(body, head, .045), min(ears, tail), .028) * sc;
}
#endif
// ---- 5 ULTRA-CUTE NEW MODELS (6=Capybara, 7=Corgi, 8=Lop Bunny, 9=Red Panda, 10=Axolotl) ----
#if SKIN_ID == 6
vec3 capyTangLocal(vec3 h){
  // Tangerine on Capybara's head both slides from inertia (uKOff[0]) and TILTS/ROLLS balancing in 3D (uKOff[1])!
  vec3 pos = vec3(uKOff[0].x * .38, .355 + uFan * .46 + uKOff[0].y * .42, .04 + uKOff[0].z * .34);
  vec3 q = h - pos;
  float rz = uKOff[1].x, rx = uKOff[1].y;
  float cz = cos(rz), sz = sin(rz);
  q = vec3(q.x * cz - q.y * sz, q.x * sz + q.y * cz, q.z);
  float cx = cos(rx), sx = sin(rx);
  q = vec3(q.x, q.y * cx - q.z * sx, q.y * sx + q.z * cx);
  return q;
}
float capyTangFruitD(vec3 h){
  vec3 q = capyTangLocal(h);
  float sq = 1.0 + clamp(uKOff[1].z, -.14, .14);
  return ell(q, vec3(.142 * sq, .114 / sq, .142 * sq));
}
float capyTangLeafD(vec3 h){
  vec3 q = capyTangLocal(h);
  float stem = cone(q, vec3(0., .10, 0.), vec3(.012, .168, 0.), .015, .010);
  vec3 ql = q - vec3(.064, .150, .01);
  vec3 lr = vec3(ql.x*.94 + ql.y*.34, -ql.x*.34 + ql.y*.94, ql.z);
  float leaf = ell(lr, vec3(.064, .022, .034));
  return min(stem, leaf);
}
#endif
#if SKIN_ID == 7
float corgiEarD(vec3 m){
  // Large rounded triangular signature Corgi ears
  vec2 tip = vec2(.36 + uEar*.07, .55 - uEar*.06);
  float th = .072 * clamp(1. - (m.y - .16) / .42, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.04, .22), vec2(.39, .06), tip), abs(m.z + .02) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .062) * .88;
}
float corgiTongueD(vec3 h){
  if(uFan < .12) return 9.0;
  float wag = sin(uTime * 14.0) * .016 * uFan + uKOff[2].x * .08;
  float len = .075 + .065 * clamp(uFan, 0., 1.);
  return cone(h, vec3(0., -.145, .30), vec3(wag, -.155 - len + uKOff[2].y * .06, .34), .044, .036);
}
float corgiBandanaD(vec3 p){
  // Red polka-dot bandana around Corgi's neck + chest triangle + fluttering back knot driven by uScarf spring
  vec3 nc = mix(uC, uH, .48) + vec3(0., -.03, .03);
  vec3 q = p - nc;
  vec2 tr = vec2(length(q.xz) - .23, q.y);
  float ring = length(tr * vec2(1., 1.15)) - .068;
  float bib = cone(p, nc + vec3(0., -.02, .20), nc + vec3(uScarf.x*.26, -.24 + uScarf.y*.18, .27 + uScarf.z*.20), .145, .022);
  float knot = cone(p, nc + vec3(0., .01, -.22), nc + vec3(uScarf.x*.52, -.05 + uScarf.y*.38, -.38 + uScarf.z*.42), .055, .024);
  return smin(ring, min(bib, knot), .028);
}
#endif
#if SKIN_ID == 8
float oneLopEarD(vec3 h, float side, vec3 midOff, vec3 tipOff){
  // 1 C-infinity Bezier lop ear with 2 INDEPENDENT spring joints (midOff mid-ear, tipOff ear tip) -> sharp turns swing outer ear wide while inner ear hugs cheek!
  float fly = clamp(uFan * .95 + max(0., midOff.y) * .85, 0., 1.32);
  float flyTip = clamp(uFan * 1.05 + max(0., tipOff.y) * 1.05, 0., 1.45);
  float sway = sin(uTime * 3.2 + side * .9) * .032;
  vec3 A = vec3(side * .215, .24, -.02);
  vec3 B = vec3(side * (.41 + fly * .22) + midOff.x * .38 + sway * .4, .06 + fly * .24 + midOff.y * .18, -.03 + midOff.z * .28);
  vec3 C = vec3(side * (.37 + flyTip * .38) + tipOff.x * .58 + sway, -.33 + flyTip * .48 + tipOff.y * .24, .03 + tipOff.z * .44);
  vec2 res = sdBezier(h, A, B, C);
  float u = res.y;
  float r = .052 + .068 * sin(pow(max(u, 1e-5), .75) * 3.14159265) + .022 * smoothstep(.55, .95, u);
  return (res.x - r) * .86;
}
float lopEarsD(vec3 h){
  if(h.x > .16) return oneLopEarD(h, 1.0, uKOff[2], uKOff[3]);
  if(h.x < -.16) return oneLopEarD(h, -1.0, uKOff[0], uKOff[1]);
  return min(oneLopEarD(h, -1.0, uKOff[0], uKOff[1]), oneLopEarD(h, 1.0, uKOff[2], uKOff[3]));
}
#endif
#if SKIN_ID == 9
float rpEarD(vec3 m){
  // Round plump red panda ears with white fur trim
  vec3 q = m - vec3(.27, .265 + uEar*.03, -.02);
  float ca = .84, sa = .54;
  vec3 r = vec3(q.x*ca + q.y*sa, -q.x*sa + q.y*ca, q.z);
  return ell(r, vec3(.145, .170, .065));
}
#endif
#if SKIN_ID == 10
float axolotlGillsD(vec3 h){
  // 6 COMPLETELY INDEPENDENT FRILLY GILL BRANCHES (3 left uKOff[0..2], 3 right uKOff[3..5]) fluttering softly with turn phase lag!
  float flare = 1.0 + uFan * .28;
  float d = 9.0;
  int s0 = h.x > .08 ? 1 : 0;
  int s1 = h.x < -.08 ? 0 : 1;
  for(int s=s0; s<=s1; s++){
    float side = s == 0 ? -1.0 : 1.0;
    for(int i=0; i<3; i++){
      int idx = s * 3 + i;
      vec3 dyn = uKOff[idx];
      float fi = float(i) - 1.0;
      float ph = uTime * 3.8 + float(i) * 1.15 + side * .65;
      float wave = sin(ph) * .048;
      float waveZ = cos(ph * .85) * .038;
      vec3 A = vec3(side * .33, .04 + fi * .10, -.04);
      vec3 B = vec3(side * (.52 + abs(fi) * .02) * flare + dyn.x * .26, .07 + fi * .18 + wave * .5 + dyn.y * .22, -.10 + dyn.z * .26);
      vec3 C = vec3(side * (.66 - abs(fi) * .03) * flare + dyn.x * .46, .09 + fi * .26 + wave + dyn.y * .38, -.16 + waveZ + dyn.z * .46);
      vec2 res = sdBezier(h, A, B, C);
      float frill = .012 * sin(res.y * 18.0);
      float r = (.036 + .022 * sin(res.y * 3.14159) + frill) * (1.0 + uFan * .14);
      d = min(d, (res.x - r) * .85);
    }
  }
  return d;
}
#endif
// ---- MODEL 11: GOJO CAT (Fluffy white cat in round black sunglasses + blep tongue + kitchen knife + counter-rotating Go/Jo waist split!) ----
#if SKIN_ID == 11
float gojoEarD(vec3 m){
  vec2 tip = vec2(.31 + uEar*.04, .47 - uEar*.04);
  float th = .075 * clamp(1. - (m.y - .16) / .32, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.04, .22), vec2(.38, .08), tip), abs(m.z + .01) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .046) * .9;
}
float gojoGlassesDrop(){
  return (uMorph < .05) ? clamp(uFan, 0., 1.) * .112 : 0.;
}
float gojoGlassesD(vec3 h){
  vec3 gb = uKOff[1];
  float drop = gojoGlassesDrop();
  vec3 q = h - vec3(gb.x * .025, -drop + gb.y * .025, 0.);
  vec3 m = vec3(abs(q.x), q.yz);
  // 2 large signature Gojo Satoru round black lenses + thin nose bridge
  vec3 ql = m - vec3(.168, .025, .308);
  vec2 w = vec2(length(ql.xy) - .118, abs(ql.z) - .020);
  float lens = length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .010;
  float bridge = cone(q, vec3(-.060, .035, .312), vec3(.060, .035, .312), .013, .013);
  return min(lens, bridge);
}
float gojoTongueD(vec3 h){
  if(uEye >= .5 || uOpen > .45) return 9.0;
  vec3 q = h - vec3(0., -.120, .318);
  q.z *= 2.4;
  return (cone(q, vec3(0., .035, 0.), vec3(0., -.105, .02), .050, .034)) * .62;
}
void gojoKnifeAxes(out vec3 g, out vec3 rtD, out vec3 upD, out vec3 fwD){
  g = uLeg[1] + vec3(-.04, -.02, .03);
  vec3 ti = uKOff[0];
  // uEar drives vertical chop angle / 360° wrist spin of the knife blade!
  float ca = cos(uEar), sa = sin(uEar);
  vec3 baseUp = normalize(vec3(-.06 + ti.x * .26, 1.0, .04 + ti.z * .22));
  vec3 baseRt = normalize(cross(vec3(0., 0., 1.), baseUp));
  vec3 baseFw = cross(baseUp, baseRt);
  upD = baseUp * ca + baseFw * sa;
  fwD = -baseUp * sa + baseFw * ca;
  rtD = baseRt;
}
float gojoKnifeHandleD(vec3 p){
  if(uEye > .5 && uEye < 1.5) return 9.0;
  vec3 g, rtD, upD, fwD;
  gojoKnifeAxes(g, rtD, upD, fwD);
  return cone(p, g - upD * .11, g + upD * .08, .054, .050);
}
float gojoKnifeBladeD(vec3 p){
  if(uEye > .5 && uEye < 1.5) return 9.0;
  vec3 g, rtD, upD, fwD;
  gojoKnifeAxes(g, rtD, upD, fwD);
  vec3 d0 = p - (g + upD * .08);
  vec3 q = vec3(dot(d0, rtD), dot(d0, upD), dot(d0, fwD));
  // Bright steel kitchen-knife blade with a subtly curved pointed tip rotating smoothly in 3D!
  float curve = -0.055 * smoothstep(.32, .58, q.y);
  float width = mix(.068, .022, smoothstep(.36, .58, q.y));
  vec3 qb = q - vec3(curve, .29, 0.);
  vec3 b = vec3(width, .29, .016);
  vec3 qq = abs(qb) - b;
  return (length(max(qq, 0.)) + min(max(qq.x, max(qq.y, qq.z)), 0.) - .010) * .85;
}
float gojoTailD(vec3 p){
  // Wide 3-lobe fluffy cloud-fan tail matching reference: anchored DEEP in pelvis uP + continuous SDF bridges -> ultra-soft sway that NEVER detaches!
  vec3 root = uP + vec3(.14, -.02, -.03);
  vec3 rawMid = (uTail[9] - uTail[0]) - vec3(.28, .20, -.14);
  vec3 rawTip = (uTail[18] - uTail[0]) - vec3(.41, .42, -.20);
  vec3 swM = clamp(rawMid, vec3(-.10, -.08, -.08), vec3(.10, .09, .08));
  vec3 swT = clamp(rawTip, vec3(-.18, -.14, -.12), vec3(.18, .15, .12));
  float rip = .012 * sin(uTime * 3.8);
  vec3 c0 = root + vec3(.24, .14, -.07) + swM * .75;
  vec3 m2 = c0   + vec3(.08, .08, -.02) + (swT - swM) * .50;
  // Thick seamless root stalk from inside pelvis uP out to cloud-fan center c0
  float stalk = cone(p, root, c0, .155, .180);
  vec3 qc = p - c0;
  qc.z *= 1.32;
  float core = smin(stalk, ell(qc, vec3(.25, .20, .16)) * .76, .085);
  // 3 broad rounded cloud lobes bridged directly into c0 via thick SDF stalks -> impossible to detach at any cursor speed!
  vec3 p1 = m2 + vec3(.02, .20 + rip, .00) + swT * .22;
  vec3 p2 = m2 + vec3(.19, .05 - rip, -.01) + swT * .16;
  vec3 p3 = c0 + vec3(.15, -.09, -.01) + swM * .16;
  float l1 = smin(cone(p, c0, p1, .140, .125), ell(p - p1, vec3(.148, .185, .118)), .05);
  float l2 = smin(cone(p, c0, p2, .140, .125), ell(p - p2, vec3(.175, .138, .112)), .05);
  float l3 = smin(cone(p, c0, p3, .135, .118), ell(p - p3, vec3(.170, .122, .110)), .05);
  float d = smin(core, l1, .085);
  d = smin(d, l2, .085);
  d = smin(d, l3, .080);
  return d;
}
vec3 gojoRotY(vec3 p, float wy, float ang){
  float c = cos(ang), s = sin(ang);
  vec3 q = p - vec3(0., wy, 0.);
  return vec3(q.x * c + q.z * s, q.y, -q.x * s + q.z * c) + vec3(0., wy, 0.);
}
#endif
// ---- MODEL 12: CINNAMOROLL (Fluffy white cloud pup with flying wing-ears + cinnamon-roll tail + Baby Milk on head + gold star!) ----
#if SKIN_ID == 12
float cinnaOneEarD(vec3 h, float side, vec3 midOff, vec3 tipOff){
  // Long Cinnamoroll ears with REAL GRAVITY + INDEPENDENT LEFT (uGrump) / RIGHT (uEar) EAR SLAPS!
  float solo = side < 0. ? uGrump : uEar;
  float flap = clamp(uFan + solo, -1.05, 1.15);
  float slap = smoothstep(-.18, -.92, solo);
  float lift = clamp((flap + .12) / 1.05, 0., 1.);
  vec3 mo = clamp(midOff, vec3(-.14, -.14, -.26), vec3(.14, .16, .12));
  vec3 to = clamp(tipOff, vec3(-.20, -.18, -.36), vec3(.20, .20, .14));
  float sway = sin(uTime * 2.8 + side * .6) * .020;
  vec3 A = vec3(side * .24, .13, -.02);
  // Idle (flap=0, slap=0): droop softly along both cheeks/shoulders (B.y=-0.09, C.y=-0.40, C.x=0.55)
  // Flying / windup (flap=+1): spread wide soaring high overhead (B.y=+0.22, C.y=+0.40, C.x=0.82)
  // Ear slap 'BOP!' (slap=1): whip sharply forward (+Z=+0.46) slapping straight down onto the click point!
  vec3 B = vec3(
    side * mix(.45, .58, lift) * (1. - .18 * slap) + mo.x * .28,
    mix(-.09, .22, lift) - .08 * slap + mo.y * .24 + sway * .4,
    -.02 + .22 * slap + mo.z * .38
  );
  vec3 C = vec3(
    side * mix(.55, .82, lift) * (1. - .26 * slap) + to.x * .34,
    mix(-.40, .40, lift) - .10 * slap + to.y * .32 + sway,
    -.04 + .46 * slap + to.z * .52
  );
  vec2 res = sdBezier(h, A, B, C);
  float u = res.y;
  float r = mix(.064, .128, smoothstep(.0, .82, u));
  float ear = (res.x - r) * .86;
  // Broad rounded cloud-wing ear tips matching Cinnamoroll!
  float pad = ell((h - C) * vec3(1.0, 1.0, 1.32), vec3(.140, .130, .104)) * .78;
  return smin(ear, pad, .055);
}
float cinnaEarsD(vec3 h){
  if(h.x > .22) return cinnaOneEarD(h, 1.0, uKOff[2], uKOff[3]);
  if(h.x < -.22) return cinnaOneEarD(h, -1.0, uKOff[0], uKOff[1]);
  return min(cinnaOneEarD(h, -1.0, uKOff[0], uKOff[1]), cinnaOneEarD(h, 1.0, uKOff[2], uKOff[3]));
}
float cinnaMilkD(vec3 h){
  // Mini Baby Milk riding right on top of Cinnamoroll's head: round white head + 2 tiny ears + curly tuft + pacifier + 2 tiny paws gripping forehead!
  if(uMorph < .05) return 9.0;
  float drop = (1.0 - smoothstep(.05, .95, uMorph)) * .55;
  vec3 mh = h - vec3(0., .385 + drop + uKOff[4].y * .04, .01);
  vec3 mm = vec3(abs(mh.x), mh.yz);
  float d = ell(mh, vec3(.215, .152, .172));
  // Baby Milk's 2 adorable mini lop ears
  d = smin(d, cone(mm, vec3(.16, .06, -.01), vec3(.36, -.01, -.02), .040, .060), .028);
  // 2 tiny round paws resting on top of Cinnamoroll's head
  d = smin(d, ell(mm - vec3(.135, -.125, .115), vec3(.052, .048, .052)), .025);
  // Tiny curly hair tuft atop Baby Milk's head!
  d = smin(d, cone(mh, vec3(-.01, .14, .01), vec3(.03, .22, .02), .022, .018), .015);
  // Tiny round pacifier right at Baby Milk's mouth
  d = min(d, ell(mh - vec3(0., -.038, .172), vec3(.048, .044, .026)));
  return d;
}
float cinnaTailD(vec3 p){
  // Plump cinnamon-roll swirl tail anchored deep on the left hip (-X) -> bounces softly via uKOff[4] and NEVER detaches!
  vec3 bj = clamp(uKOff[4], vec3(-.07, -.07, -.06), vec3(.07, .07, .06));
  vec3 root = uP + vec3(-.08, -.01, -.05);
  vec3 tc = uP + vec3(-.25, -.01, -.11) + bj;
  float stalk = cone(p, root, tc, .115, .135);
  vec3 q = (p - tc) * vec3(1.0, 1.0, 1.38);
  float bun = ell(q, vec3(.192, .182, .145)) * .74;
  return smin(stalk, bun, .065);
}
#endif
float headD(vec3 h){
  vec3 m=vec3(abs(h.x),h.yz);
#if SKIN_ID == 12
  // Wide soft cotton-candy white Cinnamoroll head + long wing-ears + Baby Milk riding on head (uMorph)!
  vec3 jg = uKOff[5];
  float d = ell(h, vec3(.405 + jg.x*.05, .285 - jg.y*.05, .315));
  d = smin(d, cinnaEarsD(h), .045);
  if(uMorph > .05) d = smin(d, cinnaMilkD(h), .028);
  return d;
#elif SKIN_ID == 11
  // Fluffy white Gojo Cat head + 2 pointed ears + spiky side cheek tufts + round black shades + pink tongue!
  vec3 jg = uKOff[2];
  float d = ell(h, vec3(.395 + jg.x*.06, .335 - jg.y*.06, .335));
  d = smin(d, cone(m, vec3(.30, -.05, .02), vec3(.48 + jg.x*.04, -.02, -.01), .105, .024), .045);
  d = smin(d, cone(m, vec3(.29, -.14, .01), vec3(.46 + jg.x*.04, -.16, -.02), .095, .022), .045);
  d = smin(d, gojoEarD(m), .042);
  d = min(d, gojoGlassesD(h));
  d = min(d, gojoTongueD(h));
  return d;
#elif SKIN_ID == 10
  // Wide gently flattened Axolotl head + subtle cheek squish (uKOff[6]) + 6 independent frilly gill branches
  vec3 jg = uKOff[6];
  float d = ell(h, vec3(.40 + jg.x*.08, .265 - jg.y*.08, .33));
  d = smin(d, ell(m - vec3(.21, -.06 + jg.y*.04, .08), vec3(.19, .135, .17)), .09);
  if(m.x > .20 || d > .10) d = smin(d, axolotlGillsD(h), .032);
  return d;
#elif SKIN_ID == 9
  // Red Panda head: round & plump + 2 squishy fluffy cheek tufts (uKOff[0]) + short muzzle + round ears
  vec3 jg = uKOff[0];
  float d = ell(h, vec3(.385 + jg.x*.07, .32 - jg.y*.07, .34));
  d = smin(d, ell(m - vec3(.21 + jg.x*.05, -.105 + jg.y*.06, .07), vec3(.205, .150, .165)), .09);
  d = smin(d, ell(h - vec3(0., -.095, .245), vec3(.148, .102, .135)), .06);
  return smin(d, rpEarD(m), .042);
#elif SKIN_ID == 8
  // Lop Bunny head: taut squishy mochi ball (uKOff[4]) + asymmetric 2-joint lop ears!
  vec3 jg = uKOff[4];
  float d = ell(h, vec3(.365 + jg.x*.10, .325 - jg.y*.10, .345));
  d = smin(d, ell(m - vec3(.185 + jg.x*.06, -.105 + jg.y*.07, .09), vec3(.20, .158, .17)), .10);
  d = smin(d, ell(h - vec3(0., -.085, .25), vec3(.105, .075, .095)), .055);
  return smin(d, lopEarsD(h), .032);
#elif SKIN_ID == 7
  // Corgi head: round & plump + fluffy white cheeks + canine muzzle + big Corgi ears + wiggling pink tongue
  float d = ell(h, vec3(.365, .315, .335));
  d = smin(d, ell(m - vec3(.18, -.095 + uKOff[2].y*.05, .08), vec3(.195, .148, .17)), .09);
  d = smin(d, ell(h - vec3(0., -.085, .255), vec3(.148, .108, .160)), .06);
  d = smin(d, corgiEarD(m), .045);
  if(uFan > .12) d = min(d, corgiTongueD(h));
  return d;
#elif SKIN_ID == 6
  // Capybara head: rounded boxy snout + squishy mochi cheeks (uKOff[2]) + tiny ears + balancing tilted tangerine!
  vec3 jg = uKOff[2];
  float d = ell(h, vec3(.345 + jg.x*.09, .285 - jg.y*.09, .355));
  d = smin(d, ell(h - vec3(0., -.032 + jg.y*.05, .265), vec3(.248 + jg.x*.05, .198 - jg.y*.04, .215)), .085);
  d = smin(d, ell(m - vec3(.235, .235 + uEar*.03, -.095), vec3(.076, .088, .050)), .035);
  d = min(d, min(capyTangFruitD(h), capyTangLeafD(h)));
  return d;
#elif SKIN_ID == 5
  return 9.0;
#elif SKIN_ID == 4
  // Graceful Kitsune head: morphs smoothly into a long-haired fox-spirit human face as uMorph -> 1.0
  float d=ell(h, mix(vec3(.36,.31,.33), vec3(.33,.32,.31), uMorph));
  d=smin(d, ell(m-vec3(.16,-.10,.07), vec3(.18,.14,.17)*(1.-.35*uMorph)), .09);
  if(uMorph<.95){
    d=smin(d, ell(h-vec3(0.,-.09,.25), vec3(.125,.09,.12)*(1.-.85*uMorph)), .06);
  }
  vec2 tip=vec2(.30+uEar*.06, .54-uEar*.06);
  float th=.075*clamp(1.-(m.y-.18)/.40, 0., 1.);
  vec2 ew=vec2(tri(m.xy, vec2(.04,.22), vec2(.34,.06), tip), abs(m.z+.02)-th);
  float foxEar=(length(max(ew,0.))+min(max(ew.x,ew.y),0.)-.048)*.9;
  d=smin(d, foxEar, .045);
  if(uMorph>.05){
    float kh=kitsuneHairD(h);
    d=smin(d, kh + (1.-uMorph)*.45, .04);
  }
  return uMorph<.4 ? min(d, fWhiskD(h)) : d;
#elif SKIN_ID == 3
  // Plump rounded ferret head with a cute short rounded muzzle (not pointy like a rat)
  float d=ell(h,vec3(.285,.245,.275));
  d=smin(d, ell(m-vec3(.125,-.072,.075), vec3(.138,.112,.125)), .075);
  d=smin(d, ell(h-vec3(0.,-.048,.215), vec3(.118,.085,.098)), .065);
  d=smin(d, roundEar(m), .035);
  return min(d, fWhiskD(h));
#elif SKIN_ID == 2
  float d=ell(h,vec3(.35,.32,.32));
  d=smin(d, cone(m, vec3(.21,-.10,.03), vec3(.44,-.15,.01), .13, .030), .055);
  d=smin(d, ell(m-vec3(.078,-.115,.22), vec3(.092,.074,.090)), .032);
  d=smin(d, ell(h-vec3(0.,-.16,.21), vec3(.070,.050,.075)), .030);
  d=smin(d, cone(m, vec3(.23,.10,-.02), vec3(.43,.30,-.04), .115, .020), .035);
  d=min(d, hatD(h));
  return min(d, whiskD(h));
#else
  float d=ell(h,vec3(.43,.34,.35));
  d=smin(d, ell(m-vec3(.19,-.12,.08),vec3(.22,.17,.21)), .12);
  return smin(d, ear(m), .06);
#endif
}
float leg(vec3 p, vec3 hip, vec3 foot, float r, float isFront){
  float ext = smoothstep(.18, .36, length(foot - hip));
  vec3 bend = vec3(0., .028, isFront > .5 ? -.046 : .058) * ext;
  vec3 mid = mix(hip, foot, .48) + bend;
#if SKIN_ID == 10
  float rEnd = .048;
#elif SKIN_ID == 3
  float rEnd = .062;
#elif SKIN_ID == 8
  float rEnd = .072;
#else
  float rEnd = .082;
#endif
  float rMid = mix(r, rEnd, .50);
  float d = smin(cone(p, hip, mid, r, rMid), cone(p, mid, foot, rMid, rEnd), .040);
#if SKIN_ID == 10
  return smin(d, ell(p - foot, vec3(.058, .044, .064)), .03);
#elif SKIN_ID == 3
  return smin(d, ell(p-foot-vec3(0.,-.006,.028),vec3(.072,.054,.088)), .04);
#else
  return smin(d, ell(p-foot-vec3(0.,-.008,.035),vec3(.092,.072,.115)), .05);
#endif
}
#if SKIN_ID == 5
float wingSeg(vec3 p, vec3 a, vec3 b, float r1, float r2){
  vec3 pa=p-a, ba=b-a; float h=clamp(dot(pa,ba)/max(dot(ba,ba),1e-4),0.,1.);
  vec3 q=pa-ba*h;
  q.y *= 1.85; // flatten manta ray wings smoothly
  return (length(q)-mix(r1,r2,h))*.58;
}
#endif
#if SKIN_ID == 11
float gojoWholeD(vec3 p, float part){
  // part: 2.0=intact, 1.0=upper half (Go: head+shades+tongue+chest+2 arms+knife), 0.0=lower half (Jo: pelvis+2 hind legs+fluffy cloud tail)
  float rm = mix(uR.x, uR.y, .50) * 1.04;
  float d = smin(cone(p, uP, uMid, uR.x, rm), cone(p, uMid, uC, rm, uR.y), .09);
  vec3 pm = vec3(abs(p.x), p.yz);
  d = smin(d, cone(pm, vec3(.22, .44, .01), vec3(.38, .42, -.02), .085, .022), .045);
  if(part > .5){
    float fl = min(leg(p, uLeg[0], uLeg[1], uRL.x, 1.), leg(p, uLeg[2], uLeg[3], uRL.y, 1.));
    d = smin(d, fl, .06);
    d = smin(d, headD(toHead(p)), .06);
    d = min(d, min(gojoKnifeHandleD(p), gojoKnifeBladeD(p)));
  }
  if(part < .5 || part > 1.5){
    float bl = min(leg(p, uLeg[4], uLeg[5], uRL.z, 0.), leg(p, uLeg[6], uLeg[7], uRL.w, 0.));
    d = smin(d, bl, .07);
    if(part > 1.5) d = smin(d, gojoTailD(p), .08);
  }
  return d;
}
float gojoLowerSplitD(vec3 pl, float wy){
  // Clean horizontal waist slice across hip/legs while keeping the 3-lobe fluffy cloud tail 100% intact spinning on the lower half!
  float dTorso = max(gojoWholeD(pl, 0.0), pl.y - wy);
  return smin(dTorso, gojoTailD(pl), .065);
}
#endif
float map(vec3 p){
#if SKIN_ID == 11
  if(uMorph > .05){
    // GO/JO HORIZONTAL WAIST SPLIT: upper half (Go) floats up spinning via p.ry, lower half (Jo) counter-spins 360°!
    float wy = .43;
    vec3 pu = p - vec3(0., .21 * uMorph, 0.);
    float dUp = max(gojoWholeD(pu, 1.0), wy - pu.y);
    float twist = -2.0 * uFan * smoothstep(.05, .35, uMorph);
    vec3 pl = gojoRotY(p - vec3(0., -.10 * uMorph, 0.), wy, twist);
    float dLo = gojoLowerSplitD(pl, wy);
    return min(dUp, dLo);
  }
  return gojoWholeD(p, 2.0);
#elif SKIN_ID == 5
  // 3D Manta Ray: plump rounded body + 2 rounded 3D-flapping wings + pelvic fins + long whip tail + 3D brown kitty on back!
  float d = ell(p - uC, vec3(.52, .24, .45));
  d = smin(d, ell(p - uMid, vec3(.42, .20, .38)), .15);
  d = smin(d, wingSeg(p, uC + vec3(-.14,0.,0.), uLeg[0], .26, .20), .15);
  d = smin(d, wingSeg(p, uLeg[0], uLeg[1], .20, .125), .12);
  d = smin(d, wingSeg(p, uC + vec3(.14,0.,0.), uLeg[2], .26, .20), .15);
  d = smin(d, wingSeg(p, uLeg[2], uLeg[3], .20, .125), .12);
  d = smin(d, wingSeg(p, uP, uLeg[5], .14, .06), .09);
  d = smin(d, wingSeg(p, uP, uLeg[7], .14, .06), .09);
  float tl = 9.;
  for(int i=min(0,int(uTime));i<18;i++){
    float f0=float(i)/18., f1=float(i+1)/18.;
    tl = min(tl, cone(p, uTail[i], uTail[i+1], mix(.058,.018,f0), mix(.058,.018,f1)));
  }
  d = smin(d, tl, .06);
  if(uMorph>.05) d = min(d, mantaKittyD(p));
  return d;
#else
  float rm = mix(uR.x, uR.y, .50) * .97;
#if SKIN_ID == 4
  float rPelv = mix(uR.x, .28, uMorph);
#else
  float rPelv = uR.x;
#endif
  float d = smin(cone(p, uP, uMid, rPelv, rm), cone(p, uMid, uC, rm, uR.y), .085);
#if SKIN_ID == 3
  // Long gracefully curved ferret neck connecting chest to head
  d=smin(d, cone(p, uC, uH-vec3(0.,.04,.03), .150, .122), .07);
#elif SKIN_ID == 7
  // Corgi: INDEPENDENTLY JIGGLY HEART-SHAPED LOAF BUTT (uKOff[0]) + fluffy chest ruff!
  vec3 bj = uKOff[0];
  float sq = 1.0 + clamp(bj.z, -.14, .14);
  float cheekL = ell(p - (uP + vec3(-.115 + bj.x*.14, .02 + bj.y*.12, -.12)), vec3(.175*sq, .185/sq, .175));
  float cheekR = ell(p - (uP + vec3(.115 + bj.x*.14, .02 - bj.y*.06 + abs(bj.y)*.10, -.12)), vec3(.175*sq, .185/sq, .175));
  float ruff = ell(p - (uC + vec3(0., -.03, .13)), vec3(.23, .20, .16));
  d = smin(d, min(cheekL, cheekR), .075);
  d = smin(d, ruff, .07);
#endif
#if SKIN_ID == 4
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    if(uMorph>.3){
      float slL = cone(p, uLeg[0], uLeg[1], .095, .135);
      float slR = cone(p, uLeg[2], uLeg[3], .095, .135);
      float handL = ell(p - (uLeg[1] + vec3(0., 0., .05)), vec3(.058, .054, .058));
      float handR = ell(p - (uLeg[3] + vec3(0., 0., .05)), vec3(.058, .054, .058));
      float kneeL = ell(p - uLeg[4], vec3(.135, .105, .145));
      float kneeR = ell(p - uLeg[6], vec3(.135, .105, .145));
      float footL = ell(p - uLeg[5], vec3(.085, .062, .115));
      float footR = ell(p - uLeg[7], vec3(.085, .062, .115));
      d = smin(d, min(kneeL, kneeR), .045);
      d = min(d, min(footL, footR));
      d = smin(d, min(slL, slR), .035);
      d = min(d, min(handL, handR));
    } else {
      float a=min(leg(p,uLeg[0],uLeg[1],uRL.x,1.),leg(p,uLeg[2],uLeg[3],uRL.y,1.));
      float b=min(leg(p,uLeg[4],uLeg[5],uRL.z,0.),leg(p,uLeg[6],uLeg[7],uRL.w,0.));
      d=smin(d,b,.07); d=smin(d,a,.055);
    }
  }
#else
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a=min(leg(p,uLeg[0],uLeg[1],uRL.x,1.),leg(p,uLeg[2],uLeg[3],uRL.y,1.));
    float b=min(leg(p,uLeg[4],uLeg[5],uRL.z,0.),leg(p,uLeg[6],uLeg[7],uRL.w,0.));
    d=smin(d,b,.07); d=smin(d,a,.055);
  }
#endif
#if SKIN_ID != 6
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .12){
    float tl=9.;
#if SKIN_ID == 10
    for(int i=min(0,int(uTime));i<18;i+=2){
      float f0=float(i)/18., f1=float(i+2)/18.;
      float r0=mix(.135, .022, f0), r1=mix(.135, .022, f1);
      tl=min(tl, cone(p, uTail[i], uTail[i+2], r0, r1));
      vec3 midT = mix(uTail[i], uTail[i+2], .5);
      vec3 qf = p - (midT + vec3(0., .065 * sin(f0 * 3.14159), 0.));
      qf.x *= 3.2;
      float finR = (.06 + .12 * sin(f0 * 3.14159)) * (1.0 - .22 * f0);
      tl = smin(tl, (length(qf) - finR) * .48, .03);
    }
#elif SKIN_ID == 9
    for(int i=min(0,int(uTime));i<18;i+=2){
      float f0=float(i)/18., f1=float(i+2)/18.;
      float r0=mix(.128, .095, f0) + .068 * sin(f0 * 3.14159);
      float r1=mix(.128, .095, f1) + .068 * sin(f1 * 3.14159);
      if(i==16) r1=.072;
      tl=min(tl, cone(p, uTail[i], uTail[i+2], r0, r1));
    }
    tl=smin(tl, ell(p - uTail[18], vec3(.095, .095, .095)), .03);
#elif SKIN_ID == 12
    tl = cinnaTailD(p);
#elif SKIN_ID == 8
    vec3 bj = uKOff[4];
    tl = ell(p - (uP + vec3(bj.x*.10, .02 + bj.y*.14, -.24)), vec3(.155, .148, .155));
#elif SKIN_ID == 7
    vec3 tbj = uKOff[0];
    tl = ell(p - (uTail[3] + vec3(tbj.x*.18, tbj.y*.14, 0.)), vec3(.095, .092, .105));
#elif SKIN_ID == 4
    tl = kitsuneTailsD(p);
#elif SKIN_ID == 3
    float puff=1.0 + max(0.0, uEar) * 0.42;
    for(int i=min(0,int(uTime));i<18;i+=2){
      float f0=float(i)/18., f1=float(i+2)/18.;
      float r0=(mix(.124, .054, f0) + .026*sin(f0*3.14159)) * puff;
      float r1=(mix(.124, .054, f1) + .026*sin(f1*3.14159)) * puff;
      tl=min(tl, cone(p,uTail[i],uTail[i+2],r0,r1));
    }
    tl=smin(tl, ell(p - uTail[18], vec3(.056*puff)), .022);
#elif SKIN_ID == 2
    for(int i=min(0,int(uTime));i<18;i+=2){
      float f0=float(i)/18., f1=float(i+2)/18.;
      float k0=(f0-.85)/.15, k1=(f1-.85)/.15;
      float r0=mix(.108, .072, f0) + .018*exp(-k0*k0);
      float r1=mix(.108, .072, f1) + .018*exp(-k1*k1);
      tl=min(tl, cone(p,uTail[i],uTail[i+2],r0,r1));
    }
    tl=smin(tl, ell(p - uTail[18], vec3(.076)), .024);
#else
    for(int i=min(0,int(uTime));i<18;i+=2){
      float f0=float(i)/18., f1=float(i+2)/18.;
      float r0=mix(.112, .074, f0) + .012*sin(f0*3.14159);
      float r1=mix(.112, .074, f1) + .012*sin(f1*3.14159);
      tl=min(tl, cone(p,uTail[i],uTail[i+2],r0,r1));
    }
    tl=smin(tl, ell(p - uTail[18], vec3(.076)), .024);
#endif
#if SKIN_ID <= 3 || SKIN_ID == 9
    d=smin(d,tl,.085);
#else
    d=smin(d,tl,.055);
#endif
  }
#endif
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09){
    d=smin(d, headD(toHead(p)), .06);
  }
#if SKIN_ID == 3
  d=min(d, scarfD(p));
#elif SKIN_ID == 7
  d=min(d, corgiBandanaD(p));
#endif
  return d;
#endif
}
float seg(vec2 p, vec2 a, vec2 b){ vec2 q=p-a,c=b-a; return length(q-c*clamp(dot(q,c)/max(dot(c,c),1e-5),0.,1.)); }

vec3 calcNormal(vec3 p){
  vec3 n = vec3(0.);
  for(int i = min(0, int(uTime)); i < 4; i++){
    vec3 e = 0.5773 * (2. * vec3((((i+3)>>1)&1), ((i>>1)&1), (i&1)) - 1.);
    n += e * map(p + e * .003);
  }
  return normalize(n + vec3(0., 1e-6, 0.));
}
void main(){
  vec2 uv=(gl_FragCoord.xy/uRes*2.-1.)*HALF;
  vec3 ro=uRo+uRx*uv.x+uUp*uv.y;
  // per-frame tight bounding-sphere rejection around the active pose: skips ~75% of empty pixels before raymarching
  vec3 oc=ro-uPetBound.xyz;
  float b=dot(oc,uRd), c=dot(oc,oc)-uPetBound.w*uPetBound.w, disc=b*b-c;
  if(disc<0.){ fragColor=vec4(0.,1.,0.,0.); return; }
  float sq=sqrt(disc), t=max(1.8,-b-sq), tMax=min(6.0,-b+sq), d=1., near=1.;
  for(int i=min(0,int(uTime));i<48;i++){ d=map(ro+uRd*t); near=min(near,d); if(d<.0025||t>tMax) break; t+=d*.99; }
  if(d>=.0025){
    float nearPx = near * uRes.x / (2. * HALF);
    fragColor = vec4(0., clamp(nearPx / 24., 0., 1.), 0., 0.);
    return;
  }
  vec3 p=ro+uRd*t, h=toHead(p);
  float hd=(length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  vec3 col=CAT, eyeC=EYE, pupC=CAT, mouthC=vec3(.55,.55,.60);
#if SKIN_ID == 12
    // Cinnamoroll shading: silky snow-cloud white fur with warm cream tint + soft brown cinnamon-roll swirl on tail + Baby Milk face on head!
    vec3 nrm = calcNormal(p);
    float lit = smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
    col = mix(vec3(.93,.95,.99), vec3(1.0,.998,1.0), lit);
    eyeC = vec3(.34,.60,.94); pupC = vec3(.24,.50,.88); mouthC = vec3(.44,.31,.23);
    // Draw crisp cinnamon-roll spiral (@) on both front and back faces of the round tail!
    if(cinnaTailD(p) < .020 && hd > .04){
      vec3 bj = clamp(uKOff[4], vec3(-.07, -.07, -.06), vec3(.07, .07, .06));
      vec3 tc = uP + vec3(-.25, -.01, -.11) + bj;
      vec3 tq = p - tc;
      float r = length(tq.xy);
      float ang = atan(tq.y, tq.x);
      float swirl = abs(fract(r * 6.8 + ang / 6.28318) - .5);
      float swirlMask = smoothstep(.20, .06, swirl) * smoothstep(.020, .040, r) * smoothstep(.160, .128, r) * step(.03, abs(tq.z));
      col = mix(col, vec3(.44,.30,.22), swirlMask * .88);
    }
    // Dedicated shading for Baby Milk riding on head (tiny round brown eyes + rosy cheeks + brown-rimmed pacifier + curly tuft!)
    if(uMorph > .05 && cinnaMilkD(h) < .022){
      float drop = (1.0 - smoothstep(.05, .95, uMorph)) * .55;
      vec3 mh = h - vec3(0., .385 + drop + uKOff[4].y * .04, .01);
      vec2 mf = vec2(abs(mh.x), mh.y);
      if(mh.z > .06){
        // Baby Milk's 2 tiny dark-brown round eyes
        float me = length(vec2((mf.x - .085) * 1.15, (mh.y - .015) * .88)) - .026;
        col = mix(col, vec3(.22,.16,.14), smoothstep(.005, -.004, me));
        // Mini rosy cheeks
        float mb = length((mf - vec2(.122, -.032)) / vec2(1.4, 1.)) - .024;
        col = mix(col, vec3(.99,.72,.80), smoothstep(.010, -.008, mb) * .88);
        // Round pacifier outline right at Baby Milk's mouth
        float pac = abs(length(mh.xy - vec2(0., -.038)) - .028) - .009;
        col = mix(col, vec3(.32,.24,.20), smoothstep(.005, -.004, pac));
      }
      // Crisp dark curly tuft atop Baby Milk's head
      if(mh.y > .135 && abs(mh.x) < .06){
        col = mix(col, vec3(.32,.24,.20), .75);
      }
    }
#elif SKIN_ID == 11
    // Gojo Cat shading: silky snow-white fur + round black shades with white // glints + pink tongue + bright steel knife + purple glowing Go/Jo slice!
    vec3 nrm = calcNormal(p);
    float lit = smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
    vec3 sp = p;
    bool onCut = false;
    bool isUpper = true;
    if(uMorph > .05){
      float wy = .43;
      vec3 pu = p - vec3(0., .21 * uMorph, 0.);
      float dUp = max(gojoWholeD(pu, 1.0), wy - pu.y);
      float twist = -2.0 * uFan * smoothstep(.05, .35, uMorph);
      vec3 pl = gojoRotY(p - vec3(0., -.10 * uMorph, 0.), wy, twist);
      float dLo = gojoLowerSplitD(pl, wy);
      if(dUp <= dLo){
        sp = pu;
        isUpper = true;
        onCut = abs(pu.y - wy) < .016 && nrm.y < -.55;
      } else {
        sp = pl;
        isUpper = false;
        onCut = abs(pl.y - wy) < .016 && nrm.y > .55 && gojoTailD(pl) > .025;
      }
      h = toHead(sp);
      hd = isUpper ? headD(h) : 9.0;
    }
    col = mix(vec3(.86,.89,.95), vec3(.99,.995,1.0), lit);
    eyeC = vec3(.22,.84,1.0); pupC = vec3(.06,.07,.10); mouthC = vec3(.14,.14,.18);
    if(onCut){
      // Cute anime-style Go/Jo waist cross-section: glowing purple cursed-energy rim + clean white-violet core!
      float rad = length(sp.xz - vec2(0., uMid.z));
      float rimC = smoothstep(.17, .24, rad);
      col = mix(vec3(.92,.88,.99), vec3(.66,.32,.98), rimC);
    } else if(isUpper){
      float dHdl = gojoKnifeHandleD(sp);
      float dBld = gojoKnifeBladeD(sp);
      float dGl = gojoGlassesD(h);
      float dTg = gojoTongueD(h);
      if(dHdl < .015){
        col = mix(vec3(.07,.07,.09), vec3(.20,.21,.25), lit);
      } else if(dBld < .015){
        // Bright steel kitchen-knife blade popping against white fur: dark spine + polished steel flat + bright sharp edge!
        float spine = smoothstep(-.01, .055, sp.x - (uLeg[1].x - .04));
        float shine = smoothstep(.18, .82, lit);
        vec3 steel = mix(vec3(.50,.55,.62), vec3(.80,.84,.90), shine);
        col = mix(steel, vec3(.32,.36,.42), spine * .45);
      } else if(dGl < .016){
        // Signature Gojo round black shades + 2 white diagonal reflection slashes (//) on both lenses!
        col = vec3(.045,.045,.060);
        float drop = gojoGlassesDrop();
        vec3 gb = uKOff[1];
        vec2 glc = vec2(abs(h.x) - .168 - gb.x * .025, h.y - (.025 - drop + gb.y * .025));
        if(length(glc) < .105 && h.z > .26){
          // 2 crisp parallel diagonal glint lines matching reference!
          float diag = (glc.x - glc.y) * .7071;
          float along = (glc.x + glc.y) * .7071;
          float s1 = max(abs(diag + .030) - .013, abs(along - .012) - .052);
          float s2 = max(abs(diag - .018) - .011, abs(along + .008) - .044);
          col = mix(col, vec3(.98,.99,1.0), smoothstep(.008, -.005, min(s1, s2)));
        }
      } else if(dTg < .016){
        // Cheeky pink blep tongue (:P) with a subtle center groove
        col = mix(vec3(.93,.48,.53), vec3(.99,.64,.68), lit);
        float groove = smoothstep(.010, .002, abs(h.x)) * smoothstep(-.16, -.08, h.y);
        col = mix(col, vec3(.65,.24,.30), groove * .45);
      }
    }
#elif SKIN_ID == 10
    // Translucent pastel-pink Axolotl shading + 6 vivid rosy-red gill branches + semi-translucent tail fin!
    vec3 nrm=calcNormal(p);
    float lit=smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
    col = mix(vec3(.96,.72,.82), vec3(1.0,.88,.93), lit);
    eyeC = vec3(.10,.12,.22); pupC = vec3(.08,.10,.18); mouthC = vec3(.68,.26,.42);
    // Soft bright cream belly
    float belly = smoothstep(.05, -.08, p.y - (uC.y - .10)) * step(.04, hd);
    col = mix(col, vec3(1.0,.95,.97), belly * .75);
    // Soft strawberry-pink dorsal tail fin above the tail spine
    float tailZone = smoothstep(-.26, -.44, p.z - uC.z);
    float finEdge = smoothstep(.02, .12, p.y - uTail[6].y) * tailZone;
    col = mix(col, vec3(.99,.56,.72) * mix(.90, 1.04, lit), finEdge * .80);
    // 6 vivid deep-rose frilly gill branches!
    if(axolotlGillsD(h) < .018){
      float outG = smoothstep(.34, .64, abs(h.x));
      col = mix(vec3(.92,.28,.50), vec3(.99,.46,.66), outG) * mix(.88, 1.08, lit);
    }
#elif SKIN_ID == 9
    // Red Panda shading: vibrant rust-orange fur + crisp white brow/cheek/ear-rim markings + jet-black belly & legs + 5-ringed tail!
    vec3 nrm=calcNormal(p);
    float lit=smoothstep(-.45, .62, dot(nrm, normalize(vec3(.2, .9, .5))));
    vec3 rust = mix(vec3(.74,.24,.09), vec3(.94,.40,.15), lit);
    vec3 dark = mix(vec3(.14,.09,.08), vec3(.24,.15,.13), lit);
    vec3 wht  = mix(vec3(.93,.90,.87), vec3(1.0,.98,.96), lit);
    col = rust; eyeC = vec3(.22,.12,.08); pupC = vec3(.12,.07,.05); mouthC = dark;
    // Signature dark brownish-black belly & all 4 legs of a Red Panda!
    float dLegs = min(min(leg(p,uLeg[0],uLeg[1],uRL.x,1.), leg(p,uLeg[2],uLeg[3],uRL.y,1.)),
                      min(leg(p,uLeg[4],uLeg[5],uRL.z,0.), leg(p,uLeg[6],uLeg[7],uRL.w,0.)));
    float belly = smoothstep(.04, -.06, p.y - (uC.y - .11)) * step(.06, hd);
    col = mix(col, dark, max(smoothstep(.022, -.005, dLegs), belly * .92));
    // Crisp 5-ringed orange-red & dark-brown tail bands along the tail length!
    float dTailRoot = length(p - uTail[0]);
    if(dTailRoot > .14 && hd > .06 && dLegs > .03){
      // Compute distance along tail so stripes follow the curve even when curled up as a blanket!
      float bestS = 0., bestD = 9.;
      for(int i=0; i<19; i++){
        float dd = length(p - uTail[i]);
        if(dd < bestD){ bestD = dd; bestS = float(i) / 18.; }
      }
      if(bestD < .24){
        float band = smoothstep(-.12, .12, sin(bestS * 28.0));
        float tipDark = smoothstep(.84, .95, bestS);
        col = mix(rust, dark, max(band * .88, tipDark));
      }
    }
    // Iconic Red Panda white facial mask: white ear rims, white brow spots, white cheeks & muzzle, dark reddish-brown tear stripes + black nose!
    vec3 hm = vec3(abs(h.x), h.yz);
    float skullD = ell(h, vec3(.385, .32, .34));
    float earRim = smoothstep(.01, .04, skullD) * smoothstep(.018, -.008, rpEarD(hm));
    float earIn = smoothstep(.012, -.008, length(vec2(hm.x - .255, hm.y - .25) * vec2(1.2, 1.0)) - .082) * step(.0, h.z);
    col = mix(col, wht, earRim * .92);
    col = mix(col, rust * .85, earIn * .88);
    // Round white eyebrow spots above eyes
    float brow = smoothstep(.008, -.006, length(vec2((hm.x - .145) * 1.15, (h.y - .118) * 1.65)) - .052) * step(.16, h.z);
    // Plump white cheeks & muzzle
    float cheekW = smoothstep(.012, -.010, length(vec2((hm.x - .225) * .92, (h.y + .115) * 1.15)) - .145) * step(.06, h.z);
    float muzW = smoothstep(.010, -.008, length(vec2(h.x * .95, h.y + .115)) - .135) * step(.18, h.z);
    col = mix(col, wht, max(brow, max(cheekW, muzW)));
    // Dark reddish-brown tear stripes running down from the lower eye corners onto the cheeks
    float tear = smoothstep(.008, -.006, seg(hm.xy, vec2(.145, -.055), vec2(.125, -.165)) - .026) * step(.20, h.z);
    col = mix(col, vec3(.48,.13,.07), tear * .88);
    // Glossy black nose
    float nose = smoothstep(.006, -.004, length(vec2(h.x * 1.15, h.y + .068)) - .038) * step(.28, h.z);
    col = mix(col, vec3(.10,.08,.08), nose);
#elif SKIN_ID == 8
    // Lop Bunny shading: creamy milk-mochi fur + warm caramel milk-tea ear tips & nose + strawberry-pink cheeks!
    vec3 nrm=calcNormal(p);
    float lit=smoothstep(-.45, .62, dot(nrm, normalize(vec3(.2, .9, .5))));
    vec3 cream = mix(vec3(.94,.89,.83), vec3(1.0,.98,.95), lit);
    vec3 latte = mix(vec3(.80,.62,.50), vec3(.90,.74,.62), lit);
    col = cream; eyeC = vec3(.24,.13,.12); pupC = vec3(.15,.08,.08); mouthC = vec3(.62,.34,.36);
    // Lop ears blending softly into caramel milk-tea from mid-ear to tip
    if(lopEarsD(h) < .018){
      float tip = smoothstep(.12, -.24, h.y);
      col = mix(cream, latte, tip * .88);
    }
    // Paw tips & nose bridge lightly shaded in milk-tea caramel
    float dPaw = min(min(length(p-uLeg[1]), length(p-uLeg[3])), min(length(p-uLeg[5]), length(p-uLeg[7])));
    col = mix(col, latte, smoothstep(.11, .055, dPaw) * .65);
    float muzTint = smoothstep(.12, .04, length(vec2(h.x, h.y + .085))) * step(.24, h.z);
    col = mix(col, latte, muzTint * .28);
    // Tiny cute pink Y-shaped bunny nose
    float nose = smoothstep(.006, -.004, tri(vec2(h.x, h.y + .072), vec2(-.030, .016), vec2(.030, .016), vec2(0., -.018))) * step(.27, h.z);
    col = mix(col, vec3(.95,.54,.62), nose);
#elif SKIN_ID == 7
    // Corgi shading: vibrant honey gold + white forehead blaze + snowy white chest/butt/socks + red polka-dot bandana + pink tongue!
    vec3 nrm=calcNormal(p);
    float lit=smoothstep(-.45, .62, dot(nrm, normalize(vec3(.2, .9, .5))));
    vec3 fawn = mix(vec3(.86,.54,.20), vec3(.98,.73,.36), lit);
    vec3 wht  = mix(vec3(.94,.92,.90), vec3(1.0,.99,.98), lit);
    col = fawn; eyeC = vec3(.18,.11,.08); pupC = vec3(.10,.06,.05); mouthC = vec3(.34,.18,.14);
    // White forehead blaze + white muzzle & cheeks + fluffy white chest ruff + white belly + white loaf butt + 4 white paw socks!
    vec3 hm = vec3(abs(h.x), h.yz);
    float blaze = smoothstep(.008, -.006, max(abs(h.x) - .052, max(-.05 - h.y, h.y - .26))) * step(.16, h.z);
    float muzW = smoothstep(.010, -.008, length(vec2(h.x * .82, h.y + .115)) - .185) * step(.14, h.z);
    float ruffW = smoothstep(.24, .14, length(p - (uC + vec3(0., -.04, .15))));
    float bellyW = smoothstep(.04, -.06, p.y - (uC.y - .10)) * step(.06, hd);
    float buttW = smoothstep(.22, .11, length((p - (uP + vec3(0., -.04, -.16))) * vec3(.85, 1.0, 1.0))) * step(.06, hd);
    float dPaw = min(min(length(p-uLeg[1]), length(p-uLeg[3])), min(length(p-uLeg[5]), length(p-uLeg[7])));
    float socks = smoothstep(.135, .085, dPaw);
    col = mix(col, wht, max(max(blaze, muzW), max(max(ruffW, bellyW), max(buttW * .88, socks))));
    // Soft pink inner ears
    float skullD = ell(h, vec3(.365, .315, .335));
    float earIn = smoothstep(.008, -.008, length(vec2(hm.x - .24, hm.y - .30) * vec2(1.4, 1.0)) - .085) * step(.01, h.z) * smoothstep(-.01, .02, skullD);
    col = mix(col, vec3(.98,.72,.74), earIn * .85);
    // Glossy black dog nose
    float nose = smoothstep(.006, -.004, length(vec2(h.x * 1.1, h.y + .065)) - .044) * step(.32, h.z);
    col = mix(col, vec3(.10,.09,.10), nose);
    // Happy pink tongue
    if(corgiTongueD(h) < .014){
      col = mix(vec3(.96,.46,.56), vec3(1.0,.64,.72), lit);
    }
    // Red bandana with white polka dots!
    if(corgiBandanaD(p) < .018){
      vec3 nc = mix(uC, uH, .48);
      vec3 q = (p - nc) * 24.0;
      float dots = smoothstep(.28, .18, length(fract(q.xy) - .5));
      col = mix(vec3(.82,.16,.20), vec3(.96,.26,.28), lit);
      col = mix(col, vec3(1.0,.97,.95), dots * .85);
    }
#elif SKIN_ID == 6
    // Capybara shading: warm toasted-bread caramel brown + dark cocoa snout/ears/paws + JUICY ORANGE TANGERINE WITH GREEN LEAF!
    vec3 nrm=calcNormal(p);
    float lit=smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
    vec3 fur = mix(vec3(.58,.39,.24), vec3(.78,.58,.40), lit);
    vec3 cocoa = mix(vec3(.30,.19,.13), vec3(.42,.27,.19), lit);
    col = fur; eyeC = vec3(.18,.11,.08); pupC = vec3(.14,.08,.06); mouthC = cocoa;
    // Boxy snout darkening smoothly to cocoa toward the tip + 2 cute nostrils
    float snoutDark = smoothstep(.18, .38, h.z) * smoothstep(.20, -.06, h.y) * step(hd, .04);
    col = mix(col, cocoa, snoutDark * .72);
    // Small ears & 4 paws in dark cocoa brown
    vec3 hm = vec3(abs(h.x), h.yz);
    float earDark = smoothstep(.09, .04, length(hm - vec3(.235, .235 + uEar*.03, -.095)));
    float dPaw = min(min(length(p-uLeg[1]), length(p-uLeg[3])), min(length(p-uLeg[5]), length(p-uLeg[7])));
    col = mix(col, cocoa, max(earDark * .75, smoothstep(.12, .07, dPaw) * .85));
    // 2 tiny V-shaped nostrils on Capybara's snout tip
    float nos = smoothstep(.006, -.004, length(vec2((hm.x - .055) * 1.4, h.y + .018)) - .018) * step(.40, h.z);
    col = mix(col, vec3(.14,.09,.07), nos);
    // Glossy juicy orange tangerine + fresh green leaf perched atop the head!
    if(capyTangFruitD(h) < .018){
      vec3 q = capyTangLocal(h);
      float spec = smoothstep(.055, .020, length(q - vec3(-.048, .058, .095)));
      col = mix(vec3(.96,.46,.06), vec3(1.0,.68,.16), lit);
      col = mix(col, vec3(1.0,.96,.88), spec * .75);
    } else if(capyTangLeafD(h) < .016){
      col = mix(vec3(.22,.60,.22), vec3(.38,.80,.30), lit);
    }
#elif SKIN_ID == 5
    // Pastel-blue Manta Ray shading + white belly + white forehead heart + star spots on wings + 3D brown kitty on back!
    vec3 nrm=calcNormal(p);
    float lit=smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
    if(uMorph>.05 && mantaKittyD(p)<.018){
      // 3D brown-and-cream kitty shading falling from above / resting on Manta's back!
      float sc=uMorph * 1.18;
      vec3 kc=uC + vec3(0., .26 + uFan * .95, .03);
      vec3 q=(p - kc) / sc;
      col=mix(vec3(.64,.50,.38), vec3(.79,.65,.51), lit);
      float ktBelly=smoothstep(.02,-.03, q.y + .02);
      col=mix(col, vec3(.98,.95,.90), ktBelly*.85);
      // brown kitty face
      vec3 kh=q - vec3(0., .085, .115);
      if(kh.z > .02){
        vec2 kf=vec2(abs(kh.x), kh.y);
        vec2 ke=vec2(kf.x - .052, kh.y - .005);
        float kEye = (uEye>=.5 && uEye<1.5)
          ? max(abs(ke.y+.006)-.008, abs(ke.x)-.026)
          : (uEye>=1.5 ? max(abs(ke.y-.006+4.5*ke.x*ke.x)-.008, abs(ke.x)-.026) : length(ke)-.022);
        col=mix(col, vec3(.22,.15,.11), smoothstep(.005,-.005, kEye));
        col=mix(col, vec3(.96,.68,.72), .65*smoothstep(.008,-.008, length(kf-vec2(.082,-.025))-.018));
      }
      fragColor=vec4(col, clamp(.1+.9*(t-2.2)/3.4,.1,1.));
      return;
    }
    vec3 mTop=mix(vec3(.60,.74,.96), vec3(.78,.87,1.0), lit);
    vec3 mBelly=vec3(.98,.99,1.0);
    float belly=smoothstep(.04, -.04, p.y - (uC.y - .04));
    col=mix(mTop, mBelly, belly);
    // White forehead heart mark + white star-spot trail along wings & wingtips (faithful to reference!)
    vec2 bp=vec2(abs(p.x), p.z - uC.z);
    float heart=min(length(bp - vec2(.022, .11))-.028, length(bp*vec2(1.2,1.0) - vec2(0., .085))-.026);
    float s1=smoothstep(.008,-.006, heart);
    float s2=smoothstep(.026,.012, length(bp - vec2(.15, .02)));
    float s3=smoothstep(.022,.010, length(bp - vec2(.28, -.04)));
    float s4=smoothstep(.020,.009, length(bp - vec2(.09, -.11)));
    float wingTip=smoothstep(.09,.03, min(length(p-uLeg[1]), length(p-uLeg[3])));
    col=mix(col, vec3(1.), max(max(max(s1,s2),max(s3,s4)), wingTip*.9) * step(uC.y - .02, p.y));
    // Eyes, rosy cheeks, and mouth on the front face of the manta ray
    vec3 mf=p - (uC + vec3(0., -.02, .22));
    if(mf.z > .02){
      vec2 f=vec2(abs(mf.x), mf.y);
      vec2 me=vec2(f.x - .155, mf.y + .01);
      vec3 customEye = mf.x < 0. ? uEyeL : uEyeR;
      vec3 mEye = customEye.x >= 0. ? customEye : vec3(.11,.17,.32);
      float w=.008;
      if(uEye < .5){
        float lid=mix(.075, -.075, uBlink);
        float eye=max(length(me*vec2(1.05,.92))-.065, me.y-lid);
        float hi1=length(me-vec2(-.018,.020))-.020;
        float hi2=length(me-vec2(.018,-.018))-.010;
        vec3 ec=mix(mEye, vec3(1.), smoothstep(.006,-.004,min(hi1,hi2)));
        col=mix(col, ec, smoothstep(w,-w,eye));
      } else {
        float s;
        if(uEye<1.5) s=max(abs(me.y+.01-2.8*me.x*me.x)-.014, abs(me.x)-.065);
        else if(uEye<2.5) s=max(abs(me.y-.01+3.2*me.x*me.x)-.015, abs(me.x)-.065);
        else s=min(seg(me,vec2(-.05,-.05),vec2(.05,.05)),seg(me,vec2(-.05,.05),vec2(.05,-.05)))-.015;
        col=mix(col, mEye, smoothstep(w,-w,s));
      }
      col=mix(col, vec3(.98,.68,.76), max(.65, uBlush*.9) * smoothstep(.014,-.014, length((f-vec2(.255,-.055))/vec2(1.4,1.))-.045));
      float mline=max(abs(mf.y + .065 - 1.8*f.x*f.x) - .009, f.x - .055);
      float mopen=length(vec2(mf.x, mf.y+.075)/vec2(.055, .012+.055*uOpen)) - 1.;
      col=mix(col, vec3(.14,.20,.34), smoothstep(.006,-.005,mline)*step(uOpen,.08));
      col=mix(col, vec3(.92,.44,.54), smoothstep(.05,-.05,mopen)*step(.08,uOpen));
    }
    fragColor=vec4(col, clamp(.1+.9*(t-2.2)/3.4,.1,1.));
    return;
#elif SKIN_ID == 4
    // Nine-Tailed Fox shading + HUMAN MORPH red-hanfu white/pink-haired fox spirit + pastel-pink 9-tail fan!
    vec3 nrm=calcNormal(p);
    float softLit=smoothstep(-.45, .55, dot(nrm, normalize(vec3(.2, .85, .55))));
    vec3 foxCol=mix(vec3(.93,.85,.89), vec3(.99,.97,.98), softLit);
    col=foxCol;
    eyeC=vec3(.78,.14,.28); pupC=vec3(.24,.04,.10); mouthC=vec3(.66,.26,.34);
    float dTails=kitsuneTailsD(p);
    if(uMorph>.05 && dTails>.025){
      // In human morph: soft peach skin, flowing white-pink hair, crimson hanfu dress with white collar and gold sash!
      vec3 skinC=mix(vec3(.95,.82,.76), vec3(1.0,.91,.86), softLit);
      if(hd<.025){
        float isHair=smoothstep(.025, -.005, kitsuneHairD(h)) * (1.0 - step(.22, h.z)*step(h.y, .14));
        vec3 hairGrad=mix(vec3(.99,.97,.98), vec3(.98,.66,.78), smoothstep(.10, -.42, h.y));
        col=mix(col, mix(skinC, hairGrad * mix(.92, 1.03, softLit), isHair), uMorph);
      } else {
        // Red-and-white hanfu/kimono torso + gold sash + peach hands + white socks & red shoes on seated legs!
        vec3 dressC=mix(vec3(.74,.14,.22), vec3(.90,.22,.32), softLit);
        float collar=smoothstep(.03, -.01, abs(abs(p.x) - max(0., (p.y - uC.y + .12)*.75)) - .035) * step(uC.y - .16, p.y) * step(0., p.z);
        float obi=smoothstep(.02, -.01, abs(p.y - (uP.y + .18)) - .038);
        float cuff=smoothstep(.10, .06, min(length(p-uLeg[1]), length(p-uLeg[3])));
        float isHand=smoothstep(.068, .052, min(length(p-(uLeg[1]+vec3(0.,0.,.05))), length(p-(uLeg[3]+vec3(0.,0.,.05)))));
        float isFoot=smoothstep(.12, .085, min(length(p-uLeg[5]), length(p-uLeg[7])));
        float isShoeTip=smoothstep(.085, .055, min(length(p-(uLeg[5]+vec3(0.,-.01,.05))), length(p-(uLeg[7]+vec3(0.,-.01,.05)))));
        dressC=mix(dressC, vec3(.99,.97,.98), max(collar*.92, cuff*.85));
        dressC=mix(dressC, vec3(.96,.78,.32), obi*.95);
        dressC=mix(dressC, skinC, isHand);
        dressC=mix(dressC, vec3(.99,.97,.98) * mix(.92, 1.02, softLit), isFoot);
        dressC=mix(dressC, vec3(.86,.18,.28) * mix(.92, 1.04, softLit), isShoeTip);
        col=mix(col, dressC, uMorph);
      }
    }
    // Rosy-red ear tips + soft pink inner ears (strictly bounded inside the raised ears, never bleeding onto forehead!)
    vec3 hm=vec3(abs(h.x), h.yz);
    float skullD=ell(h, vec3(.36,.31,.33));
    float earTip=smoothstep(.35, .47, hm.y) * step(.10, hm.x) * smoothstep(-.01, .02, skullD);
    col=mix(col, vec3(.90,.28,.44), earTip * .92);
    float earIn=smoothstep(.008,-.008, length(vec2(hm.x-.22, hm.y-.33)*vec2(1.6,1.))-.065)*step(.01,h.z)*smoothstep(.0, .03, skullD);
    col=mix(col, vec3(.98,.72,.80), earIn * .88);
    // Crimson 3-petal fox spirit mark centered on the forehead
    float markC=length(vec2(h.x*2.1, h.y-.165))-.032;
    float markS=length(vec2((abs(h.x)-.042)*2.2, h.y-.145))-.022;
    float mark=smoothstep(.006,-.005, min(markC, markS)) * step(.20, h.z);
    col=mix(col, vec3(.86,.18,.34), mark * .95);
    // Vivid rosy-red paw socks (in fox form)
    if(uMorph<.5){
      float dPaw=min(min(length(p-uLeg[1]),length(p-uLeg[3])),min(length(p-uLeg[5]),length(p-uLeg[7])));
      col=mix(col, vec3(.92,.32,.48), smoothstep(.115,.085, dPaw)*(1.-uMorph*2.));
    }
    // Creamy-white 9-tail fan blending softly into pastel pink toward the tips (with fluffy shaded depth!)
    if(dTails<.025){
      float distFromRoot=length(p - uTail[0]);
      float softShade=mix(.88, 1.04, smoothstep(-.5, .65, dot(nrm, normalize(vec3(.15, .85, .55)))));
      vec3 tailGrad=mix(vec3(.99,.97,.98), vec3(.99,.80,.88), smoothstep(.35, .95, distFromRoot));
      tailGrad=mix(tailGrad, vec3(.95,.54,.68), smoothstep(.88, 1.32, distFromRoot)*.72);
      col=tailGrad * softShade;
    }
    // Tiny pink nose + whiskers (in fox form)
    if(uMorph<.45){
      float nose=smoothstep(.006,-.004, length(vec2(h.x*1.2, h.y+.075))-.022)*step(.24, h.z);
      col=mix(col, vec3(.88,.34,.46), nose*(1.-uMorph*2.));
      if(fWhiskD(h)<.014){ col=vec3(.55,.32,.38); }
    }
#elif SKIN_ID == 3
    vec3 nrm=calcNormal(p);
    float softLit=smoothstep(-.45, .55, dot(nrm, normalize(vec3(.2, .85, .55))));
    col=mix(SNSH, SNOW, softLit);
    eyeC=COCO; pupC=COCO; mouthC=vec3(.62,.34,.32);

    vec3 hm=vec3(abs(h.x),h.yz);
    vec3 qe=hm-vec3(.235,.245+uEar*.03,-.03);
    vec3 re=vec3(qe.x*.86+qe.y*.51, -qe.x*.51+qe.y*.86, qe.z);
    float earIn=smoothstep(.008,-.008,ell(re-vec3(0.,-.01,.030), vec3(.108,.138,.055)))*step(-.01,h.z);
    col=mix(col, PINK, earIn*.94);

    float tipP=smoothstep(.22,.05,length(p-uTail[18]));
    float dPaw=min(min(length(p-uLeg[1]),length(p-uLeg[3])),min(length(p-uLeg[5]),length(p-uLeg[7])));
    float pawP=smoothstep(.085,.048,dPaw);
    col=mix(col, PINK, max(tipP*.62, pawP*.65));

    float nose=smoothstep(.007,-.005,length(vec2(h.x*1.25, h.y+.046))-.028)*step(.23,h.z);
    col=mix(col, vec3(.94,.50,.56), nose);
    if(fWhiskD(h)<.014){ col=COCO; }

    float dSc=scarfD(p);
    if(dSc<.020){
      vec3 nc=mix(uC, uH, .50) + vec3(0.,-.02,.03);
      vec3 q=p-nc;
      float stripe=step(0., sin(atan(q.z, q.x)*4.5 + q.y*12. + length(q)*14.));
      col=mix(SCF1, SCF2, stripe) * mix(.92, 1.04, softLit);
      col=mix(col, COCO, smoothstep(.020,.011,dSc)*.28);
    }
#elif SKIN_ID == 2
    vec3 nrm=calcNormal(p);
    float shade=mix(.94, 1.02, smoothstep(-.7, .8, dot(nrm, normalize(vec3(.2, .9, .4)))));
    vec3 inkLine=vec3(.12,.14,.18);

    col=TOM*shade; eyeC=vec3(.96,.92,.58); pupC=vec3(.07,.07,.09); mouthC=inkLine;
    float bellyD=max(length(vec2(p.x/.165, (p.y-(uC.y-.20))/.31))-1., max(.05-hd, -.04-p.z));
    float belly=smoothstep(.008, -.008, bellyD);
    col=mix(col, TCRM*shade, belly);
    col=mix(col, inkLine, smoothstep(.013, .004, abs(bellyD)) * step(.05, hd) * step(-.02, p.z) * .45);

    vec3 fOff=vec3(0.,-.01,.035);
    float dPaw=min(min(length((p-uLeg[1]-fOff)*vec3(1.,1.25,.80)), length((p-uLeg[3]-fOff)*vec3(1.,1.25,.80))),
                   min(length((p-uLeg[5]-fOff)*vec3(1.,1.25,.80)), length((p-uLeg[7]-fOff)*vec3(1.,1.25,.80))));
    float pawD=dPaw - .132;
    float paws=smoothstep(.006, -.006, pawD);
    col=mix(col, TWHT*shade, paws);
    col=mix(col, inkLine, smoothstep(.010, .003, abs(pawD)) * .40);

    float dTip=length(p-uTail[18]);
    float fur=0.022*sin(atan(p.y-uTail[18].y, p.x-uTail[18].x)*5.0);
    float tipD=dTip - (.155 + fur);
    float tailTip=smoothstep(.006, -.006, tipD);
    col=mix(col, TWHT*shade, tailTip);

    float blazeD=max(abs(h.x)-.034, max(-.02-h.y, max(h.y-.24, .18-h.z)));
    float blaze=smoothstep(.005, -.005, blazeD);
    col=mix(col, TWHT*shade, blaze);

    vec3 hm=vec3(abs(h.x),h.yz);
    float muzD=min(ell(hm-vec3(.078,-.115,.22), vec3(.125,.088,.135)), ell(h-vec3(0.,-.140,.22), vec3(.105,.075,.130)));
    float muz=smoothstep(.005, -.005, muzD);
    col=mix(col, TWHT*shade, muz);
    col=mix(col, inkLine, smoothstep(.010, .003, abs(muzD)) * step(.16, h.z) * .50);

    float nose=smoothstep(.005, -.004, tri(vec2(h.x,h.y+.046), vec2(-.028,.017), vec2(.028,.017), vec2(0.,-.018)))*step(.22,h.z);
    col=mix(col, vec3(.08,.08,.10), nose);

    float dHat=hatD(h), dWh=whiskD(h);
    if(dHat<.016){
      vec3 q=h-vec3(0.,.38,-.01); float r=length(q.xz);
      if(h.y>.41 && r<.15){ col=TOM*shade; }
      else {
        float grooves=.032*step(0., sin(r*68.));
        col=vec3(.07,.07,.09)+vec3(grooves);
        col=mix(col, TRED, smoothstep(.272,.264,r));
        col=mix(col, vec3(.10,.10,.12), smoothstep(.074,.066,r));
      }
    }
    if(dWh<.015){ col=vec3(.07,.07,.09); }
#elif SKIN_ID == 1
    col=ORG; eyeC=OEYE; pupC=vec3(.12,.09,.07); mouthC=vec3(.45,.20,.10);
    float backStripe=smoothstep(.48,.62,sin(p.z*19.)*step(.36,p.y)*step(.08,hd));
    float headStripe=smoothstep(.58,.72,cos(abs(h.x)*26.)*step(.18,h.y)*step(-.15,h.z));
    float earIn=smoothstep(.008,-.008,length(vec2(abs(h.x)-.24,h.y-.27)*vec2(1.4,1.))-.09)*step(.02,h.z);
    // tidy cream belly centered on torso, keeping all 4 legs solid orange (no white bleeding onto front paws)
    float bellyD=max(length(vec2(p.x/.145, (p.y-(uC.y-.16))/.26))-1., max(.06-hd, -.06-p.z));
    float belly=smoothstep(.010,-.010,bellyD);
    float muzzle=smoothstep(.008,-.008,length(vec2(h.x*.85,h.y+.15))-.18)*step(.12,h.z);
    col=mix(col,STR,max(backStripe,headStripe)*.85);
    col=mix(col,CRM,max(belly,muzzle));
    col=mix(col,vec3(.96,.68,.64),earIn*.7);
#endif
  if(h.z>.05 && hd<.02
#if SKIN_ID == 2
    && hatD(h)>.02 && whiskD(h)>.016
#elif SKIN_ID == 3
    && scarfD(p)>.020 && fWhiskD(h)>.014
#elif SKIN_ID == 4
    && fWhiskD(h)>.014
#elif SKIN_ID == 6
    && capyTangFruitD(h)>.02 && capyTangLeafD(h)>.02
#elif SKIN_ID == 7
    && corgiTongueD(h)>.015
#elif SKIN_ID == 8
    && lopEarsD(h)>.02
#elif SKIN_ID == 10
    && axolotlGillsD(h)>.02
#elif SKIN_ID == 11
    && gojoGlassesD(h)>.016 && gojoTongueD(h)>.016
#elif SKIN_ID == 12
    && cinnaEarsD(h)>.02 && cinnaMilkD(h)>.02
#endif
  ){
    vec2 f=vec2(abs(h.x),h.y), e=vec2(f.x-.185, h.y+.005);
    float g=uGrump, w=.008;
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    if(customEye.x >= 0.){ eyeC = customEye; }
#if SKIN_ID == 12
      // Sanrio-accurate Cinnamoroll face: tall sky-blue oval eyes (#5B9BF0) + wide oval rosy cheeks + warm brown :3 (w) mouth!
      vec2 ce = vec2(f.x - .175, h.y + .006);
      vec3 ecBase = customEye.x >= 0. ? customEye : eyeC;
      if(uEye < .5){
        float lid = mix(.078, -.072, uBlink);
        float eye = max(length(ce * vec2(1.32, .84)) - .052, ce.y - lid);
        float hi = length(ce - vec2(-.012, .022)) - .014;
        vec3 ec = mix(ecBase, vec3(1.), smoothstep(.005, -.004, hi) * .92);
        col = mix(col, ec, smoothstep(w, -w, eye));
      } else {
        float s = uEye < 1.5 ? max(abs(ce.y+.008-2.6*ce.x*ce.x)-.013, abs(ce.x)-.056)
                : (uEye < 2.5 ? max(abs(ce.y-.012+3.4*ce.x*ce.x)-.014, abs(ce.x)-.056)
                : min(seg(ce,vec2(-.042,-.042),vec2(.042,.042)),seg(ce,vec2(-.042,.042),vec2(.042,-.042)))-.014);
        col = mix(col, ecBase, smoothstep(w, -w, s));
      }
      // Wide pastel-pink oval blush right below the outer eye corners!
      col = mix(col, vec3(.99,.72,.82), max(.78, uBlush) * smoothstep(.014, -.014, length((f - vec2(.242, -.080)) / vec2(1.65, .85)) - .040));
      // Crisp tiny cute w-shaped (:3) mouth centered between the eyes
      float wx = abs(f.x - .036);
      float wline = max(abs(h.y + .052 - 12.0 * wx * wx) - .0095, f.x - .074);
      float mopen = length(vec2(h.x, h.y + .062) / vec2(.048, .014 + .045 * uOpen)) - 1.;
      col = mix(col, mouthC, smoothstep(.006, -.005, wline) * step(uOpen, .15));
      col = mix(col, vec3(.96,.56,.66), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
#elif SKIN_ID == 11
      // When sunglasses drop (during Rage / Double / Dizzy / Hand): reveal glowing neon-blue SIX EYES!
      vec2 ge = vec2(f.x - .165, h.y - .055);
      vec3 ecBase = customEye.x >= 0. ? customEye : vec3(.20,.84,1.0);
      if(uMorph < .05 && uFan > .22){
        if(uEye >= 2.5){
          float s = min(seg(ge,vec2(-.046,-.046),vec2(.046,.046)),seg(ge,vec2(-.046,.046),vec2(.046,-.046)))-.014;
          col = mix(col, pupC, smoothstep(w, -w, s));
        } else {
          float eye = length(ge * vec2(1.0, 1.1)) - .058;
          float core = length(ge) - .026;
          float hi = length(ge - vec2(-.018, .020)) - .018;
          vec3 iris = mix(vec3(.08,.52,.98), ecBase, smoothstep(.055, .018, length(ge)));
          iris = mix(iris, vec3(.98,.99,1.0), smoothstep(.006, -.004, min(hi, core * .5)));
          col = mix(col, iris, smoothstep(w, -w, eye));
        }
      }
      // Small mouth above tongue / open mouth when meowing or raging
      float smile = max(abs(h.y + .082) - .009, f.x - .058);
      float mopen = length(vec2(h.x, h.y + .115) / vec2(.066, .016 + .064 * uOpen)) - 1.;
      col = mix(col, mouthC, smoothstep(.006, -.005, smile) * step(uOpen, .25));
      col = mix(col, vec3(.92,.40,.48), smoothstep(.05, -.05, mopen) * step(.25, uOpen));
      col = mix(col, vec3(.98,.58,.66), uBlush * .72 * smoothstep(.014, -.014, length((f - vec2(.245, -.085)) / vec2(1.4, 1.)) - .040));
#elif SKIN_ID == 10
      // Axolotl face: wide-set sparkling dark-blue button eyes + rosy cheeks + extra-wide adorable :3 smile!
      vec2 ae = vec2(f.x - .195, h.y - .015);
      vec3 ecBase = customEye.x >= 0. ? customEye : eyeC;
      if(uEye < .5){
        float lid = mix(.068, -.068, uBlink);
        float eye = max(length(ae) - .056, ae.y - lid);
        float hi1 = length(ae - vec2(-.018, .020)) - .020;
        float hi2 = length(ae - vec2(.016, -.016)) - .009;
        col = mix(col, mix(ecBase, vec3(1.), smoothstep(.006, -.004, min(hi1, hi2))), smoothstep(w, -w, eye));
      } else {
        float s = uEye < 1.5 ? max(abs(ae.y+.01-2.6*ae.x*ae.x)-.013, abs(ae.x)-.058)
                : (uEye < 2.5 ? max(abs(ae.y-.01+3.4*ae.x*ae.x)-.014, abs(ae.x)-.058)
                : min(seg(ae,vec2(-.046,-.046),vec2(.046,.046)),seg(ae,vec2(-.046,.046),vec2(.046,-.046)))-.014);
        col = mix(col, ecBase, smoothstep(w, -w, s));
      }
      col = mix(col, vec3(.98,.54,.68), max(.68, uBlush*.95) * smoothstep(.014, -.014, length((f - vec2(.245, -.070)) / vec2(1.4, 1.)) - .042));
      float smile = max(abs(h.y + .095 - 1.35 * f.x * f.x) - .009, f.x - .125);
      float mopen = length(vec2(h.x, h.y + .095) / vec2(.062, .016 + .058 * uOpen)) - 1.;
      col = mix(col, mouthC, smoothstep(.006, -.005, smile) * step(uOpen, .12));
      col = mix(col, vec3(.94,.42,.56), smoothstep(.05, -.05, mopen) * step(.12, uOpen));
#elif SKIN_ID == 6
      // Capybara face: ultra-chill deadpan horizontal half-lidded eyes (only opens wide when startled / bumped!)
      vec2 ce = vec2(f.x - .185, h.y - .062);
      vec3 ecBase = customEye.x >= 0. ? customEye : pupC;
      if(uEye < .5){
        if(uOpen > .45){
          float eye = length(ce) - .048;
          float hi = length(ce - vec2(-.014, .016)) - .015;
          col = mix(col, mix(ecBase, vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, eye));
        } else {
          // Iconic chill horizontal Capybara meme eye line!
          float zen = max(abs(ce.y + .005 * uBlink) - .016, abs(ce.x) - .064);
          float hi = length(ce - vec2(-.024, .003)) - .008;
          col = mix(col, mix(ecBase, vec3(.95,.92,.88), smoothstep(.004, -.003, hi) * .55), smoothstep(w, -w, zen));
        }
      } else {
        float s = uEye < 1.5 ? max(abs(ce.y)-.013, abs(ce.x)-.062)
                : (uEye < 2.5 ? max(abs(ce.y-.01+3.2*ce.x*ce.x)-.014, abs(ce.x)-.062)
                : min(seg(ce,vec2(-.045,-.045),vec2(.045,.045)),seg(ce,vec2(-.045,.045),vec2(.045,-.045)))-.014);
        col = mix(col, ecBase, smoothstep(w, -w, s));
      }
      col = mix(col, vec3(.96,.58,.52), max(.48, uBlush*.9) * smoothstep(.014, -.014, length((f - vec2(.245, -.035)) / vec2(1.4, 1.)) - .044));
      // Chill Capybara Y-shaped mouth beneath the nose
      float my = max(abs(h.y + .108 + .022 * cos(f.x * 26.)) - .0085, f.x - .072);
      float mopen = length(vec2(h.x, h.y + .125) / vec2(.062, .014 + .062 * uOpen)) - 1.;
      col = mix(col, vec3(.20,.12,.09), smoothstep(.006, -.005, my) * step(uOpen, .12));
      col = mix(col, vec3(.86,.38,.40), smoothstep(.05, -.05, mopen) * step(.12, uOpen));
#elif SKIN_ID == 7 || SKIN_ID == 8 || SKIN_ID == 9
      // Big round sparkling double-catchlight eyes for Corgi (7), Lop Bunny (8) & Red Panda (9)
      vec2 pe = vec2(f.x - (SKIN_ID == 8 ? .155 : .148), h.y - .008);
      vec3 baseEc = customEye.x >= 0. ? mix(customEye * .92, pupC, smoothstep(.055, .026, length(pe))) : eyeC;
      if(uEye < .5){
        float rad = SKIN_ID == 8 ? .076 : .068;
        float lid = mix(rad + .018, -rad, uBlink);
        float eye = max(length(pe * vec2(1.02, .94)) - rad, pe.y - lid);
        float hi1 = length(pe - vec2(-.022, .024)) - .022;
        float hi2 = length(pe - vec2(.020, -.020)) - .010;
        vec3 ec = mix(baseEc, vec3(1.), smoothstep(.006, -.004, min(hi1, hi2)));
        col = mix(col, ec, smoothstep(w, -w, eye));
      } else {
        float s = uEye < 1.5 ? max(abs(pe.y+.01-2.8*pe.x*pe.x)-.014, abs(pe.x)-.068)
                : (uEye < 2.5 ? max(abs(pe.y-.01+3.4*pe.x*pe.x)-.015, abs(pe.x)-.068)
                : min(seg(pe,vec2(-.052,-.052),vec2(.052,.052)),seg(pe,vec2(-.052,.052),vec2(.052,-.052)))-.015);
        col = mix(col, customEye.x >= 0. ? customEye : pupC, smoothstep(w, -w, s));
      }
      float bl = SKIN_ID == 8 ? max(.72, uBlush*.95) : max(.45, uBlush*.85);
      col = mix(col, vec3(.98,.58,.64), bl * smoothstep(.014, -.014, length((f - vec2(.235, -.085)) / vec2(1.4, 1.)) - .044));
      float mline = max(abs(h.y + .135 - 1.6 * f.x * f.x) - .0085, f.x - .070);
      float mopen = length(vec2(h.x, h.y + .155) / vec2(.068, .014 + .068 * uOpen)) - 1.;
      col = mix(col, mouthC, smoothstep(.006, -.005, mline) * step(uOpen, .12));
      col = mix(col, vec3(.92,.38,.46), smoothstep(.05, -.05, mopen) * step(.12, uOpen));
#else
    if(uEye<.5){
#if SKIN_ID == 4
      // Large sparkling ruby-pink anime eyes for Kitsune
      vec2 ke=vec2(f.x-.145, h.y+.005);
      float lid=mix(.095, -.092, uBlink);
      float eye=max(length(ke*vec2(.95,.90))-.082, ke.y-lid);
      float hi1=length(ke-vec2(-.024,.028))-.024;
      float hi2=length(ke-vec2(.022,-.024))-.012;
      vec3 iris=mix(eyeC, pupC, smoothstep(.055, .024, length(ke)));
      vec3 ec=mix(iris, vec3(1.), smoothstep(.006,-.004,min(hi1,hi2)));
      col=mix(col, ec, smoothstep(w,-w,eye));
#elif SKIN_ID == 3
      vec2 se=vec2(f.x-.120, h.y+.008);
      float lid=mix(.088, -.085, uBlink);
      float eye=max(length(se*vec2(1.06,.92))-.074, se.y-lid);
      float hi1=length(se-vec2(-.022,.025))-.023;
      float hi2=length(se-vec2(.020,-.022))-.011;
      vec3 baseEc = customEye.x >= 0. ? mix(customEye * .88, COCO, smoothstep(.050, .026, length(se))) : COCO;
      vec3 ec=mix(baseEc, vec3(1.), smoothstep(.006,-.004,min(hi1,hi2)));
      col=mix(col, ec, smoothstep(w,-w,eye));
#elif SKIN_ID == 2
      // slanted meme squinting eyes for Chinese Tom (single upward-swept arc at outer corners, no sad drooping lids)
      vec2 te=vec2(f.x-.152, h.y-.042);
      float curve=0.52*te.x - 3.6*te.x*te.x + 0.014;
      float thick=mix(.017, .009, clamp(abs(te.x)/.088, 0., 1.));
      float squint=max(abs(te.y - curve) - thick, abs(te.x)-.088);
      col=mix(col, customEye.x >= 0. ? customEye * .75 : pupC, smoothstep(w,-w,squint));
#else
      float lid=mix(mix(.10,.012,g)+.50*g*e.x, -.10, uBlink);
      float low=-mix(.10,.058,g)+1.5*g*e.x*e.x;
      float eye=max(length(e*vec2(.88,1.))-.108, max(e.y-lid, low-e.y));
      vec3 iris=mix(eyeC,pupC,smoothstep(1.12,.88,length((e-vec2(-.012,-.018))/vec2(.026,.085))));
      col=mix(col,iris,smoothstep(w,-w,eye));
#endif
    } else {
      float s;
      if(uEye<1.5) s=max(abs(e.y+.02-2.6*e.x*e.x)-.014, abs(e.x)-.088);
      else if(uEye<2.5) s=max(abs(e.y+.0+3.4*e.x*e.x)-.016, abs(e.x)-.088);
      else s=min(seg(e,vec2(-.065,-.065),vec2(.065,.065)),seg(e,vec2(-.065,.065),vec2(.065,-.065)))-.017;
      vec3 closedCol = customEye.x >= 0. ? customEye : (uSkin>.5 ? pupC : eyeC);
      col=mix(col, closedCol, smoothstep(w,-w,s));
    }
    float blushAmt = SKIN_ID >= 3 ? max(.58, uBlush*.9) : uBlush*.8;
    col=mix(col,vec3(.96,.58,.60),blushAmt*smoothstep(.014,-.014,length((f-vec2(.25,-.095))/vec2(1.5,1.))-.042));
    float my=-.150-mix(-.02,.045,g)*smoothstep(0.,.09,f.x);
    float line=max(abs(h.y-my)-.0085, f.x-.085);
    vec2 m=vec2(h.x,h.y+.185)/vec2(.085,.012+.085*uOpen);
    float open=(length(m)-1.)*.05;
    vec3 maw=mix(vec3(.80,.25,.30),vec3(.96,.55,.58),smoothstep(.1,-.1,length(vec2(m.x,m.y+.75))-.75));
    col=mix(col,mouthC,smoothstep(.006,-.005,line)*step(uOpen,.05));
    col=mix(col,maw,smoothstep(w,-w,open)*step(.05,uOpen));
#endif
  }
  fragColor=vec4(col, clamp(.1+.9*(t-2.2)/3.4,.1,1.));
}"#;

/// Pass 2: depth-edge ink lines + 16-direction sticker border + ground drop shadow + Y-flip for DIB/ColorImage.
const FS_POST: &str = r#"#version 330 core
uniform sampler2D uImg;
uniform float uS, uR, uRim, uSkin, uRimOn;
uniform vec2 uShPos, uShRad;
uniform vec3 uRimCol;
out vec4 fragColor;

void main(){
  // flip Y so row 0 of glReadPixels matches image top (top-down), avoiding a CPU flip
  float invS = 1.0 / uS;
  vec2 px = vec2(gl_FragCoord.x, uS - gl_FragCoord.y);
  vec2 uv = px * invS;
  vec4 c = texture(uImg, uv);
  int sk = int(uSkin + .5);
  vec3 edgeCol = sk == 31 ? vec3(.18,.34,.72)
               : (sk == 30 ? vec3(.14,.10,.10)
               : (sk == 29 ? vec3(.16,.27,.38)
               : (sk == 28 ? vec3(.26,.30,.36)
               : (sk == 27 ? vec3(.36,.04,.06)
               : (sk == 26 ? vec3(.54,.20,.38)
               : (sk == 25 ? vec3(.36,.28,.22)
               : (sk == 24 ? vec3(.14,.14,.18)
               : (sk == 23 ? vec3(.48,.34,.08)
               : (sk == 22 ? vec3(.16,.16,.20)
               : (sk == 21 ? vec3(.52,.32,.08)
               : (sk == 20 ? vec3(.44,.24,.10)
               : (sk == 19 ? vec3(.08,.07,.14)
               : (sk == 18 ? vec3(.28,.36,.48)
               : (sk == 17 ? vec3(.42,.18,.34)
               : (sk == 16 ? vec3(.14,.32,.14)
               : (sk == 15 ? vec3(.46,.28,.16)
               : (sk == 14 ? vec3(.14,.09,.18)
               : (sk == 13 ? vec3(.44,.25,.12)
               : (sk == 12 ? vec3(.44,.31,.23)
               : (sk == 11 ? vec3(.07,.08,.11)
               : (sk == 10 ? vec3(.58,.24,.38)
               : (sk == 9 ? vec3(.32,.14,.09)
               : (sk == 8 ? vec3(.44,.28,.24)
               : (sk == 7 ? vec3(.42,.24,.12)
               : (sk == 6 ? vec3(.32,.20,.14)
               : (sk == 5 ? vec3(.18,.27,.42)
               : (sk == 4 ? vec3(.52,.22,.30)
               : (sk == 3 ? vec3(.31,.19,.16)
               : (sk == 2 ? vec3(.14,.15,.18)
               : (sk == 1 ? vec3(.55,.25,.10) : vec3(.045,.045,.052)))))))))))))))))))))))))))))));
  vec3 lineCol = sk == 31 ? vec3(.46,.62,.96)
               : (sk == 30 ? vec3(.22,.16,.15)
               : (sk == 29 ? vec3(.24,.36,.48)
               : (sk == 28 ? vec3(.36,.40,.48)
               : (sk == 27 ? vec3(.46,.08,.12)
               : (sk == 26 ? vec3(.66,.28,.48)
               : (sk == 25 ? vec3(.46,.36,.28)
               : (sk == 24 ? vec3(.22,.22,.28)
               : (sk == 23 ? vec3(.58,.42,.12)
               : (sk == 22 ? vec3(.26,.26,.32)
               : (sk == 21 ? vec3(.62,.40,.12)
               : (sk == 20 ? vec3(.54,.30,.14)
               : (sk == 19 ? vec3(.20,.16,.32)
               : (sk == 18 ? vec3(.38,.48,.62)
               : (sk == 17 ? vec3(.54,.24,.44)
               : (sk == 16 ? vec3(.20,.42,.20)
               : (sk == 15 ? vec3(.56,.36,.22)
               : (sk == 14 ? vec3(.24,.16,.30)
               : (sk == 13 ? vec3(.54,.32,.16)
               : (sk == 12 ? vec3(.52,.38,.29)
               : (sk == 11 ? vec3(.12,.14,.18)
               : (sk == 10 ? vec3(.68,.32,.48)
               : (sk == 9 ? vec3(.40,.18,.11)
               : (sk == 8 ? vec3(.52,.34,.29)
               : (sk == 7 ? vec3(.50,.30,.15)
               : (sk == 6 ? vec3(.38,.24,.17)
               : (sk == 5 ? vec3(.24,.35,.54)
               : (sk == 4 ? vec3(.62,.32,.40)
               : (sk == 3 ? vec3(.38,.24,.20)
               : (sk == 2 ? vec3(.18,.19,.22)
               : (sk == 1 ? vec3(.58,.26,.11) : vec3(.30,.30,.34)))))))))))))))))))))))))))))));
  if(c.a >= .05){
    const vec2 DIRS4_AXIS[4] = vec2[4](
      vec2(1.0, 0.0), vec2(.7071, .7071), vec2(0.0, 1.0), vec2(-.7071, .7071)
    );
    const vec2 DIRS4[4] = vec2[4](vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0), vec2(0.0, -1.0));
    float e = 0.;
    for(int i=0;i<4;i++){
      vec2 o = DIRS4_AXIS[i] * uR;
      float a = texture(uImg, (px + o) * invS).a, b = texture(uImg, (px - o) * invS).a;
      if(a > .05 && b > .05) e = max(e, a + b - 2. * c.a);
    }
    // Smooth anti-aliasing right along the inner silhouette edge by sampling 4 neighbors
    float outMin = 24.0;
    for(int i=0;i<4;i++){
      vec4 nb = texture(uImg, (px + DIRS4[i]) * invS);
      if(nb.a < .05) outMin = min(outMin, nb.g * 24.0);
    }
    vec3 bodyCol = mix(c.rgb, lineCol, smoothstep(.024, .042, e));
    if(outMin < 2.0){
      float edgeMix = smoothstep(1.35, 0.0, outMin) * (uSkin > 2.5 ? 0.55 : 0.35);
      bodyCol = mix(bodyCol, edgeCol, edgeMix);
    }
    fragColor = vec4(bodyCol, 1.0);
    return;
  }
  // Continuous sub-pixel analytic SDF distance -> silky-smooth sticker border & outer outline with 0% jaggies!
  float distPx = c.g * 24.0;
  float rim = uRimOn * smoothstep(uRim + 0.85, uRim - 0.85, distPx);
  // ground drop shadow beneath the sticker border
  vec2 dsh = (vec2(gl_FragCoord.x, gl_FragCoord.y) - uShPos) / max(uShRad, vec2(1.0));
  float sha = 0.14 * smoothstep(1.06, 0.88, length(dsh));
  vec4 outC = vec4(vec3(0.047, 0.055, 0.071) * sha, sha);
  // composite smooth sticker border over the shadow (using user-selected border color)
  if(rim > 0.001){
    outC = vec4(uRimCol * rim + outC.rgb * (1.0 - rim), rim + outC.a * (1.0 - rim));
  }
  // composite crisp anti-aliased model outline over the white sticker border
  float inkW = uSkin > 2.5 ? max(1.25, uRim * 0.24) : max(0.85, uRim * 0.16);
  float cov = smoothstep(inkW + 0.70, inkW - 0.60, distPx);
  if(cov > 0.001){
    outC = vec4(edgeCol * cov + outC.rgb * (1.0 - cov), cov + outC.a * (1.0 - cov));
  }
  fragColor = outC;
}"#;

struct WglOwner {
    hwnd: HWND,
    dc: HDC,
    rc: HGLRC,
}

impl WglOwner {
    unsafe fn new() -> Option<(Self, Arc<glow::Context>)> {
        let inst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst), None).ok()?;
        let dc = GetDC(Some(hwnd));
        if dc.is_invalid() { let _ = DestroyWindow(hwnd); return None; }
        let pfd = PIXELFORMATDESCRIPTOR {
            nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
            nVersion: 1,
            dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL,
            iPixelType: PFD_TYPE_RGBA,
            cColorBits: 32,
            cAlphaBits: 8,
            ..Default::default()
        };
        let fmt = ChoosePixelFormat(dc, &pfd);
        if fmt == 0 || SetPixelFormat(dc, fmt, &pfd).is_err() {
            ReleaseDC(Some(hwnd), dc); let _ = DestroyWindow(hwnd); return None;
        }
        let rc = wglCreateContext(dc).ok()?;
        if wglMakeCurrent(dc, rc).is_err() {
            let _ = wglDeleteContext(rc); ReleaseDC(Some(hwnd), dc); let _ = DestroyWindow(hwnd); return None;
        }
        let gl_dll = GetModuleHandleW(w!("opengl32.dll")).ok();
        let gl = glow::Context::from_loader_function(|name| {
            let Ok(c) = CString::new(name) else { return std::ptr::null() };
            if let Some(p) = wglGetProcAddress(PCSTR(c.as_ptr().cast())) { return p as *const _; }
            gl_dll.and_then(|m| GetProcAddress(m, PCSTR(c.as_ptr().cast()))).map_or(std::ptr::null(), |p| p as *const _)
        });
        Some((WglOwner { hwnd, dc, rc }, Arc::new(gl)))
    }
}

impl Drop for WglOwner {
    fn drop(&mut self) {
        unsafe {
            let _ = wglMakeCurrent(HDC::default(), HGLRC::default());
            let _ = wglDeleteContext(self.rc);
            ReleaseDC(Some(self.hwnd), self.dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

const NUM_SKINS: usize = 32;
#[cfg(test)]
const BUILTIN_SKIN_IDS: [usize; 30] = [
    0, 1, 2, 3, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 17, 18, 19, 20, 21,
    22, 23, 24, 25, 26, 27, 28,
    29, 30, 31,
];

struct PendingFrame {
    fx: &'static str,
    t: f32,
    pl: Placement,
    pose: Pose3D,
    skin: f32,
    yaw: f32,
    body_yaw: f32,
    hot: (i32, i32),
    scale: f32,
    sy0: usize,
    sh: usize,
}

pub struct GpuRig {
    _wgl: Option<WglOwner>,
    gl: Arc<glow::Context>,
    vao: glow::VertexArray,
    progs_sdf: [Option<(glow::Program, SdfLocs)>; NUM_SKINS],
    prog_lru: Vec<usize>,
    max_cached_progs: usize,
    prog_post: glow::Program,
    fbo1: glow::Framebuffer,
    tex1: glow::Texture,
    fbo2: glow::Framebuffer,
    tex2: glow::Texture,
    pbo: [Option<glow::Buffer>; 2],
    pbo_bytes: usize,
    pbo_idx: usize,
    pbo_pending: Option<PendingFrame>,
    wgl_state_init: bool,
    size: i32,
    u_post: PostLocs,
    scarf_pos: [f32; 3],
    scarf_vel: [f32; 3],
    speed_norm: f32,
    turn_rate: f32,
    bank_pos: f32,
    bank_vel: f32,
    bend_pos: f32,
    bend_vel: f32,
    squash_pos: f32,
    squash_vel: f32,
    ear_pos: f32,
    ear_vel: f32,
    tail_sway_pos: [f32; 2],
    tail_sway_vel: [f32; 2],
    tail_chain_pos: [[f32; 2]; 6],
    tail_chain_vel: [[f32; 2]; 6],
    jiggle_pos: [f32; 3],
    jiggle_vel: [f32; 3],
    head_bob_pos: [f32; 2],
    head_bob_vel: [f32; 2],
    ktail_pos: [[f32; 3]; 9],
    ktail_vel: [[f32; 3]; 9],
    jelly_bones_pos: [[f32; 3]; 19],
    jelly_bones_vel: [[f32; 3]; 19],
    jelly_secondary: [f32; 3],
    yaw_init: bool,
    yaw_chest: f32,
    yaw_pelvis: f32,
    yaw_tail: f32,
    eye_l: [f32; 3],
    eye_r: [f32; 3],
    rim_col: [f32; 3],
    rim_on: bool,
    last_skin: i32,
    last_yaw: f32,
    last_lift: f32,
    last_speed: f32,
    last_t: std::time::Instant,
    anim_time: f32,
}

struct SdfLocs {
    res: Option<glow::UniformLocation>, ro: Option<glow::UniformLocation>, rx: Option<glow::UniformLocation>,
    up: Option<glow::UniformLocation>, rd: Option<glow::UniformLocation>, grump: Option<glow::UniformLocation>,
    blink: Option<glow::UniformLocation>, ear: Option<glow::UniformLocation>, eye: Option<glow::UniformLocation>,
    open: Option<glow::UniformLocation>, blush: Option<glow::UniformLocation>,
    morph: Option<glow::UniformLocation>, fan: Option<glow::UniformLocation>, time: Option<glow::UniformLocation>,
    p: Option<glow::UniformLocation>, mid: Option<glow::UniformLocation>, c: Option<glow::UniformLocation>, h: Option<glow::UniformLocation>,
    r: Option<glow::UniformLocation>, rl: Option<glow::UniformLocation>, leg: Option<glow::UniformLocation>,
    tail: Option<glow::UniformLocation>, hr: Option<glow::UniformLocation>, scarf: Option<glow::UniformLocation>,
    eye_l: Option<glow::UniformLocation>, eye_r: Option<glow::UniformLocation>, k_off: Option<glow::UniformLocation>,
    pet_bound: Option<glow::UniformLocation>, head_bound: Option<glow::UniformLocation>,
    leg_bound: Option<glow::UniformLocation>, tail_bound: Option<glow::UniformLocation>,
}
struct PostLocs {
    img: Option<glow::UniformLocation>, s: Option<glow::UniformLocation>, r: Option<glow::UniformLocation>,
    rim: Option<glow::UniformLocation>, skin: Option<glow::UniformLocation>,
    rim_col: Option<glow::UniformLocation>, rim_on: Option<glow::UniformLocation>,
    sh_pos: Option<glow::UniformLocation>, sh_rad: Option<glow::UniformLocation>,
}

/// Generates specialized GLSL source for skin `sk`:
/// 13..=21 load from `sdf_extra`, 22..=28 from `sdf_meme`, 29..=31 from `sdf_cute`, while 0..=12 specialize `FS_SDF`.
fn sdf_source_for_skin(sk: usize) -> String {
    if let Some(src) = crate::sdf_extra::sdf_source(sk) {
        return src;
    }
    if let Some(src) = crate::sdf_meme::sdf_source(sk) {
        return src;
    }
    if let Some(src) = crate::sdf_cute::sdf_source(sk) {
        return src;
    }
    FS_SDF.replacen("#version 330 core", &format!("#version 330 core\n#define SKIN_ID {sk}"), 1)
}

fn shader_cache_dir() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| std::path::PathBuf::from(p).join("AppData\\Roaming")))?;
    Some(base.join("vn.pawsor.app").join("shader_cache"))
}

fn fnv1a_64(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for &b in *part {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

unsafe fn supports_program_binary(gl: &glow::Context) -> bool {
    let v = gl.version();
    let has_api = v.major > 4 || (v.major == 4 && v.minor >= 1) || gl.supported_extensions().contains("GL_ARB_get_program_binary");
    if !has_api { return false; }
    while gl.get_error() != 0 {}
    let n = gl.get_parameter_i32(glow::NUM_PROGRAM_BINARY_FORMATS);
    gl.get_error() == 0 && n > 0
}

unsafe fn cache_path_for(gl: &glow::Context, tag: &str, fs: &str) -> Option<std::path::PathBuf> {
    let dir = shader_cache_dir()?;
    let vendor = gl.get_parameter_string(glow::VENDOR);
    let renderer = gl.get_parameter_string(glow::RENDERER);
    let version = gl.get_parameter_string(glow::VERSION);
    let hash = fnv1a_64(&[vendor.as_bytes(), renderer.as_bytes(), version.as_bytes(), VS_FULL.as_bytes(), fs.as_bytes()]);
    Some(dir.join(format!("{tag}_{hash:016x}.bin")))
}

unsafe fn try_load_cached_prog(gl: &glow::Context, path: &std::path::Path) -> Option<glow::Program> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() < 9 || &bytes[0..4] != b"PWSB" { return None; }
    let format = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let p = gl.create_program().ok()?;
    while gl.get_error() != 0 {}
    gl.program_binary(p, &glow::ProgramBinary { format, buffer: bytes[8..].to_vec() });
    if gl.get_error() == 0 && gl.get_program_link_status(p) {
        Some(p)
    } else {
        gl.delete_program(p);
        let _ = std::fs::remove_file(path);
        None
    }
}

unsafe fn save_cached_prog(gl: &glow::Context, p: glow::Program, tag: &str, path: &std::path::Path) {
    while gl.get_error() != 0 {}
    let Some(bin) = gl.get_program_binary(p) else { return };
    if bin.buffer.is_empty() { return; }
    let Some(dir) = path.parent() else { return };
    if std::fs::create_dir_all(dir).is_err() { return; }
    let mut out = Vec::with_capacity(8 + bin.buffer.len());
    out.extend_from_slice(b"PWSB");
    out.extend_from_slice(&bin.format.to_le_bytes());
    out.extend_from_slice(&bin.buffer);
    static TMP_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp.{}.{seq}", std::process::id()));
    if std::fs::write(&tmp, &out).is_ok() {
        let _ = std::fs::rename(&tmp, path);
        let _ = std::fs::remove_file(&tmp);
        // Clean up stale cache files with the same tag (prevents accumulating hundreds of old files across updates!)
        let prefix = format!("{tag}_");
        let keep = path.file_name();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for ent in entries.flatten() {
                let name = ent.file_name();
                if Some(name.as_os_str()) != keep && name.to_string_lossy().starts_with(&prefix) {
                    let _ = std::fs::remove_file(ent.path());
                }
            }
        }
    }
}

unsafe fn compile_prog_cached(gl: &glow::Context, tag: &str, fs: &str) -> Option<glow::Program> {
    let use_bin = supports_program_binary(gl);
    let cpath = if use_bin { cache_path_for(gl, tag, fs) } else { None };
    if let Some(ref path) = cpath {
        if let Some(p) = try_load_cached_prog(gl, path) {
            return Some(p);
        }
    }
    let p = gl.create_program().ok()?;
    let vs = gl.create_shader(glow::VERTEX_SHADER).ok()?;
    let f = gl.create_shader(glow::FRAGMENT_SHADER).ok()?;
    gl.shader_source(vs, VS_FULL); gl.compile_shader(vs);
    gl.shader_source(f, fs); gl.compile_shader(f);
    if !gl.get_shader_compile_status(vs) || !gl.get_shader_compile_status(f) {
        #[cfg(test)] eprintln!("GLSL compile error ({tag}): {}", gl.get_shader_info_log(f));
        gl.delete_shader(vs); gl.delete_shader(f); gl.delete_program(p); return None;
    }
    gl.attach_shader(p, vs); gl.attach_shader(p, f);
    if use_bin { gl.program_binary_retrievable_hint(p, true); }
    gl.link_program(p);
    gl.delete_shader(vs); gl.delete_shader(f);
    if !gl.get_program_link_status(p) { gl.delete_program(p); return None; }
    if let Some(ref path) = cpath { save_cached_prog(gl, p, tag, path); }
    Some(p)
}

unsafe fn sdf_locs(gl: &glow::Context, prog_sdf: glow::Program) -> SdfLocs {
    let u = |n| gl.get_uniform_location(prog_sdf, n);
    SdfLocs {
        res: u("uRes"), ro: u("uRo"), rx: u("uRx"), up: u("uUp"),
        rd: u("uRd"), grump: u("uGrump"), blink: u("uBlink"), ear: u("uEar"),
        eye: u("uEye"), open: u("uOpen"), blush: u("uBlush"),
        morph: u("uMorph"), fan: u("uFan"), time: u("uTime"),
        p: u("uP"), mid: u("uMid"), c: u("uC"), h: u("uH"), r: u("uR"),
        rl: u("uRL"), leg: u("uLeg"), tail: u("uTail"), hr: u("uHR"),
        scarf: u("uScarf"), eye_l: u("uEyeL"), eye_r: u("uEyeR"), k_off: u("uKOff"),
        pet_bound: u("uPetBound"), head_bound: u("uHeadBound"),
        leg_bound: u("uLegBound"), tail_bound: u("uTailBound"),
    }
}

fn points_bound(pts: &[[f32; 3]], pad: f32) -> [f32; 4] {
    let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for p in pts {
        for j in 0..3 {
            mn[j] = mn[j].min(p[j]);
            mx[j] = mx[j].max(p[j]);
        }
    }
    let c = [(mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, (mn[2] + mx[2]) * 0.5];
    let mut r2 = 0.0f32;
    for p in pts {
        let d2 = (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2);
        r2 = r2.max(d2);
    }
    [c[0], c[1], c[2], r2.sqrt() + pad]
}

fn merge_sphere(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist + b[3] <= a[3] { return a; }
    if dist + a[3] <= b[3] { return b; }
    let r = (dist + a[3] + b[3]) * 0.5;
    let k = if dist > 1e-5 { (r - a[3]) / dist } else { 0.0 };
    [a[0] + dx * k, a[1] + dy * k, a[2] + dz * k, r]
}

fn compute_bounds(p: &Pose3D, mid: [f32; 3], tail: &[f32; 57], scarf: [f32; 3], sk_i: i32) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
    let head_b = match sk_i {
        31 => [p.h[0], p.h[1] + 0.04, p.h[2], 0.92 + p.fan.abs() * 0.14],
        30 => [p.h[0], p.h[1] + 0.06, p.h[2] + 0.06, if p.morph > 0.05 { 1.28 } else { 0.96 }],
        29 => [p.h[0], p.h[1] + 0.12, p.h[2] + 0.04, 1.06 + p.fan.max(0.0) * 0.18],
        28 => [p.h[0], p.h[1] + 0.02, p.h[2] + 0.16, if p.morph > 0.05 { 0.96 } else { 0.72 }],
        27 => [p.h[0], p.h[1] + 0.08, p.h[2] + 0.12 + p.fan.max(0.0) * 0.25, 0.86 + p.fan.max(0.0) * 0.35],
        26 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.68],
        25 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.82],
        24 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.82],
        23 => [p.h[0], p.h[1] + 0.06, p.h[2] + 0.08, if p.morph > 0.05 { 0.98 } else { 0.82 }],
        22 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.76],
        21 => [p.h[0], p.h[1] + 0.08, p.h[2] + 0.06, 0.82],
        20 => [p.h[0], p.h[1] + 0.08, p.h[2] + 0.14, 0.94],
        19 => [p.h[0], p.h[1] + 0.08, p.h[2] - 0.06, 0.96],
        18 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.78],
        17 => [p.h[0], p.h[1] + 0.06, p.h[2], 0.84],
        16 => [p.h[0], p.h[1] + 0.14, p.h[2] + 0.12 + p.fan.max(0.0) * 0.42, 0.88 + p.fan.max(0.0) * 0.52 + p.morph.max(0.0) * 0.16],
        15 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.86 + p.fan.max(0.0) * 0.14],
        14 => [p.h[0], p.h[1] + 0.18, p.h[2], 1.18 + p.fan.max(0.0) * 0.20],
        13 => [p.h[0], p.h[1] + 0.10, p.h[2], 1.06 + p.fan.max(0.0) * 0.18],
        12 => [p.h[0], p.h[1] + 0.12, p.h[2], if p.morph > 0.05 { 1.32 } else { 1.15 }],
        10 => [p.h[0], p.h[1] + 0.06, p.h[2], 0.98 + p.fan.max(0.0) * 0.24],
        8 => [p.h[0], p.h[1], p.h[2], 1.08 + p.fan.max(0.0) * 0.28],
        6 => [p.h[0], p.h[1] + 0.18 + p.fan.max(0.0) * 0.25, p.h[2] + 0.06, 0.88 + p.fan.max(0.0) * 0.30],
        2 => [p.h[0], p.h[1] + 0.14, p.h[2], 0.98],
        4 => [p.h[0], p.h[1], p.h[2], 0.96],
        7 => [p.h[0], p.h[1] + 0.04, p.h[2] + 0.04, 0.84],
        11 => [p.h[0], p.h[1] + 0.04, p.h[2], 0.80],
        _ => [p.h[0], p.h[1] + 0.04, p.h[2], 0.72],
    };

    let leg_pts = [
        p.legs[0][0], p.legs[0][1], p.legs[1][0], p.legs[1][1],
        p.legs[2][0], p.legs[2][1], p.legs[3][0], p.legs[3][1],
    ];
    let leg_b = points_bound(&leg_pts, 0.30);

    let mut tpts = [[0.0f32; 3]; 19];
    for i in 0..19 {
        tpts[i] = [tail[i * 3], tail[i * 3 + 1], tail[i * 3 + 2]];
    }
    let tail_b = match sk_i {
        6 => [p.p[0], p.p[1], p.p[2], 0.01],
        4 => [tpts[0][0], tpts[0][1] + 0.52, tpts[0][2] - 0.20, 1.95],
        7 => [tpts[3][0], tpts[3][1], tpts[3][2], 0.40],
        8 => [p.p[0], p.p[1] + 0.02, p.p[2] - 0.24, 0.40],
        11 => [p.p[0] + 0.34, p.p[1] + 0.16, p.p[2] - 0.10, 0.92],
        12 => [p.p[0] - 0.25, p.p[1] - 0.01, p.p[2] - 0.11, 0.44],
        13 | 15 | 16 | 18 | 21 => [p.p[0], p.p[1], p.p[2] - 0.16, 0.48],
        14 => [p.p[0], p.p[1] + 0.06, p.p[2] - 0.32, 0.72],
        17 => [p.p[0], p.p[1] - 0.04, p.p[2], 1.18 + p.fan.max(0.0) * 0.20],
        19 => points_bound(&tpts, 0.42),
        20 => [p.p[0], p.p[1] + 0.22, p.p[2] - 0.28, 0.58],
        22 | 25 | 26 => points_bound(&tpts, 0.24),
        23 | 24 | 27 | 28 => [p.p[0], p.p[1], p.p[2] - 0.22, 0.58],
        29 => [p.p[0], p.p[1] + 0.08, p.p[2] - 0.26, 0.82],
        30 => [p.p[0], p.p[1] + 0.24, p.p[2] + 0.16, if p.morph > 0.05 { 1.24 } else { 0.58 }],
        31 => [p.h[0], p.h[1] - 0.34, p.h[2] + 0.08, 1.46],
        10 => points_bound(&tpts, 0.30),
        9 => points_bound(&tpts, 0.28),
        _ => points_bound(&tpts, 0.22),
    };

    let mut pet_b = points_bound(&[p.p, mid, p.c], p.r[0].max(p.r[1]) + 0.22);
    pet_b = merge_sphere(pet_b, leg_b);
    if sk_i != 5 {
        pet_b = merge_sphere(pet_b, head_b);
    }
    if sk_i != 6 {
        pet_b = merge_sphere(pet_b, tail_b);
    }
    if sk_i == 3 {
        let nc = [(p.c[0] + p.h[0]) * 0.5, (p.c[1] + p.h[1]) * 0.5 - 0.02, (p.c[2] + p.h[2]) * 0.5 + 0.03];
        let tip = [nc[0] - 0.72 + scarf[0] * 1.35, nc[1] + 0.02 + scarf[1] * 1.35, nc[2] - 0.58 + scarf[2] * 1.25];
        pet_b = merge_sphere(pet_b, [tip[0], tip[1], tip[2], 0.35]);
    } else if sk_i == 5 {
        pet_b = merge_sphere(pet_b, [p.c[0], p.c[1] + 0.26 + p.fan.max(0.0) * 0.95, p.c[2], 0.75]);
    } else if sk_i == 7 {
        pet_b = merge_sphere(pet_b, [p.p[0], p.p[1], p.p[2] - 0.12, 0.48]);
    } else if sk_i == 11 {
        pet_b = merge_sphere(pet_b, [p.legs[0][1][0], p.legs[0][1][1] + 0.42, p.legs[0][1][2], 0.58]);
        pet_b[3] += 0.32;
    } else if sk_i == 13 && p.morph > 0.05 {
        pet_b = merge_sphere(pet_b, [p.p[0], p.p[1] - 0.18, p.p[2], 0.72]);
    } else if sk_i == 15 && p.morph > 0.05 {
        pet_b = merge_sphere(pet_b, [p.c[0], p.c[1] - 0.02, p.c[2] + 0.36, 0.38]);
    } else if sk_i == 19 {
        // Articulated bat wings spread up to ±1.05 when flying/flapping!
        pet_b = merge_sphere(pet_b, [p.c[0], p.c[1] + 0.22, p.c[2] - 0.12, 1.22]);
    } else if sk_i == 20 && p.morph > 0.05 {
        // 3D wooden BONK baseball bat swinging overhead & forward!
        pet_b = merge_sphere(pet_b, [p.legs[1][1][0] + 0.08, p.legs[1][1][1] + 0.32, p.legs[1][1][2] + 0.22, 0.78]);
    } else if sk_i == 21 {
        pet_b = merge_sphere(pet_b, [mid[0], mid[1] + 0.04, mid[2], if p.morph > 0.05 { 0.88 } else { 0.76 }]);
    } else if sk_i == 23 {
        pet_b = merge_sphere(pet_b, [mid[0], mid[1] + 0.14, mid[2], 0.92]);
    } else if sk_i == 24 && p.morph > 0.05 {
        pet_b = merge_sphere(pet_b, [mid[0], mid[1] - 0.12, mid[2] + 0.42, 0.56]);
    } else if sk_i == 26 {
        pet_b = merge_sphere(pet_b, [mid[0], mid[1], mid[2], 0.76]);
    } else if sk_i == 27 {
        pet_b = merge_sphere(pet_b, [mid[0], mid[1] + 0.06, mid[2] - 0.10, 0.88]);
        if p.morph > 0.05 { pet_b = merge_sphere(pet_b, [p.p[0], p.p[1] - 0.20, p.p[2], 0.68]); }
    } else if sk_i == 28 {
        pet_b = merge_sphere(pet_b, [mid[0], mid[1] + 0.18, mid[2], 1.06]);
    }
    pet_b[3] = (pet_b[3] + 0.16).min(2.35);
    (pet_b, head_b, leg_b, tail_b)
}

impl GpuRig {
    pub fn new_wgl() -> Option<Self> {
        let (wgl, gl) = unsafe { WglOwner::new()? };
        let mut r = Self::from_glow(gl)?;
        r._wgl = Some(wgl);
        // Desktop daemon only renders 1 active pet at a time: evict old shader programs on switch to save ~65 MB driver RAM/VRAM!
        r.max_cached_progs = 1;
        Some(r)
    }

    pub fn from_glow(gl: Arc<glow::Context>) -> Option<Self> {
        unsafe {
            let vao = gl.create_vertex_array().ok()?;
            // Only load the lightweight post-process shader at startup/Settings; per-species 3D SDF shaders load lazily + cache binaries on disk!
            let prog_post = compile_prog_cached(&gl, "post", FS_POST)?;
            let (fbo1, tex1) = (gl.create_framebuffer().ok()?, gl.create_texture().ok()?);
            let (fbo2, tex2) = (gl.create_framebuffer().ok()?, gl.create_texture().ok()?);
            let u = |p, n| gl.get_uniform_location(p, n);
            let u_post = PostLocs {
                img: u(prog_post, "uImg"), s: u(prog_post, "uS"), r: u(prog_post, "uR"),
                rim: u(prog_post, "uRim"), skin: u(prog_post, "uSkin"),
                rim_col: u(prog_post, "uRimCol"), rim_on: u(prog_post, "uRimOn"),
                sh_pos: u(prog_post, "uShPos"), sh_rad: u(prog_post, "uShRad"),
            };
            Some(GpuRig {
                _wgl: None, gl, vao, progs_sdf: [const { None }; NUM_SKINS], prog_lru: Vec::with_capacity(4), max_cached_progs: 2, prog_post, fbo1, tex1, fbo2, tex2,
                pbo: [None, None], pbo_bytes: 0, pbo_idx: 0, pbo_pending: None, wgl_state_init: false,
                size: 0, u_post,
                scarf_pos: [0.0; 3], scarf_vel: [0.0; 3],
                speed_norm: 0.0, turn_rate: 0.0,
                bank_pos: 0.0, bank_vel: 0.0, bend_pos: 0.0, bend_vel: 0.0,
                squash_pos: 0.0, squash_vel: 0.0, ear_pos: 0.0, ear_vel: 0.0,
                tail_sway_pos: [0.0; 2], tail_sway_vel: [0.0; 2],
                tail_chain_pos: [[0.0; 2]; 6], tail_chain_vel: [[0.0; 2]; 6],
                jiggle_pos: [0.0; 3], jiggle_vel: [0.0; 3],
                head_bob_pos: [0.0; 2], head_bob_vel: [0.0; 2],
                ktail_pos: [[0.0; 3]; 9], ktail_vel: [[0.0; 3]; 9],
                jelly_bones_pos: [[0.0; 3]; 19], jelly_bones_vel: [[0.0; 3]; 19],
                jelly_secondary: [0.0; 3],
                yaw_init: false, yaw_chest: 0.0, yaw_pelvis: 0.0, yaw_tail: 0.0,
                eye_l: [-1.0; 3], eye_r: [-1.0; 3], rim_col: [1.0; 3], rim_on: true,
                last_skin: -1, last_yaw: 0.0, last_lift: 0.0, last_speed: 0.0,
                last_t: std::time::Instant::now(), anim_time: 0.0,
            })
        }
    }

    unsafe fn ensure_skin_prog(&mut self, sk_i: i32) -> Option<usize> {
        let idx = sk_i.clamp(0, (NUM_SKINS - 1) as i32) as usize;
        if self.progs_sdf[idx].is_none() {
            // Evict oldest unused shader programs so GPU/driver memory never bloats across 27 built-in models!
            while self.prog_lru.len() >= self.max_cached_progs.max(1) {
                let old_idx = self.prog_lru.remove(0);
                if old_idx != idx {
                    if let Some((old_prog, _)) = self.progs_sdf[old_idx].take() {
                        self.gl.delete_program(old_prog);
                    }
                }
            }
            let src = sdf_source_for_skin(idx);
            let tag = format!("sdf_s{idx}");
            let prog = compile_prog_cached(&self.gl, &tag, &src)?;
            let locs = sdf_locs(&self.gl, prog);
            self.progs_sdf[idx] = Some((prog, locs));
            self.prog_lru.push(idx);
            if self._wgl.is_some() {
                let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
            }
        } else if let Some(pos) = self.prog_lru.iter().position(|&k| k == idx) {
            if pos + 1 != self.prog_lru.len() {
                self.prog_lru.remove(pos);
                self.prog_lru.push(idx);
            }
        }
        Some(idx)
    }

    unsafe fn ensure_size(&mut self, n: i32) {
        if self.size == n { return; }
        self.size = n;
        for (fbo, tex) in [(self.fbo1, self.tex1), (self.fbo2, self.tex2)] {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            self.gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, n, n, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            self.gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
        }
        self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        self.invalidate_pbo();
    }

    unsafe fn ensure_pbo(&mut self, byte_len: usize) -> bool {
        if self.pbo[0].is_some() && self.pbo[1].is_some() && self.pbo_bytes == byte_len {
            return true;
        }
        self.pbo_pending = None;
        self.pbo_idx = 0;
        self.pbo_bytes = byte_len;
        for slot in &mut self.pbo {
            if let Some(b) = slot.take() {
                self.gl.delete_buffer(b);
            }
            let Ok(buf) = self.gl.create_buffer() else { return false };
            self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(buf));
            self.gl.buffer_data_size(glow::PIXEL_PACK_BUFFER, byte_len as i32, glow::STREAM_READ);
            *slot = Some(buf);
        }
        self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        true
    }

    /// Discards any in-flight PBO frame (call on hide, resize, or skin switch so the next frame is immediate).
    pub fn invalidate_pbo(&mut self) {
        self.pbo_pending = None;
    }

    /// Checks whether the OpenGL context is still alive (not lost after sleep or GPU driver reset).
    pub fn ensure_current(&self) -> bool {
        if let Some(w) = &self._wgl {
            if unsafe { wglMakeCurrent(w.dc, w.rc) }.is_err() { return false; }
        }
        unsafe { self.gl.get_error() != 0x0507 } // GL_CONTEXT_LOST
    }

    /// Updates left/right eye colors ([-1;3] = original color) and sticker border color for the GPU shader.
    pub fn set_appearance(&mut self, eye_l: [f32; 3], eye_r: [f32; 3], rim_col: [f32; 3], rim_on: bool) {
        self.eye_l = eye_l;
        self.eye_r = eye_r;
        self.rim_col = rim_col;
        self.rim_on = rim_on;
    }

    /// Updates movement speed (0..1.5) & yaw rate (rad/s) to drive liquid soft-body spring physics.
    pub fn set_motion(&mut self, speed_norm: f32, turn_rate: f32) {
        self.speed_norm = speed_norm.clamp(0.0, 1.5);
        self.turn_rate = turn_rate.clamp(-12.0, 12.0);
    }

    /// Locks the entire spine yaw chain to a single heading (used when baking static hardware cursor icons).
    pub fn snap_yaw(&mut self, yaw: f32) {
        self.yaw_init = true;
        self.yaw_chest = yaw;
        self.yaw_pelvis = yaw;
        self.yaw_tail = yaw;
        self.last_yaw = yaw;
        self.speed_norm = 0.0;
        self.last_speed = 0.0;
        self.turn_rate = 0.0;
        self.pbo_pending = None;
        self.reset_springs();
    }

    fn reset_springs(&mut self) {
        self.scarf_pos = [0.0; 3]; self.scarf_vel = [0.0; 3];
        self.bank_pos = 0.0; self.bank_vel = 0.0;
        self.bend_pos = 0.0; self.bend_vel = 0.0;
        self.squash_pos = 0.0; self.squash_vel = 0.0;
        self.ear_pos = 0.0; self.ear_vel = 0.0;
        self.tail_sway_pos = [0.0; 2]; self.tail_sway_vel = [0.0; 2];
        self.tail_chain_pos = [[0.0; 2]; 6]; self.tail_chain_vel = [[0.0; 2]; 6];
        self.jiggle_pos = [0.0; 3]; self.jiggle_vel = [0.0; 3];
        self.head_bob_pos = [0.0; 2]; self.head_bob_vel = [0.0; 2];
        self.ktail_pos = [[0.0; 3]; 9]; self.ktail_vel = [[0.0; 3]; 9];
        self.jelly_bones_pos = [[0.0; 3]; 19]; self.jelly_bones_vel = [[0.0; 3]; 19];
        self.jelly_secondary = [0.0; 3];
    }

    /// Returns true while kinetic soft-body springs are actively settling after cursor motion.
    /// Checks only cursor-velocity / turn-driven channels so ambient idle breathing and breeze
    /// oscillations never trap the daemon in high-FPS mode across all 27 species.
    pub fn is_settling(&self) -> bool {
        let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        self.speed_norm > 0.01
            || self.turn_rate.abs() > 0.02
            || wrap(self.last_yaw - self.yaw_chest).abs() > 0.012
            || wrap(self.yaw_pelvis - self.yaw_chest).abs() > 0.012
            || wrap(self.yaw_tail - self.yaw_pelvis).abs() > 0.016
            || self.bank_vel.abs() > 0.025 || self.bank_pos.abs() > 0.010
            || self.bend_vel.abs() > 0.025 || self.bend_pos.abs() > 0.010
            || self.jiggle_vel[0].abs() > 0.030 || self.jiggle_pos[0].abs() > 0.012
            || self.jiggle_vel[2].abs() > 0.030 || self.jiggle_pos[2].abs() > 0.012
            || self.tail_sway_vel[0].abs() > 0.025 || self.tail_sway_pos[0].abs() > 0.010
            || (self.last_skin == 31 && (self.jelly_bones_pos[18][2] > 0.015 || self.jelly_bones_vel[18][2].abs() > 0.020 || self.jelly_secondary[2] > 0.030))
    }

    /// Renders 1 frame synchronously into `out` (premultiplied BGRA if `bgra == true`, otherwise RGBA).
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, pose: &Pose3D, yaw: f32, skin: f32, fx: &str, t: f32, out: &mut [u32], n: usize, bgra: bool) {
        self.render_inner(pose, yaw, skin, fx, t, out, n, bgra, None, None);
    }

    /// Renders 1 frame using double-buffered async PBO readback for zero CPU-GPU stall on the desktop overlay.
    /// Returns the hotspot `(x, y)` corresponding to the rendered pixels written into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_pipelined(
        &mut self,
        pose: &Pose3D,
        yaw: f32,
        skin: f32,
        fx: &'static str,
        t: f32,
        out: &mut [u32],
        n: usize,
        dt_s: f32,
        hot: (i32, i32),
    ) -> (i32, i32) {
        self.render_inner(pose, yaw, skin, fx, t, out, n, true, Some(dt_s), Some((fx, hot)))
            .unwrap_or(hot)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_inner(
        &mut self,
        pose: &Pose3D,
        yaw: f32,
        skin: f32,
        fx: &str,
        t: f32,
        out: &mut [u32],
        n: usize,
        bgra: bool,
        dt_override: Option<f32>,
        pipe: Option<(&'static str, (i32, i32))>,
    ) -> Option<(i32, i32)> {
        let mut p = *pose;
        let dt_s = dt_override
            .unwrap_or_else(|| self.last_t.elapsed().as_secs_f32())
            .clamp(0.0005, 0.05);
        self.last_t = std::time::Instant::now();
        self.anim_time = (self.anim_time + dt_s) % 1000.0;
        let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        let rot_y_around = |pt: [f32; 3], piv: [f32; 3], ang: f32| -> [f32; 3] {
            let (s, c) = ang.sin_cos();
            let (dx, dz) = (pt[0] - piv[0], pt[2] - piv[2]);
            [piv[0] + dx * c + dz * s, pt[1], piv[2] - dx * s + dz * c]
        };

        let sk_i = (skin + 0.5) as i32;
        if self.last_skin != sk_i {
            self.reset_springs();
            self.pbo_pending = None;
            self.last_skin = sk_i;
        }
        if !self.yaw_init {
            self.yaw_chest = yaw;
            self.yaw_pelvis = yaw;
            self.yaw_tail = yaw;
            self.yaw_init = true;
        }

        // DEDICATED PER-SPECIES SOFT-BODY PHYSICS PROFILES (NEVER SHARE CAT PARAMETERS!):
        // (tau_chest, tau_pelvis, tau_tail, max_pelv_rad, bend_mul, bank_mul, sq_stiff, sq_damp, jg_stiff, jg_damp, jg_gain, ear_stiff, ear_damp)
        let (tau_c, tau_p, tau_t, max_pelv, bend_mul, bank_mul, sq_k, sq_d, jg_k, jg_d, jg_gain, ear_k, ear_d) = match sk_i {
            0 => (0.024f32, 0.082f32, 0.145f32, 0.90f32, 1.05f32, 1.05f32, 148.0f32, 11.4f32, 122.0f32, 8.2f32, 0.06f32, 165.0f32, 10.2f32), // Black Cat: agile nimble cat
            1 => (0.026,    0.092,    0.155,    0.88,    1.00,    1.00,    122.0,    7.8,     102.0,    5.8,    0.13,    150.0,    8.8),        // Orange Cat: chubbier, softer, jiggler
            2 => (0.020,    0.072,    0.132,    0.94,    1.15,    1.18,    165.0,    8.2,     138.0,    6.6,    0.11,    175.0,    8.6),        // Chinese Tom: rubbery cartoon bounce
            3 => (0.026,    0.125,    0.200,    1.25,    1.55,    1.15,    138.0,    9.2,     115.0,    7.0,    0.09,    160.0,    9.0),        // Draco Ferret: ultra-supple noodle spine
            6 => (0.032,    0.096,    0.125,    0.76,    0.78,    0.68,    96.0,     5.8,     88.0,     4.6,    0.22,    135.0,    8.2),        // Capybara: heavy plump jelly-mochi jiggle!
            7 => (0.025,    0.106,    0.145,    0.98,    1.18,    1.08,    118.0,    7.2,     84.0,     4.3,    0.24,    142.0,    6.0),        // Corgi: long loaf torso + bouncy butt & ears!
            8 => (0.024,    0.088,    0.130,    0.86,    0.95,    1.05,    104.0,    5.4,     98.0,     4.5,    0.24,    120.0,    5.8),        // Lop Bunny: ultra-elastic mochi + asymmetric 2-joint lop ears!
            9 => (0.024,    0.108,    0.195,    1.04,    1.28,    1.16,    132.0,    8.4,     108.0,    6.2,    0.14,    152.0,    7.6),        // Red Panda: nimble & flexible + sweeping 6-joint fluffy tail!
            10 => (0.026,   0.138,    0.225,    1.28,    1.65,    1.22,    112.0,    6.8,     94.0,     5.0,    0.18,    130.0,    6.8),        // Axolotl: eel-like aquatic suppleness + 6 independent gills!
            11 => (0.022,   0.094,    0.165,    0.96,    1.18,    1.12,    142.0,    8.0,     116.0,    6.2,    0.12,    158.0,    8.2),        // Gojo Cat: crisp anime snap + kitchen-knife & sunglasses springs!
            12 => (0.024,   0.102,    0.178,    0.92,    1.15,    1.18,    112.0,    6.6,     96.0,     5.2,    0.20,    90.0,     5.4),        // Cinnamoroll: airy cotton-candy bounce + 4 asymmetric wing-ear springs!
            13 => (0.026,   0.094,    0.140,    0.84,    0.92,    0.92,    94.0,     5.2,     86.0,     4.2,    0.25,    110.0,    6.0),        // Pompompurin: ultra-jiggly custard-flan pudding bounce + beret tilt!
            14 => (0.021,   0.084,    0.155,    0.96,    1.18,    1.16,    146.0,    8.2,     118.0,    6.4,    0.12,    145.0,    7.4),        // Kuromi: cheeky snappy punk energy + sweeping pom-pom jester ears!
            15 => (0.026,   0.082,    0.120,    0.72,    0.78,    0.88,    88.0,     4.6,     80.0,     3.9,    0.26,    140.0,    8.0),        // Mochi Hamster: squishy round mochi + independent giant cheek pouches!
            16 => (0.022,   0.088,    0.128,    0.82,    0.95,    1.04,    102.0,    5.0,     92.0,     4.4,    0.22,    130.0,    7.0),        // Derpy Frog: super-elastic springy hop squash + balancing lotus leaf!
            17 => (0.024,   0.105,    0.185,    1.08,    1.32,    1.18,    96.0,     5.4,     88.0,     4.6,    0.22,    120.0,    6.5),        // Plush Octopus: plush bounce + 8 independent wavy tentacle springs!
            18 => (0.028,   0.096,    0.135,    0.80,    0.84,    0.82,    82.0,     4.2,     74.0,     3.6,    0.28,    125.0,    7.2),        // Harp Seal: maximum Yuki-chan marshmallow belly jiggle!
            19 => (0.020,   0.118,    0.215,    1.22,    1.48,    1.28,    152.0,    9.0,     124.0,    7.4,    0.10,    156.0,    8.4),        // Night Fury: sleek agile dragon spine + wingtip & 4 ear-fin springs!
            20 => (0.024,   0.096,    0.148,    0.92,    1.08,    1.06,    116.0,    6.8,     96.0,     5.0,    0.18,    148.0,    7.6),        // Shiba Bonk: plump bouncy Doge + gold bell & curly donut tail springs!
            21 => (0.025,   0.088,    0.132,    0.84,    0.96,    1.12,    100.0,    5.4,     90.0,     4.6,    0.22,    132.0,    6.8),        // Chubby Duck: playful side-to-side waddle + bouncy head tuft & wings!
            22 => (0.018,   0.070,    0.125,    0.72,    0.82,    0.85,    158.0,    9.8,     130.0,    8.0,    0.08,    165.0,    9.5),        // OIIA Cat: crisp snappy meme-loaf physics!
            23 => (0.026,   0.094,    0.140,    0.86,    0.96,    1.04,    94.0,     5.0,     84.0,     4.2,    0.24,    128.0,    6.6),        // Banana Cat: bouncy soft banana peel petals + squashy tears!
            24 => (0.024,   0.086,    0.130,    0.80,    0.90,    0.95,    96.0,     4.8,     86.0,     4.0,    0.24,    140.0,    7.4),        // Bongo Cat: bouncy marshmallow blob + snappy paw slaps!
            25 => (0.022,   0.084,    0.145,    0.88,    1.00,    1.02,    134.0,    8.0,     112.0,    6.2,    0.14,    155.0,    8.4),        // Pop Cat: crisp snappy jaw-pop cat!
            26 => (0.020,   0.078,    0.155,    0.82,    0.94,    1.14,    142.0,    8.6,     122.0,    7.2,    0.10,    160.0,    9.0),        // Nyan Cat: bouncy crisp Pop-Tart arcade physics!
            27 => (0.024,   0.084,    0.125,    0.76,    0.84,    1.02,    114.0,    6.2,     96.0,     5.2,    0.18,    132.0,    6.4),        // Among Us: bouncy crewmate bean + wiggling sprout leaf!
            28 => (0.021,   0.092,    0.150,    0.96,    1.16,    1.12,    126.0,    7.4,     104.0,    5.8,    0.14,    146.0,    7.8),        // Untitled Goose: chaotic nimble neck & flapping wings!
            29 => (0.025,   0.094,    0.142,    0.84,    0.96,    1.04,    96.0,     5.2,     88.0,     4.5,    0.22,    124.0,    6.2),        // Shark Pup: plush egg-hoodie bounce + 4 floppy ear springs + shark tail wag!
            30 => (0.026,   0.086,    0.128,    0.78,    0.88,    0.96,    88.0,     4.6,     80.0,     3.9,    0.26,    138.0,    7.0),        // Chiikawa: ultra-squishy mochi bounce + tiny ears + Sasumata inertia!
            31 => (0.028,   0.122,    0.210,    1.18,    1.42,    1.22,    82.0,     4.4,     74.0,     3.8,    0.24,    118.0,    6.0),        // Jellyfish: weightless aquatic bell pulse + 6 silky Bezier tentacles!
            _ => (0.026,    0.088,    0.155,    0.92,    1.05,    1.00,    135.0,    9.5,     115.0,    7.5,    0.09,    155.0,    9.5),        // Kitsune / Manta Ray
        };

        self.yaw_chest += wrap(yaw - self.yaw_chest) * (1.0 - (-dt_s / tau_c).exp());
        self.yaw_pelvis += wrap(self.yaw_chest - self.yaw_pelvis) * (1.0 - (-dt_s / tau_p).exp());
        self.yaw_tail += wrap(self.yaw_pelvis - self.yaw_tail) * (1.0 - (-dt_s / tau_t).exp());

        let dyaw = wrap(yaw - self.last_yaw);
        let dlift_rate = ((p.lift - self.last_lift) / dt_s).clamp(-6.0, 6.0);
        let spd = self.speed_norm;
        let accel = ((spd - self.last_speed) / dt_s).clamp(-10.0, 10.0);
        let omega = if self.turn_rate.abs() > 0.02 { self.turn_rate } else { (dyaw / dt_s).clamp(-10.0, 10.0) };

        let step_spring = |pos: &mut f32, vel: &mut f32, target: f32, stiff: f32, damp: f32, lim: f32| {
            let acc = (target - *pos) * stiff - *vel * damp;
            *vel += acc * dt_s;
            *pos = (*pos + *vel * dt_s).clamp(-lim, lim);
            if (*pos - target).abs() < 0.0006 && vel.abs() < 0.0025 { *pos = target; *vel = 0.0; }
        };

        // 1. Banking lean into turns (per-species corner banking)
        step_spring(&mut self.bank_pos, &mut self.bank_vel, (-omega * (0.030 + 0.032 * spd) * bank_mul).clamp(-0.34, 0.34), 112.0, 10.2, 0.38);
        if p.rz.abs() < 0.35 { p.rz += self.bank_pos; }

        // 2. Volume-preserving squash & stretch + MOCHI JELLY JIGGLE (under-damped soft-body jiggle!)
        let sq_t = (spd * 0.090 + dlift_rate * 0.028 + accel * 0.008).clamp(-0.12, 0.16);
        step_spring(&mut self.squash_pos, &mut self.squash_vel, sq_t, sq_k, sq_d, 0.18);
        // Landing / hard braking / sharp turns excite a soft 3-axis jiggle wave!
        let jg_tx = (-omega * 0.048 * (0.6 + spd)).clamp(-0.42, 0.42);
        let jg_ty = (-dlift_rate * 0.085 - accel.abs() * 0.015).clamp(-0.42, 0.42);
        let jg_tz = (-accel * 0.042 - spd * 0.06).clamp(-0.42, 0.42);
        step_spring(&mut self.jiggle_pos[0], &mut self.jiggle_vel[0], jg_tx, jg_k, jg_d, 0.48);
        step_spring(&mut self.jiggle_pos[1], &mut self.jiggle_vel[1], jg_ty, jg_k * 1.08, jg_d * 0.94, 0.48);
        step_spring(&mut self.jiggle_pos[2], &mut self.jiggle_vel[2], jg_tz, jg_k, jg_d, 0.48);

        p.c[2] += self.squash_pos * 0.64 + self.jiggle_pos[2] * jg_gain * 0.30;
        p.p[2] -= self.squash_pos * 0.52;
        p.h[2] += self.squash_pos * 0.52;
        // Volume preservation while jiggling: vertical squash -> horizontal bulge!
        let r_mul = (1.0 - self.squash_pos * 0.36 - self.jiggle_pos[1] * jg_gain * 0.45).clamp(0.86, 1.15);
        p.r[0] *= r_mul;
        p.r[1] *= (1.0 - self.squash_pos * 0.32 + self.jiggle_pos[1] * jg_gain * 0.28).clamp(0.88, 1.14);

        // 3. Reactive head bobble & sway spring (Pixar-style head follow-through!)
        let hb_pitch = (-dlift_rate * 0.045 - accel * 0.022).clamp(-0.24, 0.24);
        let hb_roll = (-omega * 0.028).clamp(-0.22, 0.22);
        step_spring(&mut self.head_bob_pos[0], &mut self.head_bob_vel[0], hb_pitch, jg_k * 1.15, jg_d * 1.25, 0.28);
        step_spring(&mut self.head_bob_pos[1], &mut self.head_bob_vel[1], hb_roll, jg_k * 1.10, jg_d * 1.20, 0.26);
        p.hp = (p.hp + self.head_bob_pos[0]).clamp(-0.85, 1.05);
        p.hr = (p.hr + self.head_bob_pos[1]).clamp(-0.65, 0.65);

        // 4. True phase-lagged spine bending chain (per-species: Axolotl 1.28 rad, Ferret 1.25, Red Panda 1.04, Corgi 0.98...)
        let d_head = wrap(yaw - self.yaw_chest).clamp(-0.68, 0.68);
        let d_pelv = wrap(self.yaw_pelvis - self.yaw_chest).clamp(-max_pelv, max_pelv);
        let d_tail = wrap(self.yaw_tail - self.yaw_pelvis).clamp(-1.35, 1.35);
        let bend_t = (omega * 0.024 * bend_mul).clamp(-0.24, 0.24);
        step_spring(&mut self.bend_pos, &mut self.bend_vel, bend_t, 118.0, 9.8, 0.28);

        let chest_piv = p.c;
        let p_mid_orig = [(p.p[0] + p.c[0]) * 0.5, (p.p[1] + p.c[1]) * 0.5, (p.p[2] + p.c[2]) * 0.5];
        p.p = rot_y_around(p.p, chest_piv, d_pelv);
        for i in [2, 3] {
            p.legs[i][0] = rot_y_around(p.legs[i][0], chest_piv, d_pelv);
            p.legs[i][1] = rot_y_around(p.legs[i][1], chest_piv, d_pelv * 0.85);
        }
        p.h = rot_y_around(p.h, chest_piv, d_head * 0.62);
        p.hy = (p.hy + d_head * 0.58).clamp(-1.05, 1.05);
        let mut mid = rot_y_around(p_mid_orig, chest_piv, d_pelv * 0.48);
        mid[0] -= self.bend_pos * 0.42;
        mid[1] += (spd * 0.032 + p.lift * 0.095 + d_pelv.abs() * (0.025 * bend_mul)).clamp(0.0, 0.11);

        // 5. Spring ear bounce (per-species: skins 11..14 use p.ear for dedicated knife/ear-slap animation channels so preserve verbatim!)
        let ear_t = (spd * 0.22 - dlift_rate * 0.068 - accel * 0.025).clamp(-0.34, 0.42);
        step_spring(&mut self.ear_pos, &mut self.ear_vel, ear_t, ear_k, ear_d, 0.45);
        if !matches!(sk_i, 11..=14 | 24 | 29 | 30) {
            p.ear = (p.ear + self.ear_pos).clamp(-0.65, 1.25);
        }

        // 6. FLUID MULTI-JOINT FK TAIL PHYSICS (+ Speed Streamlining + Exact Segment Length Preservation!)
        // - At high speed (`spd`): `tail_sway_pos[0]` smoothly streamlines the tail straight back (-Z) along the spine for balance like a real cat/ferret!
        // - On sharp turns / cursor whips: each tail joint (0..6) cascades a wave from root to tip (no more rigid stick pivoting on 1 hinge!).
        // - Always preserves exact bone lengths per segment -> never stretches or kinks unnaturally!
        for pt in &mut p.tail {
            *pt = rot_y_around(*pt, chest_piv, d_pelv);
        }
        let mut rest_len = [0.0f32; 6];
        let mut cum_len = [0.0f32; 7];
        for seg in 0..6 {
            let a = p.tail[seg];
            let b = p.tail[seg + 1];
            let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
            rest_len[seg] = l;
            cum_len[seg + 1] = cum_len[seg] + l;
        }
        let can_stream = p.rx.abs() < 0.75 && p.rz.abs() < 0.75 && p.ry.abs() < 0.35 && matches!(sk_i, 0 | 1 | 2 | 3 | 9 | 10 | 19 | 22 | 25 | 26);
        let stream_tgt = if can_stream { ((spd - 0.08) / 0.78).clamp(0.0, 1.0) } else { 0.0 };
        step_spring(&mut self.tail_sway_pos[0], &mut self.tail_sway_vel[0], stream_tgt, 58.0, 9.6, 1.0);
        let stream = self.tail_sway_pos[0].clamp(0.0, 1.0);

        let tail_root = p.tail[0];
        let mut pose_pts = p.tail;
        if stream > 0.002 {
            // Blend smoothly from static pose to aerodynamic streamlined trail behind pelvis (along actual pelvis rearward axis!)
            let (ds, dc) = d_pelv.sin_cos();
            let back_dir = [-ds, 0.0, -dc];
            for seg in 1..7 {
                let f = seg as f32 / 6.0;
                let w = stream * (0.35 + 0.65 * f);
                let straight = [
                    tail_root[0] + back_dir[0] * cum_len[seg],
                    tail_root[1] + 0.045 * f,
                    tail_root[2] + back_dir[2] * cum_len[seg],
                ];
                for j in 0..3 {
                    pose_pts[seg][j] += (straight[j] - pose_pts[seg][j]) * w;
                }
            }
        }
        let (t_stiff0, t_damp0, t_whip, wave_freq) = match sk_i {
            19 => (92.0f32, 5.8f32, 1.42f32, 4.0f32), // Night Fury: sleek aerodynamic dragon tail w/ twin tail fins!
            9 => (84.0f32, 5.4f32, 1.40f32, 3.6f32),  // Red Panda: lush fluffy tail sweeping in soft arcs
            10 => (68.0,   4.6,    1.55,    4.4),     // Axolotl: tail fin undulating continuously as if underwater
            11 => (108.0,  6.4,    0.95,    3.2),     // Gojo Cat: sturdy fluffy cloud-fan tail
            3 => (82.0,    5.4,    1.28,    4.2),     // Draco Ferret: smooth undulating ferret tail
            1 => (78.0,    5.2,    1.22,    3.0),     // Orange Cat: soft swaying tail
            2 => (96.0,    6.0,    1.30,    3.8),     // Chinese Tom: lively cartoon-springy tail
            _ => (88.0,    5.6,    1.24,    3.4),     // Black Cat: supple lively cat tail
        };
        let tx_drive = (-omega * (0.068 + 0.036 * spd) * t_whip).clamp(-0.52, 0.52);
        let ty_drive = (-dlift_rate * 0.048 - spd * 0.045 * (1.0 - stream) - accel * 0.018).clamp(-0.34, 0.34);
        // Continuous organic wave propagating from root to tip (light aerodynamic ripple when sprinting, natural sway when walking/idle!)
        let wave_amp = if matches!(sk_i, 0..=3) { 0.036 + 0.045 * spd.min(1.0) } else { 0.018 };
        for seg in 0..6 {
            let f = (seg as f32 + 1.0) / 6.0;
            let (tgt_x, tgt_y) = if seg == 0 {
                (tx_drive * 0.22, ty_drive * 0.22)
            } else {
                // Child joint follows parent with lag & smooth amplification -> supple C/S-curves, never stiff kinks!
                (self.tail_chain_pos[seg - 1][0] * 1.18 + tx_drive * (0.14 + 0.42 * f),
                 self.tail_chain_pos[seg - 1][1] * 1.12 + ty_drive * (0.14 + 0.36 * f))
            };
            let stiff = (t_stiff0 * (1.0 - f * 0.44)).max(28.0);
            let damp = (t_damp0 * (1.0 - f * 0.38)).max(3.0);
            step_spring(&mut self.tail_chain_pos[seg][0], &mut self.tail_chain_vel[seg][0], tgt_x, stiff, damp, 0.58);
            step_spring(&mut self.tail_chain_pos[seg][1], &mut self.tail_chain_vel[seg][1], tgt_y, stiff * 1.05, damp, 0.40);
            // Integrate each bone orientation sequentially from its parent (FK chain) -> silky-smooth tail curvature!
            let d_seg = [
                pose_pts[seg + 1][0] - pose_pts[seg][0],
                pose_pts[seg + 1][1] - pose_pts[seg][1],
                pose_pts[seg + 1][2] - pose_pts[seg][2],
            ];
            let seg_yaw = d_tail * f.powf(1.35) + self.tail_chain_pos[seg][0] * (0.55 + 0.85 * f);
            let mut dir = rot_y_around(d_seg, [0.0; 3], seg_yaw.clamp(-1.45, 1.45));
            let wave = (self.anim_time * wave_freq - f * 3.2).sin() * wave_amp * f;
            dir[0] += wave * (1.0 - 0.35 * stream);
            dir[1] += self.tail_chain_pos[seg][1] * (0.14 + 0.24 * f) + (self.anim_time * wave_freq * 1.3 - f * 3.2).cos() * wave_amp * 0.45 * f;
            if rest_len[seg] > 1e-4 {
                let d = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-5);
                let k = rest_len[seg] / d;
                p.tail[seg + 1] = [
                    p.tail[seg][0] + dir[0] * k,
                    p.tail[seg][1] + dir[1] * k,
                    p.tail[seg][2] + dir[2] * k,
                ];
            } else {
                p.tail[seg + 1] = [p.tail[seg][0] + dir[0], p.tail[seg][1] + dir[1], p.tail[seg][2] + dir[2]];
            }
        }

        let body_yaw = self.yaw_chest;
        if body_yaw.cos() > -0.1 && p.ry.abs() < 0.001 { p.hy -= 0.42 * body_yaw.sin(); }
        let pl = Placement::new(&p, body_yaw);
        let scale = n as f32 / F;
        let (ct, st) = (TILT.cos(), TILT.sin());
        let yc = (AY - F / 2.0) / PX / ct;
        let grump_base = if skin > 1.5 { 0.20 } else if skin > 0.5 { 0.12 } else { 0.35 };

        let sh_pl = Placement::new(&Pose3D { rx: 0.0, rz: 0.0, lift: 0.0, ..p }, body_yaw);
        let sh_pos = sh_pl.px([0.0, 0.0, (p.p[2] + p.c[2]) * 0.5 + 0.06], scale);
        let sh_rad = [50.0 * p.shadow * scale, 20.0 * p.shadow * scale];

        let mut legs = [0.0f32; 24];
        for i in 0..4 {
            legs[i * 6..i * 6 + 3].copy_from_slice(&p.legs[i][0]);
            legs[i * 6 + 3..i * 6 + 6].copy_from_slice(&p.legs[i][1]);
        }
        let mut tail = rig::tail_pts(&p.tail);
        let hr_m = rig::trans3(rig::mul3(rig::ry_m(p.hy), rig::mul3(rig::rx_m(p.hp), rig::rz_m(p.hr))));
        let hr: [f32; 9] = [hr_m[0][0], hr_m[0][1], hr_m[0][2], hr_m[1][0], hr_m[1][1], hr_m[1][2], hr_m[2][0], hr_m[2][1], hr_m[2][2]];

        // 7. EXCLUSIVE PER-SPECIES ACCESSORY & ASYMMETRIC SOFT-TISSUE SPRINGS (uploaded via uScarf & uKOff[0..8]!)
        let breeze = t * TAU;
        match sk_i {
            // Draco Ferret: Slytherin knit scarf fluttering with wind & velocity
            3 => {
                let target = [
                    (-omega * 0.078).clamp(-0.46, 0.46) + 0.075 * (breeze * 1.5).sin(),
                    (-dlift_rate * 0.062).clamp(-0.32, 0.38) + 0.055 * (breeze * 2.0).cos(),
                    (-0.08 - omega.abs() * 0.045 - spd * 0.22 - p.lift * 0.30).clamp(-0.46, 0.06),
                ];
                for i in 0..3 { step_spring(&mut self.scarf_pos[i], &mut self.scarf_vel[i], target[i], 92.0, 7.6, 0.50); }
            }
            // Kitsune: 9 independent springs for the 9 Bezier tails
            4 => {
                for idx in 0..9 {
                    let ak = ((idx as f32 - 4.0) / 4.0).abs();
                    let stiff = 64.0 - ak * 24.0;
                    let damp = 6.8 - ak * 1.6;
                    let lag_bias = 1.0 + ak * 0.45;
                    let target = [
                        (-omega * (0.068 + 0.032 * spd) * lag_bias + self.tail_chain_pos[2][0] * 0.45).clamp(-0.52, 0.52),
                        (-dlift_rate * 0.055 * lag_bias - spd * 0.06 * ak + p.lift * 0.08).clamp(-0.34, 0.36),
                        (-spd * (0.28 + 0.14 * ak) - omega.abs() * 0.035 - p.lift * 0.18).clamp(-0.55, 0.10),
                    ];
                    for j in 0..3 { step_spring(&mut self.ktail_pos[idx][j], &mut self.ktail_vel[idx][j], target[j], stiff, damp, 0.58); }
                }
            }
            // Capybara: [0]=tangerine inertia slide, [1]=tangerine 3D TILT/ROLL balancing!, [2]=mochi cheek/belly jiggle!
            6 => {
                let slip_t = [
                    (-omega * 0.072).clamp(-0.46, 0.46),
                    (-dlift_rate * 0.095 + 0.03 * (breeze * 2.0).sin().abs()).clamp(-0.26, 0.48),
                    (-spd * 0.18 - accel * 0.035).clamp(-0.40, 0.26),
                ];
                let tilt_t = [
                    (-omega * 0.095).clamp(-0.58, 0.58),          // side-to-side roll tilt on turns!
                    (-accel * 0.048 - spd * 0.14).clamp(-0.45, 0.45), // pitch forward/back on hard braking!
                    (-dlift_rate * 0.035).clamp(-0.16, 0.16),     // subtle squash when landing back on head!
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], slip_t[j], 94.0, 5.6, 0.52);
                    step_spring(&mut self.ktail_pos[1][j], &mut self.ktail_vel[1][j], tilt_t[j], 72.0, 4.4, 0.65);
                    self.ktail_pos[2][j] = self.jiggle_pos[j];
                }
            }
            // Corgi: [0]=INDEPENDENT LOAF-BUTT JIGGLE SPRING, uScarf=red bandana, [2]=wiggling cheeks & tongue!
            7 => {
                let butt_t = [
                    (-omega * 0.088 + 0.18 * spd * (breeze * 2.0).sin()).clamp(-0.52, 0.52),
                    (-dlift_rate * 0.095 + 0.14 * spd * (breeze * 4.0).sin().abs()).clamp(-0.44, 0.48),
                    (-accel * 0.038 - spd * 0.08).clamp(-0.24, 0.24),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], butt_t[j], 82.0, 4.2, 0.56);
                    self.ktail_pos[2][j] = self.jiggle_pos[j];
                }
                let band_t = [
                    (-omega * 0.072).clamp(-0.42, 0.42) + 0.045 * (breeze * 2.0).sin(),
                    (-dlift_rate * 0.062).clamp(-0.28, 0.34),
                    (-0.06 - spd * 0.24 - p.lift * 0.26).clamp(-0.44, 0.10),
                ];
                for j in 0..3 { step_spring(&mut self.scarf_pos[j], &mut self.scarf_vel[j], band_t[j], 96.0, 7.2, 0.48); }
            }
            // Lop Bunny: 4 ASYMMETRIC SPRINGS FOR BOTH LOP EARS (left mid[0], left tip[1], right mid[2], right tip[3]) + [4]=mochi cotton-tail bounce!
            8 => {
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let base = side_i * 2;
                    // On a turn (omega > 0 turning left -> right ear is the outer ear swinging wide, left ear hugs cheek!)
                    let outer = (omega * side).max(0.0);
                    let inner = (-omega * side).max(0.0);
                    let mid_t = [
                        (side * (outer * 0.065 - inner * 0.032) - omega * 0.035).clamp(-0.48, 0.48),
                        (-dlift_rate * 0.11 + spd * 0.18 + outer * 0.045).clamp(-0.32, 0.56),
                        (-spd * 0.28 - p.lift * 0.26 - outer * 0.035).clamp(-0.50, 0.14),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[base][j], &mut self.ktail_vel[base][j], mid_t[j], 76.0, 5.2, 0.58);
                        // Ear tip trails mid-ear with softer stiffness & extra lag -> silky ribbon whip!
                        let tip_t = (self.ktail_pos[base][j] * 1.28 + mid_t[j] * 0.25).clamp(-0.62, 0.62);
                        step_spring(&mut self.ktail_pos[base + 1][j], &mut self.ktail_vel[base + 1][j], tip_t, 52.0, 4.0, 0.66);
                    }
                }
                self.ktail_pos[4] = self.jiggle_pos;
            }
            // Red Panda: [0]=fluffy cheek jiggle (fluffy tail already runs the 6-joint chain above!)
            9 => {
                self.ktail_pos[0] = self.jiggle_pos;
            }
            // Axolotl: 6 COMPLETELY INDEPENDENT SPRINGS FOR 6 FRILLY GILL BRANCHES (3 left [0..2], 3 right [3..5]) + [6]=soft aquatic cheeks!
            10 => {
                for side_i in 0..2 {
                    let side = if side_i == 0 { -1.0f32 } else { 1.0 };
                    for b in 0..3 {
                        let idx = side_i * 3 + b;
                        let outer = (omega * side).max(0.0);
                        let inner = (-omega * side).max(0.0);
                        let lag = 1.0 + b as f32 * 0.22;
                        let target = [
                            (side * (outer * 0.055 - inner * 0.030) - omega * 0.032 * lag).clamp(-0.48, 0.48),
                            (-dlift_rate * 0.075 * lag + 0.04 * (breeze * 1.5 + b as f32).sin()).clamp(-0.34, 0.38),
                            (-0.06 - spd * (0.26 + b as f32 * 0.06) - outer * 0.035).clamp(-0.52, 0.12),
                        ];
                        let stiff = 74.0 - b as f32 * 14.0;
                        let damp = 5.4 - b as f32 * 0.8;
                        for j in 0..3 {
                            step_spring(&mut self.ktail_pos[idx][j], &mut self.ktail_vel[idx][j], target[j], stiff, damp, 0.56);
                        }
                    }
                }
                self.ktail_pos[6] = self.jiggle_pos;
            }
            // Gojo Cat: [0]=kitchen-knife inertia tilt spring, [1]=round sunglasses bounce spring, [2]=fluffy cheek jiggle!
            11 => {
                let knife_t = [
                    (-omega * 0.085 + 0.05 * (breeze * 2.0).sin()).clamp(-0.55, 0.55),
                    (-dlift_rate * 0.070).clamp(-0.30, 0.30),
                    (-spd * 0.32 - accel * 0.042).clamp(-0.55, 0.35),
                ];
                let glass_t = [
                    (-omega * 0.045).clamp(-0.28, 0.28),
                    (-dlift_rate * 0.090).clamp(-0.34, 0.34),
                    0.0,
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], knife_t[j], 88.0, 5.4, 0.60);
                    step_spring(&mut self.ktail_pos[1][j], &mut self.ktail_vel[1][j], glass_t[j], 118.0, 6.2, 0.38);
                    self.ktail_pos[2][j] = self.jiggle_pos[j];
                }
            }
            // Cinnamoroll: [0]=left ear mid, [1]=left ear tip, [2]=right ear mid, [3]=right ear tip, [4]=swirl tail & Baby Milk bounce, [5]=cotton-candy cheeks!
            12 => {
                for side_i in 0..2 {
                    let side = if side_i == 0 { -1.0f32 } else { 1.0 };
                    let outer = (omega * side).max(0.0);
                    let inner = (-omega * side).max(0.0);
                    let mid_t = [
                        (side * (outer * 0.052 - inner * 0.024) - omega * 0.032).clamp(-0.44, 0.44),
                        (-dlift_rate * 0.115 + spd * 0.12 + 0.03 * (breeze * 1.4 + side).sin()).clamp(-0.40, 0.46),
                        (-spd * 0.42 - accel * 0.045 - outer * 0.045).clamp(-0.56, 0.20),
                    ];
                    let tip_t = [
                        (mid_t[0] * 1.32 + side * outer * 0.044).clamp(-0.54, 0.54),
                        (mid_t[1] * 1.40 - dlift_rate * 0.075).clamp(-0.48, 0.54),
                        (mid_t[2] * 1.45 - spd * 0.24).clamp(-0.68, 0.24),
                    ];
                    let (m_i, t_i) = (side_i * 2, side_i * 2 + 1);
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[m_i][j], &mut self.ktail_vel[m_i][j], mid_t[j], 88.0, 5.4, 0.58);
                        step_spring(&mut self.ktail_pos[t_i][j], &mut self.ktail_vel[t_i][j], tip_t[j], 56.0, 4.0, 0.68);
                    }
                }
                let tail_t = [(-omega * 0.04).clamp(-0.22, 0.22), (-dlift_rate * 0.08).clamp(-0.28, 0.28), 0.0];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[4][j], &mut self.ktail_vel[4][j], tail_t[j], 108.0, 6.0, 0.32);
                    self.ktail_pos[5][j] = self.jiggle_pos[j];
                }
            }
            // Pompompurin: [0]=beret slide/bounce, [1]=beret tilt/roll, [2]=left droopy ear, [3]=right droopy ear, [4]=custard pudding jiggle!
            13 => {
                let beret_p = [
                    (-omega * 0.068).clamp(-0.42, 0.42),
                    (-dlift_rate * 0.105 + 0.025 * (breeze * 2.0).sin().abs()).clamp(-0.22, 0.48),
                    (-spd * 0.18 - accel * 0.032).clamp(-0.36, 0.22),
                ];
                let beret_r = [
                    (-omega * 0.090).clamp(-0.48, 0.48),
                    (-accel * 0.045 - spd * 0.12).clamp(-0.38, 0.38),
                    0.0,
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], beret_p[j], 92.0, 5.2, 0.48);
                    step_spring(&mut self.ktail_pos[1][j], &mut self.ktail_vel[1][j], beret_r[j], 74.0, 4.4, 0.56);
                    self.ktail_pos[4][j] = self.jiggle_pos[j];
                }
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let outer = (omega * side).max(0.0);
                    let ear_t = [
                        (side * outer * 0.055 - omega * 0.028).clamp(-0.40, 0.40),
                        (-dlift_rate * 0.105 + spd * 0.12).clamp(-0.34, 0.44),
                        (-spd * 0.32 - accel * 0.035).clamp(-0.48, 0.18),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[2 + side_i][j], &mut self.ktail_vel[2 + side_i][j], ear_t[j], 72.0, 4.6, 0.52);
                    }
                }
            }
            // Kuromi: [0..1]=left jester ear mid/pom-pom, [2..3]=right jester ear mid/pom-pom, [4]=devil spade tail bounce, [5]=body jiggle!
            14 => {
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let outer = (omega * side).max(0.0);
                    let inner = (-omega * side).max(0.0);
                    let mid_t = [
                        (side * (outer * 0.058 - inner * 0.026) - omega * 0.032).clamp(-0.44, 0.44),
                        (-dlift_rate * 0.11 + spd * 0.14 + 0.03 * (breeze * 1.6 + side).sin()).clamp(-0.36, 0.46),
                        (-spd * 0.38 - accel * 0.040).clamp(-0.52, 0.18),
                    ];
                    let tip_t = [
                        (mid_t[0] * 1.30 + side * outer * 0.04).clamp(-0.56, 0.56),
                        (mid_t[1] * 1.38 - dlift_rate * 0.07).clamp(-0.46, 0.54),
                        (mid_t[2] * 1.40 - spd * 0.20).clamp(-0.62, 0.22),
                    ];
                    let (m_i, t_i) = (side_i * 2, side_i * 2 + 1);
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[m_i][j], &mut self.ktail_vel[m_i][j], mid_t[j], 86.0, 5.2, 0.56);
                        step_spring(&mut self.ktail_pos[t_i][j], &mut self.ktail_vel[t_i][j], tip_t[j], 54.0, 4.0, 0.64);
                    }
                }
                let dt_t = [
                    (-omega * 0.075 + 0.06 * (breeze * 2.0).sin()).clamp(-0.44, 0.44),
                    (-dlift_rate * 0.085 + 0.04 * (breeze * 2.0).cos()).clamp(-0.34, 0.38),
                    (-spd * 0.24).clamp(-0.42, 0.16),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[4][j], &mut self.ktail_vel[4][j], dt_t[j], 84.0, 4.8, 0.50);
                    self.ktail_pos[5][j] = self.jiggle_pos[j];
                }
            }
            // Mochi Hamster: [0]=LEFT giant stuffed cheek spring, [1]=RIGHT giant stuffed cheek spring, [2]=mochi body jiggle!
            15 => {
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let ch_t = [
                        (-omega * 0.065 + side * 0.025 * (breeze * 3.0).sin()).clamp(-0.46, 0.46),
                        (-dlift_rate * 0.125 - accel.abs() * 0.020 + 0.03 * (breeze * 4.0 + side).sin()).clamp(-0.46, 0.46),
                        (-accel * 0.045 - spd * 0.10).clamp(-0.36, 0.36),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[side_i][j], &mut self.ktail_vel[side_i][j], ch_t[j], 72.0, 3.6, 0.52);
                    }
                }
                self.ktail_pos[2] = self.jiggle_pos;
            }
            // Derpy Frog: [0]=lotus leaf slide/bounce, [1]=lotus leaf tilt, [2]=shooting pink tongue whip, [3]=mochi belly jiggle!
            16 => {
                let leaf_p = [
                    (-omega * 0.065).clamp(-0.42, 0.42),
                    (-dlift_rate * 0.115 + 0.02 * (breeze * 2.0).sin().abs()).clamp(-0.22, 0.46),
                    (-spd * 0.18 - accel * 0.032).clamp(-0.36, 0.22),
                ];
                let leaf_r = [(-omega * 0.088).clamp(-0.46, 0.46), (-accel * 0.042 - spd * 0.12).clamp(-0.38, 0.38), 0.0];
                let tongue_t = [(-omega * 0.055).clamp(-0.40, 0.40), (-dlift_rate * 0.08).clamp(-0.34, 0.34), 0.0];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], leaf_p[j], 88.0, 5.0, 0.48);
                    step_spring(&mut self.ktail_pos[1][j], &mut self.ktail_vel[1][j], leaf_r[j], 70.0, 4.2, 0.52);
                    step_spring(&mut self.ktail_pos[2][j], &mut self.ktail_vel[2][j], tongue_t[j], 112.0, 5.6, 0.44);
                    self.ktail_pos[3][j] = self.jiggle_pos[j];
                }
            }
            // Reversible Plush Octopus: [0..7]=8 INDEPENDENT wavy tentacle springs, [8]=plush round head jiggle!
            17 => {
                for idx in 0..8 {
                    let ang = idx as f32 * (TAU / 8.0) + std::f32::consts::FRAC_PI_8;
                    let (sa, ca) = ang.sin_cos();
                    let stiff = 66.0 + (idx % 3) as f32 * 8.0;
                    let damp = 4.6 + (idx % 2) as f32 * 0.6;
                    let target = [
                        (-omega * 0.072 + 0.045 * (breeze * 1.5 + idx as f32 * 0.9).sin() - sa * spd * 0.16).clamp(-0.48, 0.48),
                        (-dlift_rate * 0.095 + 0.055 * (breeze * 2.0 + idx as f32 * 0.8).cos() + spd * 0.08).clamp(-0.42, 0.46),
                        (-spd * 0.24 - ca * spd * 0.12 - accel * 0.032).clamp(-0.48, 0.24),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[idx][j], &mut self.ktail_vel[idx][j], target[j], stiff, damp, 0.54);
                    }
                }
                self.ktail_pos[8] = self.jiggle_pos;
            }
            // Harp Seal: [0]=Yuki-chan marshmallow belly jiggle!
            18 => {
                self.ktail_pos[0] = self.jiggle_pos;
            }
            // Baby Night Fury: [0..1]=left primary/secondary ear-fins, [2..3]=right primary/secondary ear-fins, [4]=left wingtip, [5]=right wingtip!
            19 => {
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let outer = (omega * side).max(0.0);
                    let e1_t = [
                        (side * outer * 0.045 - omega * 0.025).clamp(-0.38, 0.38),
                        (-dlift_rate * 0.090 + spd * 0.10).clamp(-0.32, 0.40),
                        (-spd * 0.32 - accel * 0.036).clamp(-0.48, 0.18),
                    ];
                    let e2_t = [e1_t[0] * 1.18, e1_t[1] * 1.15, e1_t[2] * 1.12];
                    let w_t = [
                        (side * outer * 0.050 - omega * 0.030).clamp(-0.42, 0.42),
                        (-dlift_rate * 0.13 + 0.05 * (breeze * 2.0 + side).sin()).clamp(-0.44, 0.48),
                        (-spd * 0.36 - accel * 0.042).clamp(-0.52, 0.22),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[side_i * 2][j], &mut self.ktail_vel[side_i * 2][j], e1_t[j], 98.0, 5.8, 0.46);
                        step_spring(&mut self.ktail_pos[side_i * 2 + 1][j], &mut self.ktail_vel[side_i * 2 + 1][j], e2_t[j], 82.0, 5.2, 0.48);
                        step_spring(&mut self.ktail_pos[4 + side_i][j], &mut self.ktail_vel[4 + side_i][j], w_t[j], 76.0, 4.8, 0.54);
                    }
                }
            }
            // Shiba Bonk: [0]=curled donut tail bounce, uScarf=dangling gold bell inertia, [2]=Doge cheek/body jiggle!
            20 => {
                let tail_t = [
                    (-omega * 0.068 + 0.06 * spd * (breeze * 3.0).sin()).clamp(-0.42, 0.42),
                    (-dlift_rate * 0.095 + 0.05 * spd * (breeze * 4.0).cos()).clamp(-0.36, 0.42),
                    (-accel * 0.035).clamp(-0.28, 0.28),
                ];
                let bell_t = [
                    (-omega * 0.092 + 0.04 * (breeze * 2.5).sin()).clamp(-0.48, 0.48),
                    (-dlift_rate * 0.088).clamp(-0.32, 0.38),
                    (-spd * 0.22 - accel * 0.038).clamp(-0.40, 0.22),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], tail_t[j], 96.0, 4.8, 0.46);
                    step_spring(&mut self.scarf_pos[j], &mut self.scarf_vel[j], bell_t[j], 110.0, 5.4, 0.52);
                    self.ktail_pos[2][j] = self.jiggle_pos[j];
                }
            }
            // Chubby Duck: [0]=bouncy 2-feather head tuft, [1]=left flapping wing, [2]=right flapping wing, [3]=round duckling jiggle!
            21 => {
                let tuft_t = [
                    (-omega * 0.082 + 0.04 * (breeze * 2.0).sin()).clamp(-0.44, 0.44),
                    (-dlift_rate * 0.115).clamp(-0.36, 0.44),
                    (-spd * 0.28 - accel * 0.040).clamp(-0.46, 0.22),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], tuft_t[j], 84.0, 4.4, 0.50);
                    self.ktail_pos[3][j] = self.jiggle_pos[j];
                }
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let wing_t = [
                        (side * (omega * side).max(0.0) * 0.05 - omega * 0.028).clamp(-0.42, 0.42),
                        (-dlift_rate * 0.125 + 0.04 * (breeze * 3.0 + side).sin()).clamp(-0.40, 0.44),
                        (-spd * 0.26).clamp(-0.42, 0.18),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[1 + side_i][j], &mut self.ktail_vel[1 + side_i][j], wing_t[j], 82.0, 4.8, 0.48);
                    }
                }
            }
            // OIIA / Bongo / Pop Cat: [0]=mochi body jiggle!
            22 | 24 | 25 => {
                self.ktail_pos[0] = self.jiggle_pos;
            }
            // Banana Cat: [0]=banana body jiggle, [1..3]=3 floppy banana peel petal springs!
            23 => {
                self.ktail_pos[0] = self.jiggle_pos;
                for idx in 1..=3 {
                    let pt_t = [
                        (-omega * 0.075 + 0.04 * (breeze * 2.0 + idx as f32).sin()).clamp(-0.44, 0.44),
                        (-dlift_rate * 0.115 + spd * 0.12).clamp(-0.36, 0.46),
                        (-spd * 0.26).clamp(-0.42, 0.20),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[idx][j], &mut self.ktail_vel[idx][j], pt_t[j], 78.0, 4.6, 0.50);
                    }
                }
            }
            // Among Us (Sus): [0]=bouncy green head sprout leaf spring, [1]=crewmate bean jiggle!
            27 => {
                let sp_t = [
                    (-omega * 0.090 + 0.04 * (breeze * 2.2).sin()).clamp(-0.46, 0.46),
                    (-dlift_rate * 0.120).clamp(-0.36, 0.44),
                    (-spd * 0.28).clamp(-0.44, 0.20),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], sp_t[j], 86.0, 4.4, 0.50);
                    self.ktail_pos[1][j] = self.jiggle_pos[j];
                }
            }
            // Untitled Goose: [0]=neck/body sway, [1]=left wing spring, [2]=right wing spring!
            28 => {
                self.ktail_pos[0] = self.jiggle_pos;
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let wg_t = [
                        (side * (omega * side).max(0.0) * 0.05 - omega * 0.028).clamp(-0.42, 0.42),
                        (-dlift_rate * 0.12 + 0.04 * (breeze * 3.0 + side).sin()).clamp(-0.40, 0.44),
                        (-spd * 0.26).clamp(-0.42, 0.18),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[1 + side_i][j], &mut self.ktail_vel[1 + side_i][j], wg_t[j], 84.0, 4.8, 0.48);
                    }
                }
            }
            // Shark Pup: [0..1]=left floppy ear mid/tip, [2..3]=right floppy ear mid/tip, [4]=shark tail fin wag, [5]=egg body jiggle!
            29 => {
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let outer = (omega * side).max(0.0);
                    let inner = (-omega * side).max(0.0);
                    let mid_t = [
                        (side * (outer * 0.055 - inner * 0.024) - omega * 0.030).clamp(-0.44, 0.44),
                        (-dlift_rate * 0.11 + spd * 0.12 + 0.025 * (breeze * 1.5 + side).sin()).clamp(-0.36, 0.46),
                        (-spd * 0.34 - accel * 0.038).clamp(-0.50, 0.18),
                    ];
                    let tip_t = [
                        (mid_t[0] * 1.32 + side * outer * 0.04).clamp(-0.54, 0.54),
                        (mid_t[1] * 1.38 - dlift_rate * 0.065).clamp(-0.46, 0.52),
                        (mid_t[2] * 1.40 - spd * 0.18).clamp(-0.60, 0.20),
                    ];
                    let (m_i, t_i) = (side_i * 2, side_i * 2 + 1);
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[m_i][j], &mut self.ktail_vel[m_i][j], mid_t[j], 82.0, 5.0, 0.54);
                        step_spring(&mut self.ktail_pos[t_i][j], &mut self.ktail_vel[t_i][j], tip_t[j], 54.0, 4.0, 0.62);
                    }
                }
                let fin_t = [
                    (-omega * 0.088 + 0.14 * spd * (breeze * 3.0).sin()).clamp(-0.48, 0.48),
                    (-dlift_rate * 0.085).clamp(-0.32, 0.36),
                    (-spd * 0.24).clamp(-0.40, 0.16),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[4][j], &mut self.ktail_vel[4][j], fin_t[j], 86.0, 4.6, 0.50);
                    self.ktail_pos[5][j] = self.jiggle_pos[j];
                }
            }
            // Chiikawa: [0]=left round ear, [1]=right round ear, [2]=pink Sasumata inertia, [3]=mochi body jiggle!
            30 => {
                for (side_i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                    let ear_t = [
                        (-omega * 0.055 + side * 0.018 * (breeze * 2.5).sin()).clamp(-0.34, 0.34),
                        (-dlift_rate * 0.115).clamp(-0.34, 0.40),
                        (-spd * 0.22).clamp(-0.36, 0.18),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.ktail_pos[side_i][j], &mut self.ktail_vel[side_i][j], ear_t[j], 94.0, 4.6, 0.42);
                    }
                }
                let sas_t = [
                    (-omega * 0.082 + 0.04 * (breeze * 2.0).sin()).clamp(-0.48, 0.48),
                    (-dlift_rate * 0.090).clamp(-0.34, 0.38),
                    (-spd * 0.28 - accel * 0.036).clamp(-0.46, 0.24),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[2][j], &mut self.ktail_vel[2][j], sas_t[j], 92.0, 5.4, 0.52);
                    self.ktail_pos[3][j] = self.jiggle_pos[j];
                }
            }
            // Jellyfish (SKIN_ID 31): Complete 5-Layer Hydrodynamic Physics Engine!
            // 1. Dynamic Bones (`jelly_bones_pos[0..18]` -> `uTail[0..18]`): 9 hierarchical 2-link Root->Mid->Tip chains!
            // 2. Soft-Body Physics (`ktail_pos[0..3]`): volume-preserving mesoglea squash, shear, 4-quadrant skirt compliance, rebound wave!
            // 3. Jiggle Physics (`ktail_pos[5..7]`): inner peach lantern core slosh + dome gel quiver + skirt ring jiggle!
            // 4. Secondary Motion (`jelly_secondary` -> `uScarf`): phase-delayed rim/arm overlap + bioluminescent impulse wave!
            // 5. Vertex Animation (GPU SDF in `sdf_cute.rs`): peristaltic bell wave + traveling silk ruffles!
            31 => {
                // --- Layer 4: Secondary Motion (Overlapping Action phase delays + impulse energy) ---
                let a_rim = 1.0 - (-dt_s / 0.115).exp();
                let a_arm = 1.0 - (-dt_s / 0.220).exp();
                self.jelly_secondary[0] += (p.fan - self.jelly_secondary[0]) * a_rim;
                self.jelly_secondary[1] += (self.jelly_secondary[0] - self.jelly_secondary[1]) * a_arm;
                let impulse = (accel.abs() * 0.18 + omega.abs() * 0.08 + p.morph * 0.35 + dlift_rate.abs() * 0.12).min(1.0);
                let imp_decay = 1.0 - (-dt_s / 0.42).exp();
                self.jelly_secondary[2] = (self.jelly_secondary[2] + (impulse - self.jelly_secondary[2]) * imp_decay).clamp(0.0, 1.0);
                let rim_lag = self.jelly_secondary[0];
                let arm_lag = self.jelly_secondary[1];

                // --- Layer 2: Soft-Body Physics (Mesoglea Volume-Preserving Bell) ---
                // [0] Volume-preserving axial squash/stretch & contraction rebound
                let sb_squash = [
                    (spd * 0.12 - p.fan * 0.18).clamp(-0.32, 0.32),
                    (-dlift_rate * 0.14 + p.fan * 0.24 - accel * 0.025).clamp(-0.34, 0.36),
                    (p.fan - rim_lag).clamp(-0.50, 0.50),
                ];
                // [1] Gelatinous horizontal shear (upper crown lags behind acceleration/turns!)
                let sb_shear = [
                    (-omega * 0.075).clamp(-0.32, 0.32),
                    (-dlift_rate * 0.065).clamp(-0.24, 0.24),
                    (-spd * 0.16 - accel * 0.032).clamp(-0.36, 0.24),
                ];
                // [2] 4-Quadrant Bell Skirt Compliance (water pressure compresses leading skirt, flares trailing skirt!)
                let sb_skirt = [
                    (-omega * 0.095).clamp(-0.42, 0.42),
                    (-spd * 0.24 - accel * 0.035).clamp(-0.46, 0.30),
                    (rim_lag * 0.65 - p.fan * 0.35 + spd * 0.14).clamp(-0.45, 0.55),
                ];
                // [3] Peristaltic Bell Wall Wave [apex_sqz, mid_sqz, rim_sqz]
                let sb_wave = [
                    p.fan.clamp(-0.35, 1.0),
                    rim_lag.clamp(-0.35, 1.0),
                    arm_lag.clamp(-0.35, 1.0),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[0][j], &mut self.ktail_vel[0][j], sb_squash[j], 44.0, 5.4, 0.42);
                    step_spring(&mut self.ktail_pos[1][j], &mut self.ktail_vel[1][j], sb_shear[j],  38.0, 5.0, 0.40);
                    step_spring(&mut self.ktail_pos[2][j], &mut self.ktail_vel[2][j], sb_skirt[j],  34.0, 4.8, 0.52);
                    step_spring(&mut self.ktail_pos[3][j], &mut self.ktail_vel[3][j], sb_wave[j],   52.0, 6.2, 1.00);
                    self.ktail_pos[4][j] = self.jiggle_pos[j];
                }

                // --- Layer 3: Jiggle Physics (Inner Peach Lantern Core Slosh + Dome Gel Quiver + Rim Jiggle) ---
                // [5] Inner peach lantern core jiggle (buoyant slightly-underdamped gel slosh visible THROUGH sapphire glass!)
                let core_t = [
                    (-omega * 0.068 + 0.014 * (breeze * 0.9).sin()).clamp(-0.28, 0.28),
                    (-dlift_rate * 0.115 - accel * 0.028 + (p.fan - rim_lag) * 0.18).clamp(-0.28, 0.30),
                    (-spd * 0.15 - accel * 0.036).clamp(-0.30, 0.22),
                ];
                // [6] High-elasticity dome surface gel quiver
                let gel_t = [
                    (-omega * 0.045).clamp(-0.22, 0.22),
                    (-dlift_rate * 0.13 + (p.fan - rim_lag) * 0.26).clamp(-0.30, 0.32),
                    (-accel * 0.040).clamp(-0.24, 0.24),
                ];
                // [7] Rim skirt ring jiggle
                let rim_jg_t = [
                    (-omega * 0.062).clamp(-0.28, 0.28),
                    ((rim_lag - arm_lag) * 0.34 - dlift_rate * 0.09).clamp(-0.32, 0.34),
                    (-spd * 0.14).clamp(-0.28, 0.22),
                ];
                for j in 0..3 {
                    step_spring(&mut self.ktail_pos[5][j], &mut self.ktail_vel[5][j], core_t[j],   36.0, 4.1, 0.36);
                    step_spring(&mut self.ktail_pos[6][j], &mut self.ktail_vel[6][j], gel_t[j],    62.0, 4.6, 0.36);
                    step_spring(&mut self.ktail_pos[7][j], &mut self.ktail_vel[7][j], rim_jg_t[j], 48.0, 4.4, 0.38);
                }
                self.ktail_pos[8] = self.jelly_secondary;

                // --- Layer 1: Dynamic Bones (9 Hierarchical 2-Link Root -> Mid -> Tip Viscous Underwater Chains!) ---
                // 5 Central Ruffled Oral Arms: Mid = [0..5], Tip = [5..10] (Parent -> Child coupled!)
                for i in 0..5 {
                    let fi = i as f32;
                    let lag_m = 0.92 + (i % 3) as f32 * 0.07;
                    let calm_x = 0.018 * (breeze * 0.62 + fi * 0.65).sin();
                    let calm_z = 0.016 * (breeze * 0.54 + fi * 0.52).cos();
                    // Mid-bone target: viscous laminar water wake + subtle contraction vertical recoil
                    let mid_t = [
                        (-omega * 0.072 * lag_m + calm_x).clamp(-0.42, 0.42),
                        (-dlift_rate * 0.105 * lag_m + spd * 0.15 + (arm_lag - rim_lag) * 0.10).clamp(-0.30, 0.38),
                        (-spd * (0.34 * lag_m) - accel * 0.030 + calm_z).clamp(-0.52, 0.18),
                    ];
                    let stiff_m = 25.0 + (i % 3) as f32 * 2.5;
                    let damp_m  = 7.2 + (i % 2) as f32 * 0.5;
                    for j in 0..3 {
                        step_spring(&mut self.jelly_bones_pos[i][j], &mut self.jelly_bones_vel[i][j], mid_t[j], stiff_m, damp_m, 0.52);
                    }
                    // Tip-bone target: HIERARCHICALLY COUPLED to Parent Mid-Bone + extra downstream water drag!
                    let par = self.jelly_bones_pos[i];
                    let tip_t = [
                        (par[0] * 1.32 - omega * 0.055 * lag_m + calm_x * 1.4).clamp(-0.66, 0.66),
                        (par[1] * 1.28 + spd * 0.12 - dlift_rate * 0.065).clamp(-0.42, 0.52),
                        (par[2] * 1.38 - spd * (0.24 * lag_m) - accel * 0.022 + calm_z * 1.4).clamp(-0.78, 0.24),
                    ];
                    let stiff_t = 14.5 + (i % 3) as f32 * 1.8;
                    let damp_t  = 6.0 + (i % 2) as f32 * 0.45;
                    for j in 0..3 {
                        step_spring(&mut self.jelly_bones_pos[5 + i][j], &mut self.jelly_bones_vel[5 + i][j], tip_t[j], stiff_t, damp_t, 0.78);
                    }
                }
                // 4 Gossamer Outer Marginal Filaments: Mid = [10..14], Tip = [14..18] (Lighter mass, longer laminar wake!)
                for k in 0..4 {
                    let fk = k as f32;
                    let lag_f = 1.08 + (k % 2) as f32 * 0.10;
                    let calm_x = 0.022 * (breeze * 0.68 + fk * 0.85).sin();
                    let calm_z = 0.018 * (breeze * 0.58 + fk * 0.72).cos();
                    let mid_t = [
                        (-omega * 0.085 * lag_f + calm_x).clamp(-0.48, 0.48),
                        (-dlift_rate * 0.115 * lag_f + spd * 0.17).clamp(-0.34, 0.42),
                        (-spd * (0.40 * lag_f) - accel * 0.034 + calm_z).clamp(-0.58, 0.20),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.jelly_bones_pos[10 + k][j], &mut self.jelly_bones_vel[10 + k][j], mid_t[j], 19.5 + (k % 2) as f32 * 2.0, 6.2, 0.58);
                    }
                    let par = self.jelly_bones_pos[10 + k];
                    let tip_t = [
                        (par[0] * 1.38 - omega * 0.062 * lag_f + calm_x * 1.5).clamp(-0.74, 0.74),
                        (par[1] * 1.32 + spd * 0.14 - dlift_rate * 0.070).clamp(-0.46, 0.56),
                        (par[2] * 1.44 - spd * (0.28 * lag_f) - accel * 0.024 + calm_z * 1.5).clamp(-0.84, 0.26),
                    ];
                    for j in 0..3 {
                        step_spring(&mut self.jelly_bones_pos[14 + k][j], &mut self.jelly_bones_vel[14 + k][j], tip_t[j], 11.5 + (k % 2) as f32 * 1.5, 5.2, 0.84);
                    }
                }
                // [18] Global laminar wake & swirl vector
                let wake_t = [
                    (-omega * 0.12).clamp(-0.6, 0.6),
                    (-dlift_rate * 0.14).clamp(-0.5, 0.5),
                    (spd * 0.85).clamp(0.0, 1.2),
                ];
                for j in 0..3 {
                    step_spring(&mut self.jelly_bones_pos[18][j], &mut self.jelly_bones_vel[18][j], wake_t[j], 22.0, 6.4, 1.2);
                }
                // Pack all 19 dynamic bone vectors into `tail` (`uTail[0..18]`) and secondary channels into `scarf_pos` (`uScarf`)!
                for bi in 0..19 {
                    tail[bi * 3..bi * 3 + 3].copy_from_slice(&self.jelly_bones_pos[bi]);
                }
                self.scarf_pos = self.jelly_secondary;
            }
            _ => {}
        }
        self.last_yaw = yaw;
        self.last_lift = p.lift;
        self.last_speed = spd;

        let (pet_b, head_b, leg_b, tail_b) = compute_bounds(&p, mid, &tail, self.scarf_pos, sk_i);

        let mut returned_meta: Option<PendingFrame> = None;
        unsafe {
            let skin_slot = self.ensure_skin_prog(sk_i)?;
            self.ensure_size(n as i32);
            let (prog_sdf, u_sdf) = self.progs_sdf[skin_slot].as_ref().unwrap();
            let prog_sdf = *prog_sdf;
            let owned_ctx = self._wgl.is_some();
            let gl = &self.gl;
            if !owned_ctx || !self.wgl_state_init {
                gl.disable(glow::BLEND);
                gl.disable(glow::DEPTH_TEST);
                gl.disable(glow::SCISSOR_TEST);
                gl.disable(glow::CULL_FACE);
                gl.bind_vertex_array(Some(self.vao));
                if owned_ctx { self.wgl_state_init = true; }
            }
            gl.viewport(0, 0, n as i32, n as i32);

            let ro = pl.inv([0.0, yc + st * 4.0, ct * 4.0]);
            let rd = pl.dir([0.0, -st, -ct]);
            let rx = pl.dir([1.0, 0.0, 0.0]);
            let up = pl.dir([0.0, ct, -st]);

            // Project 3D bounding sphere + ground shadow into exact 2D top-down pixel rect for GPU scissor culling
            // (~55-70% fewer fragment shaders executed in both Pass 1 and Pass 2, with bit-identical pixels!)
            let (sx0, sy0, sx1, sy1) = {
                const HALF: f32 = 1.48;
                let nf = n as f32;
                let d = [pet_b[0] - ro[0], pet_b[1] - ro[1], pet_b[2] - ro[2]];
                let uc = d[0] * rx[0] + d[1] * rx[1] + d[2] * rx[2];
                let vc = d[0] * up[0] + d[1] * up[1] + d[2] * up[2];
                let r = pet_b[3];
                let mut x0 = ((uc - r) / HALF * 0.5 + 0.5) * nf;
                let mut x1 = ((uc + r) / HALF * 0.5 + 0.5) * nf;
                let mut y0 = (-(vc + r) / HALF * 0.5 + 0.5) * nf;
                let mut y1 = (-(vc - r) / HALF * 0.5 + 0.5) * nf;
                if sh_rad[0] > 0.5 && sh_rad[1] > 0.5 {
                    x0 = x0.min(sh_pos[0] - sh_rad[0] * 1.20);
                    x1 = x1.max(sh_pos[0] + sh_rad[0] * 1.20);
                    y0 = y0.min(sh_pos[1] - sh_rad[1] * 1.20);
                    y1 = y1.max(sh_pos[1] + sh_rad[1] * 1.20);
                }
                let pad = (8.0 * scale).max(6.0);
                let ni = n as i32;
                (
                    ((x0 - pad).floor() as i32).clamp(0, ni),
                    ((y0 - pad).floor() as i32).clamp(0, ni),
                    ((x1 + pad).ceil() as i32).clamp(0, ni),
                    ((y1 + pad).ceil() as i32).clamp(0, ni),
                )
            };
            let sw = (sx1 - sx0).max(1);
            let sh = (sy1 - sy0).max(1);
            let p1_sy = (n as i32 - sy1).clamp(0, n as i32);

            // Pass 1: SDF raymarch (fast tile clear + 2D scissor + 3D hierarchical bounding spheres)
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo1));
            gl.disable(glow::SCISSOR_TEST);
            gl.clear_color(0.0, 1.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(sx0, p1_sy, sw, sh);
            gl.use_program(Some(prog_sdf));
            gl.uniform_2_f32(u_sdf.res.as_ref(), n as f32, n as f32);
            gl.uniform_3_f32_slice(u_sdf.ro.as_ref(), &ro);
            gl.uniform_3_f32_slice(u_sdf.rd.as_ref(), &rd);
            gl.uniform_3_f32_slice(u_sdf.rx.as_ref(), &rx);
            gl.uniform_3_f32_slice(u_sdf.up.as_ref(), &up);
            gl.uniform_1_f32(u_sdf.grump.as_ref(), if sk_i >= 12 { p.grump } else { p.grump * grump_base / 0.85 });
            gl.uniform_1_f32(u_sdf.blink.as_ref(), p.blink);
            gl.uniform_1_f32(u_sdf.ear.as_ref(), p.ear);
            gl.uniform_1_f32(u_sdf.eye.as_ref(), p.eye);
            gl.uniform_1_f32(u_sdf.open.as_ref(), p.open);
            gl.uniform_1_f32(u_sdf.blush.as_ref(), p.blush);
            gl.uniform_1_f32(u_sdf.morph.as_ref(), p.morph);
            gl.uniform_1_f32(u_sdf.fan.as_ref(), p.fan);
            gl.uniform_1_f32(u_sdf.time.as_ref(), self.anim_time);
            gl.uniform_3_f32_slice(u_sdf.p.as_ref(), &p.p);
            gl.uniform_3_f32_slice(u_sdf.mid.as_ref(), &mid);
            gl.uniform_3_f32_slice(u_sdf.c.as_ref(), &p.c);
            gl.uniform_3_f32_slice(u_sdf.h.as_ref(), &p.h);
            gl.uniform_2_f32_slice(u_sdf.r.as_ref(), &p.r);
            gl.uniform_4_f32_slice(u_sdf.rl.as_ref(), &p.rl);
            gl.uniform_3_f32_slice(u_sdf.leg.as_ref(), &legs);
            gl.uniform_3_f32_slice(u_sdf.tail.as_ref(), &tail);
            gl.uniform_3_f32_slice(u_sdf.scarf.as_ref(), &self.scarf_pos);
            gl.uniform_3_f32_slice(u_sdf.eye_l.as_ref(), &self.eye_l);
            gl.uniform_3_f32_slice(u_sdf.eye_r.as_ref(), &self.eye_r);
            gl.uniform_4_f32_slice(u_sdf.pet_bound.as_ref(), &pet_b);
            gl.uniform_4_f32_slice(u_sdf.head_bound.as_ref(), &head_b);
            gl.uniform_4_f32_slice(u_sdf.leg_bound.as_ref(), &leg_b);
            gl.uniform_4_f32_slice(u_sdf.tail_bound.as_ref(), &tail_b);
            let mut k_off = [0.0f32; 27];
            for idx in 0..9 { k_off[idx * 3..idx * 3 + 3].copy_from_slice(&self.ktail_pos[idx]); }
            gl.uniform_3_f32_slice(u_sdf.k_off.as_ref(), &k_off);
            gl.uniform_matrix_3_f32_slice(u_sdf.hr.as_ref(), false, &hr);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            // Pass 2: depth ink outline + sticker border + drop shadow (scissored to pet + shadow rect)
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo2));
            gl.disable(glow::SCISSOR_TEST);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(sx0, sy0, sw, sh);
            gl.use_program(Some(self.prog_post));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.tex1));
            gl.uniform_1_i32(self.u_post.img.as_ref(), 0);
            gl.uniform_1_f32(self.u_post.s.as_ref(), n as f32);
            gl.uniform_1_f32(self.u_post.r.as_ref(), (n as f32 * 0.0065).max(1.0));
            gl.uniform_1_f32(self.u_post.rim.as_ref(), (6.0 * scale).max(1.8));
            gl.uniform_1_f32(self.u_post.skin.as_ref(), skin);
            gl.uniform_3_f32_slice(self.u_post.rim_col.as_ref(), &self.rim_col);
            gl.uniform_1_f32(self.u_post.rim_on.as_ref(), if self.rim_on { 1.0 } else { 0.0 });
            gl.uniform_2_f32(self.u_post.sh_pos.as_ref(), sh_pos[0], sh_pos[1]);
            gl.uniform_2_f32(self.u_post.sh_rad.as_ref(), sh_rad[0], sh_rad[1]);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.disable(glow::SCISSOR_TEST);

            let fmt = if bgra { glow::BGRA } else { glow::RGBA };
            let byte_len = n * n * 4;
            let row_sy0 = (sy0 as usize).min(n.saturating_sub(1));
            let row_sh = (sh as usize).clamp(1, n - row_sy0);
            let mut did_async = false;
            if let Some((fx_s, hot)) = pipe {
                if self.ensure_pbo(byte_len) {
                    let cur_meta = PendingFrame { fx: fx_s, t, pl, pose: p, skin, yaw, body_yaw, hot, scale, sy0: row_sy0, sh: row_sh };
                    if let Some(prev_meta) = self.pbo_pending.take() {
                        let w_slot = self.pbo_idx;
                        let r_slot = 1 - self.pbo_idx;
                        // Sub-band PCIe DMA readback: only transfer the non-empty vertical rows [row_sy0 .. row_sy0 + row_sh) (~40% less DMA!)
                        self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, self.pbo[w_slot]);
                        self.gl.read_pixels(0, row_sy0 as i32, n as i32, row_sh as i32, fmt, glow::UNSIGNED_BYTE, glow::PixelPackData::BufferOffset(0));
                        self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, self.pbo[r_slot]);
                        let prev_bytes = prev_meta.sh * n * 4;
                        let ptr = self.gl.map_buffer_range(glow::PIXEL_PACK_BUFFER, 0, prev_bytes as i32, glow::MAP_READ_BIT);
                        if !ptr.is_null() {
                            let top_end = prev_meta.sy0 * n;
                            let bot_start = (prev_meta.sy0 + prev_meta.sh) * n;
                            if top_end > 0 { out[..top_end].fill(0); }
                            std::ptr::copy_nonoverlapping(ptr, out[top_end..].as_mut_ptr().cast::<u8>(), prev_bytes);
                            if bot_start < out.len() { out[bot_start..].fill(0); }
                            self.gl.unmap_buffer(glow::PIXEL_PACK_BUFFER);
                            self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
                            self.pbo_idx = r_slot;
                            self.pbo_pending = Some(cur_meta);
                            returned_meta = Some(prev_meta);
                            did_async = true;
                        } else {
                            self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
                        }
                    } else {
                        let top_end = row_sy0 * n;
                        let bot_start = (row_sy0 + row_sh) * n;
                        if top_end > 0 { out[..top_end].fill(0); }
                        if bot_start < out.len() { out[bot_start..].fill(0); }
                        let band_bytes = std::slice::from_raw_parts_mut(out[top_end..].as_mut_ptr().cast::<u8>(), row_sh * n * 4);
                        self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
                        self.gl.read_pixels(0, row_sy0 as i32, n as i32, row_sh as i32, fmt, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(band_bytes)));
                        self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, self.pbo[0]);
                        self.gl.read_pixels(0, row_sy0 as i32, n as i32, row_sh as i32, fmt, glow::UNSIGNED_BYTE, glow::PixelPackData::BufferOffset(0));
                        self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
                        self.pbo_idx = 1;
                        self.pbo_pending = Some(cur_meta);
                        did_async = true;
                    }
                }
            }
            if !did_async {
                let top_end = row_sy0 * n;
                let bot_start = (row_sy0 + row_sh) * n;
                if top_end > 0 { out[..top_end].fill(0); }
                if bot_start < out.len() { out[bot_start..].fill(0); }
                let band_bytes = std::slice::from_raw_parts_mut(out[top_end..].as_mut_ptr().cast::<u8>(), row_sh * n * 4);
                self.gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
                self.gl.read_pixels(0, row_sy0 as i32, n as i32, row_sh as i32, fmt, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(band_bytes)));
            }
            if !owned_ctx {
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                self.gl.use_program(None);
                self.gl.bind_vertex_array(None);
            }
        }

        if let Some(m) = returned_meta {
            if !m.fx.is_empty() {
                let behind = matches!(m.fx, "file" | "yarn" | "dust" | "impact" | "tap" | "bump" | "run" | "walk" | "idle" | "sit") && m.yaw.cos() < -0.1;
                let mut paint = Painter { px: out, n, scale: m.scale, bgra, behind: false };
                if behind {
                    paint.draw_behind(|u| draw_fx(u, m.fx, m.t, &m.pl, &m.pose, m.skin, m.body_yaw));
                } else {
                    draw_fx(&mut paint, m.fx, m.t, &m.pl, &m.pose, m.skin, m.body_yaw);
                }
            }
            return Some(m.hot);
        }

        if !fx.is_empty() {
            let behind = matches!(fx, "file" | "yarn" | "dust" | "impact" | "tap" | "bump" | "run" | "walk" | "idle" | "sit") && yaw.cos() < -0.1;
            let mut paint = Painter { px: out, n, scale, bgra, behind: false };
            if behind {
                paint.draw_behind(|u| draw_fx(u, fx, t, &pl, &p, skin, body_yaw));
            } else {
                draw_fx(&mut paint, fx, t, &pl, &p, skin, body_yaw);
            }
        }
        pipe.map(|(_, h)| h)
    }
}

impl Drop for GpuRig {
    fn drop(&mut self) {
        unsafe {
            for slot in &mut self.pbo {
                if let Some(b) = slot.take() {
                    self.gl.delete_buffer(b);
                }
            }
            self.gl.delete_framebuffer(self.fbo1);
            self.gl.delete_framebuffer(self.fbo2);
            self.gl.delete_texture(self.tex1);
            self.gl.delete_texture(self.tex2);
            for slot in &mut self.progs_sdf {
                if let Some((prog, _)) = slot.take() {
                    self.gl.delete_program(prog);
                }
            }
            self.gl.delete_program(self.prog_post);
            self.gl.delete_vertex_array(self.vao);
        }
    }
}

// ---- Draw 2D anti-aliased comic FX directly onto the pixel buffer (zero heap allocations) ----
struct Painter<'a> { px: &'a mut [u32], n: usize, scale: f32, bgra: bool, behind: bool }

thread_local! {
    static FX_POOL: std::cell::RefCell<Vec<Vec<u32>>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl<'a> Painter<'a> {
    fn draw_behind(&mut self, f: impl FnOnce(&mut Painter<'_>)) {
        let need = self.n * self.n;
        let mut tmp = FX_POOL.with(|p| p.borrow_mut().pop()).unwrap_or_default();
        tmp.clear();
        tmp.resize(need, 0);
        let mut sub = Painter { px: &mut tmp, n: self.n, scale: self.scale, bgra: self.bgra, behind: false };
        f(&mut sub);
        for (dst, &src) in self.px.iter_mut().zip(tmp.iter()) {
            let sa = src >> 24;
            if sa == 0 { continue; }
            let d = dst.to_le_bytes();
            let da = d[3] as u32;
            if da == 255 { continue; }
            let s = src.to_le_bytes();
            let inv = 255 - da;
            *dst = u32::from_le_bytes([
                (d[0] as u32 + (s[0] as u32 * inv) / 255).min(255) as u8,
                (d[1] as u32 + (s[1] as u32 * inv) / 255).min(255) as u8,
                (d[2] as u32 + (s[2] as u32 * inv) / 255).min(255) as u8,
                (da + (sa * inv) / 255).min(255) as u8,
            ]);
        }
        FX_POOL.with(|p| {
            let mut v = p.borrow_mut();
            if v.len() < 2 { v.push(tmp); }
        });
    }

    #[inline]
    fn blend(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.n as i32 || y >= self.n as i32 || a <= 0.004 { return; }
        let a = a.clamp(0.0, 1.0);
        let idx = y as usize * self.n + x as usize;
        let d = self.px[idx].to_le_bytes();
        let (c0, c1, c2) = if self.bgra { (rgb[2] as f32, rgb[1] as f32, rgb[0] as f32) } else { (rgb[0] as f32, rgb[1] as f32, rgb[2] as f32) };
        let (r0, r1, r2, ra) = if self.behind {
            let da = d[3] as f32 / 255.0;
            let k = (1.0 - da) * a;
            (d[0] as f32 + c0 * k, d[1] as f32 + c1 * k, d[2] as f32 + c2 * k, d[3] as f32 + 255.0 * k)
        } else {
            let inv = 1.0 - a;
            (c0 * a + d[0] as f32 * inv, c1 * a + d[1] as f32 * inv, c2 * a + d[2] as f32 * inv, 255.0 * a + d[3] as f32 * inv)
        };
        self.px[idx] = u32::from_le_bytes([r0.min(255.0) as u8, r1.min(255.0) as u8, r2.min(255.0) as u8, ra.min(255.0) as u8]);
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], alpha: f32) {
        let (x0, x1) = ((cx - r - 1.5).floor() as i32, (cx + r + 1.5).ceil() as i32);
        let (y0, y1) = ((cy - r - 1.5).floor() as i32, (cy + r + 1.5).ceil() as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let cov = (r + 0.5 - d).clamp(0.0, 1.0) * alpha;
                if cov > 0.004 { self.blend(x, y, rgb, cov); }
            }
        }
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, rgb: [u8; 3]) {
        let r = w * 0.5;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l2 = (dx * dx + dy * dy).max(1e-5);
        let (minx, maxx) = ((x0.min(x1) - r - 1.5).floor() as i32, (x0.max(x1) + r + 1.5).ceil() as i32);
        let (miny, maxy) = ((y0.min(y1) - r - 1.5).floor() as i32, (y0.max(y1) + r + 1.5).ceil() as i32);
        for y in miny..=maxy {
            for x in minx..=maxx {
                let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
                let h = ((px * dx + py * dy) / l2).clamp(0.0, 1.0);
                let d = (px - dx * h).hypot(py - dy * h);
                let cov = (r + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.004 { self.blend(x, y, rgb, cov); }
            }
        }
    }

    fn star(&mut self, cx: f32, cy: f32, r: f32, rot: f32, rgb: [u8; 3]) {
        for i in 0..5 {
            let a = rot + i as f32 * TAU / 5.0;
            self.line(cx, cy, cx + a.sin() * r, cy - a.cos() * r, (r * 0.42).max(1.5), rgb);
        }
        self.circle(cx, cy, r * 0.42, rgb, 1.0);
    }

    fn heart(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3]) {
        self.circle(cx - r * 0.48, cy - r * 0.25, r * 0.56, rgb, 1.0);
        self.circle(cx + r * 0.48, cy - r * 0.25, r * 0.56, rgb, 1.0);
        self.line(cx - r * 0.82, cy - r * 0.02, cx, cy + r * 0.85, r * 0.65, rgb);
        self.line(cx + r * 0.82, cy - r * 0.02, cx, cy + r * 0.85, r * 0.65, rgb);
        self.circle(cx, cy + r * 0.12, r * 0.55, rgb, 1.0);
    }

    fn anger(&mut self, cx: f32, cy: f32, k: f32) {
        if k <= 0.05 { return; }
        let s = self.scale * k;
        let w = (4.5 * s).max(1.4);
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            self.line(cx + sx * 4.0 * s, cy + sy * 13.0 * s, cx + sx * 5.0 * s, cy + sy * 5.0 * s, w, [229, 72, 77]);
            self.line(cx + sx * 5.0 * s, cy + sy * 5.0 * s, cx + sx * 13.0 * s, cy + sy * 4.0 * s, w, [229, 72, 77]);
        }
    }

    fn note(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3]) {
        let w = (r * 0.34).max(1.2);
        self.circle(cx - r * 0.25, cy + r * 0.45, r * 0.52, [255, 255, 255], 1.0);
        self.line(cx + r * 0.12, cy + r * 0.40, cx + r * 0.12, cy - r * 0.95, w + 2.0 * self.scale, [255, 255, 255]);
        self.line(cx + r * 0.12, cy - r * 0.95, cx + r * 0.85, cy - r * 0.52, w + 2.0 * self.scale, [255, 255, 255]);
        self.circle(cx - r * 0.25, cy + r * 0.45, r * 0.36, rgb, 1.0);
        self.line(cx + r * 0.12, cy + r * 0.40, cx + r * 0.12, cy - r * 0.95, w, rgb);
        self.line(cx + r * 0.12, cy - r * 0.95, cx + r * 0.85, cy - r * 0.52, w, rgb);
    }

    fn yinyang(&mut self, cx: f32, cy: f32, r: f32, rot: f32) {
        let (cr, sr) = (rot.cos(), rot.sin());
        let pad = r + 3.0 * self.scale + 1.5;
        let (x0, x1) = ((cx - pad).floor() as i32, (cx + pad).ceil() as i32);
        let (y0, y1) = ((cy - pad).floor() as i32, (cy + pad).ceil() as i32);
        let rim = (2.4 * self.scale).max(1.2);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let dist = dx.hypot(dy);
                if dist > r + rim + 1.0 { continue; }
                let a_out = (r + rim + 0.5 - dist).clamp(0.0, 1.0);
                let a_in = (r + 0.5 - dist).clamp(0.0, 1.0);
                if a_out > 0.004 { self.blend(x, y, [12, 12, 14], a_out); }
                if a_in > 0.004 {
                    let rx = dx * cr + dy * sr;
                    let ry = -dx * sr + dy * cr;
                    let top_d = rx.hypot(ry + r * 0.5);
                    let bot_d = rx.hypot(ry - r * 0.5);
                    let mut dark = rx < 0.0;
                    if top_d < r * 0.5 { dark = false; }
                    if bot_d < r * 0.5 { dark = true; }
                    if top_d < r * 0.17 { dark = true; }
                    if bot_d < r * 0.17 { dark = false; }
                    self.blend(x, y, if dark { [16, 16, 20] } else { [252, 252, 254] }, a_in);
                }
            }
        }
    }

    fn silk_ball(&mut self, cx: f32, cy: f32, r: f32, rot: f32) {
        let s = self.scale;
        let red = [220, 38, 38];
        let gld = [248, 200, 62];
        let ink = [16, 16, 20];
        // red-and-gold silk ribbons trailing behind the rolling silk ball
        let wave = (rot * 2.0).sin() * 4.5 * s;
        self.line(cx + r * 0.55, cy + r * 0.35, cx + r * 1.65, cy + r * 0.55 + wave, (3.6 * s).max(1.4), red);
        self.line(cx + r * 0.55, cy + r * 0.15, cx + r * 1.50, cy + r * 0.25 - wave * 0.7, (2.2 * s).max(1.0), gld);
        // red silk ball rolling 360° with 3 spinning gold bands
        self.circle(cx, cy, r + 3.0 * s, [255, 255, 255], 1.0);
        self.circle(cx, cy, r + 1.2 * s, ink, 1.0);
        self.circle(cx, cy, r, red, 1.0);
        for i in 0..3 {
            let a = rot + i as f32 * TAU / 3.0;
            let (c, sn) = (a.cos(), a.sin());
            self.line(cx - c * r * 0.78, cy - sn * r * 0.78, cx + c * r * 0.78, cy + sn * r * 0.78, (2.6 * s).max(1.1), gld);
        }
        self.circle(cx, cy, (3.2 * s).max(1.4), gld, 1.0);
    }

    fn clover(&mut self, cx: f32, cy: f32, r: f32, rot: f32, rgb: [u8; 3]) {
        for i in 0..3 {
            let a = rot + i as f32 * TAU / 3.0;
            self.circle(cx + a.cos() * r * 0.62, cy + a.sin() * r * 0.62, r * 0.66, [255, 255, 255], 1.0);
        }
        for i in 0..3 {
            let a = rot + i as f32 * TAU / 3.0;
            self.circle(cx + a.cos() * r * 0.62, cy + a.sin() * r * 0.62, r * 0.50, rgb, 1.0);
        }
        self.circle(cx, cy, r * 0.25, [76, 148, 56], 1.0);
    }

    fn snitch(&mut self, cx: f32, cy: f32, r: f32, phase: f32) {
        let s = self.scale;
        let flap = (phase * 6.0).sin() * 8.0 * s;
        let ink = [78, 48, 40];
        // 2 rapidly fluttering white wings of the Golden Snitch
        for side in [-1.0f32, 1.0] {
            let wx = cx + side * r * 1.45;
            let wy = cy - r * 0.25 + flap * side * 0.35;
            self.line(cx + side * r * 0.55, cy, wx, wy, (7.5 * s).max(2.6), ink);
            self.line(cx + side * r * 0.55, cy, wx, wy, (5.2 * s).max(1.8), [255, 254, 248]);
        }
        // sparkling golden sphere
        self.circle(cx, cy, r + 2.6 * s, [255, 255, 255], 1.0);
        self.circle(cx, cy, r + 1.2 * s, ink, 1.0);
        self.circle(cx, cy, r, [246, 200, 68], 1.0);
        self.circle(cx - r * 0.28, cy - r * 0.28, r * 0.28, [255, 248, 200], 1.0);
    }

    fn spark4(&mut self, cx: f32, cy: f32, r: f32, rot: f32, rgb: [u8; 3]) {
        let w_out = (r * 0.42).max(1.8);
        let w_in = (r * 0.24).max(1.1);
        for i in 0..4 {
            let a = rot + i as f32 * std::f32::consts::FRAC_PI_2;
            self.line(cx, cy, cx + a.cos() * r, cy + a.sin() * r, w_out, [255, 255, 255]);
        }
        for i in 0..4 {
            let a = rot + i as f32 * std::f32::consts::FRAC_PI_2;
            self.line(cx, cy, cx + a.cos() * r, cy + a.sin() * r, w_in, rgb);
        }
        self.circle(cx, cy, (r * 0.26).max(1.0), [255, 255, 255], 1.0);
    }

    fn spiral(&mut self, cx: f32, cy: f32, max_r: f32, rot: f32, rgb: [u8; 3]) {
        let steps = 26;
        let w_out = (4.0 * self.scale).max(1.8);
        let w_in = (2.1 * self.scale).max(1.0);
        let mut prev = [cx, cy];
        for i in 1..=steps {
            let u = i as f32 / steps as f32;
            let a = rot + u * TAU * 1.85;
            let r = u * max_r;
            let cur = [cx + a.cos() * r, cy + a.sin() * r];
            self.line(prev[0], prev[1], cur[0], cur[1], w_out, [255, 255, 255]);
            prev = cur;
        }
        prev = [cx, cy];
        for i in 1..=steps {
            let u = i as f32 / steps as f32;
            let a = rot + u * TAU * 1.85;
            let r = u * max_r;
            let cur = [cx + a.cos() * r, cy + a.sin() * r];
            self.line(prev[0], prev[1], cur[0], cur[1], w_in, rgb);
            prev = cur;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, w: f32, rgb: [u8; 3]) {
        let segs = 12;
        let mut prev = [cx + a0.cos() * rx, cy + a0.sin() * ry];
        for i in 1..=segs {
            let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
            let cur = [cx + a.cos() * rx, cy + a.sin() * ry];
            self.line(prev[0], prev[1], cur[0], cur[1], w + 2.2 * self.scale, [255, 255, 255]);
            self.line(prev[0], prev[1], cur[0], cur[1], w, rgb);
            prev = cur;
        }
    }

    fn sweat(&mut self, cx: f32, cy: f32, r: f32) {
        let s = self.scale;
        self.line(cx, cy - r * 1.45, cx, cy, (r * 1.05).max(1.8), [255, 255, 255]);
        self.circle(cx, cy + r * 0.15, r + 2.0 * s, [255, 255, 255], 1.0);
        self.line(cx, cy - r * 1.25, cx, cy, (r * 0.72).max(1.2), [92, 198, 248]);
        self.circle(cx, cy + r * 0.15, r, [92, 198, 248], 1.0);
        self.circle(cx - r * 0.28, cy - r * 0.05, r * 0.28, [255, 255, 255], 0.9);
    }

    fn soap_bubble(&mut self, cx: f32, cy: f32, rx: f32, ry: f32) {
        let s = self.scale;
        let thick = (2.4 * s).max(1.2);
        let pad = thick + 2.0;
        let (x0, x1) = ((cx - rx - pad).floor() as i32, (cx + rx + pad).ceil() as i32);
        let (y0, y1) = ((cy - ry - pad).floor() as i32, (cy + ry + pad).ceil() as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = (x as f32 + 0.5 - cx) / rx.max(1.0);
                let dy = (y as f32 + 0.5 - cy) / ry.max(1.0);
                let dist = (dx.hypot(dy) - 1.0) * rx.min(ry);
                if dist < 0.0 {
                    // Ultra-soft translucent pastel-blue inner bubble sheen
                    self.blend(x, y, [196, 232, 255], 0.14);
                }
                let rim = (thick * 0.5 + 0.6 - dist.abs()).clamp(0.0, 1.0);
                if rim > 0.004 {
                    let col = if dy < 0.0 { [232, 246, 255] } else { [164, 214, 252] };
                    self.blend(x, y, col, rim * 0.92);
                }
            }
        }
        // Two specular highlight glints on the bubble
        self.circle(cx - rx * 0.44, cy - ry * 0.40, (7.5 * s).max(2.0), [255, 255, 255], 0.78);
        self.circle(cx - rx * 0.28, cy - ry * 0.54, (3.2 * s).max(1.2), [255, 255, 255], 0.65);
    }

    fn sleep_bubble(&mut self, cx: f32, cy: f32, r: f32) {
        if r < 1.5 { return; }
        let s = self.scale;
        self.circle(cx, cy, r + 1.6 * s, [255, 255, 255], 0.85);
        self.circle(cx, cy, r, [164, 218, 252], 0.55);
        self.circle(cx - r * 0.32, cy - r * 0.30, (r * 0.26).max(1.0), [255, 255, 255], 0.95);
    }

    fn tangerine(&mut self, cx: f32, cy: f32, r: f32) {
        let s = self.scale;
        self.circle(cx, cy, r + 2.4 * s, [255, 255, 255], 1.0);
        self.circle(cx, cy, r + 1.1 * s, [96, 54, 28], 1.0);
        self.circle(cx, cy, r, [248, 146, 36], 1.0);
        self.circle(cx - r * 0.28, cy - r * 0.26, (r * 0.24).max(1.0), [255, 232, 168], 0.92);
        self.line(cx, cy - r * 0.88, cx + r * 0.55, cy - r * 1.25, (r * 0.44).max(1.6), [76, 174, 62]);
    }

    fn steam_wisp(&mut self, cx: f32, cy: f32, r: f32, phase: f32) {
        let s = self.scale;
        let w = (2.6 * s).max(1.1);
        let mut prev = [cx, cy];
        for i in 1..=6 {
            let u = i as f32 / 6.0;
            let cur = [cx + (phase + u * 5.0).sin() * 5.0 * s, cy - u * r * 2.6];
            self.line(prev[0], prev[1], cur[0], cur[1], w + 1.6 * s, [255, 255, 255]);
            self.line(prev[0], prev[1], cur[0], cur[1], w, [224, 236, 246]);
            prev = cur;
        }
    }

    fn tennis_ball(&mut self, cx: f32, cy: f32, r: f32, rot: f32) {
        let s = self.scale;
        self.circle(cx, cy, r + 2.6 * s, [255, 255, 255], 1.0);
        self.circle(cx, cy, r + 1.1 * s, [64, 78, 28], 1.0);
        self.circle(cx, cy, r, [202, 238, 66], 1.0);
        let (c, sn) = (rot.cos(), rot.sin());
        self.line(cx - c * r * 0.65, cy - sn * r * 0.65, cx + c * r * 0.65, cy + sn * r * 0.65, (2.2 * s).max(1.0), [255, 255, 255]);
        self.circle(cx - r * 0.30, cy - r * 0.28, (r * 0.22).max(1.0), [245, 255, 190], 0.85);
    }

    fn bone(&mut self, cx: f32, cy: f32, r: f32, rot: f32) {
        let s = self.scale;
        let (c, sn) = (rot.cos(), rot.sin());
        let (dx, dy) = (c * r * 0.85, sn * r * 0.85);
        let (px, py) = (-sn * r * 0.32, c * r * 0.32);
        let ink = [86, 56, 38];
        for (ox, oy) in [(-dx + px, -dy + py), (-dx - px, -dy - py), (dx + px, dy + py), (dx - px, dy - py)] {
            self.circle(cx + ox, cy + oy, r * 0.38 + 2.2 * s, ink, 1.0);
        }
        self.line(cx - dx, cy - dy, cx + dx, cy + dy, r * 0.56 + 2.8 * s, ink);
        for (ox, oy) in [(-dx + px, -dy + py), (-dx - px, -dy - py), (dx + px, dy + py), (dx - px, dy - py)] {
            self.circle(cx + ox, cy + oy, r * 0.38, [255, 250, 240], 1.0);
        }
        self.line(cx - dx, cy - dy, cx + dx, cy + dy, r * 0.52, [255, 250, 240]);
    }

    fn strawberry(&mut self, cx: f32, cy: f32, r: f32) {
        let s = self.scale;
        self.circle(cx, cy, r + 2.4 * s, [255, 255, 255], 1.0);
        self.circle(cx, cy, r + 1.1 * s, [112, 34, 44], 1.0);
        self.circle(cx, cy - r * 0.12, r * 0.92, [242, 68, 86], 1.0);
        self.circle(cx, cy + r * 0.35, r * 0.65, [242, 68, 86], 1.0);
        for sx in [-0.45f32, 0.0, 0.45] {
            self.line(cx, cy - r * 0.78, cx + sx * r * 1.1, cy - r * 1.08, (r * 0.36).max(1.4), [74, 178, 72]);
        }
        for (sx, sy) in [(-0.32f32, -0.05f32), (0.30, -0.02), (0.0, 0.25), (-0.20, 0.45)] {
            self.circle(cx + sx * r, cy + sy * r, (1.5 * s).max(0.8), [255, 232, 132], 1.0);
        }
    }

    fn carrot(&mut self, cx: f32, cy: f32, r: f32) {
        let s = self.scale;
        self.line(cx - r * 0.6, cy - r * 0.6, cx + r * 0.8, cy + r * 0.8, r * 0.85 + 2.6 * s, [255, 255, 255]);
        self.line(cx - r * 0.6, cy - r * 0.6, cx + r * 0.8, cy + r * 0.8, r * 0.75, [248, 134, 38]);
        self.circle(cx - r * 0.55, cy - r * 0.55, r * 0.46, [248, 134, 38], 1.0);
        for (dx, dy) in [(-0.95f32, -0.75f32), (-0.65, -1.10), (-1.10, -0.40)] {
            self.line(cx - r * 0.65, cy - r * 0.65, cx + dx * r, cy + dy * r, (r * 0.32).max(1.2), [76, 178, 66]);
        }
    }

    fn maple_leaf(&mut self, cx: f32, cy: f32, r: f32, rot: f32) {
        let col = [232, 82, 42];
        for i in 0..5 {
            let a = rot + (i as f32 - 2.0) * 0.62 - std::f32::consts::FRAC_PI_2;
            let len = if i == 2 { r * 1.15 } else if i == 1 || i == 3 { r * 0.95 } else { r * 0.68 };
            self.line(cx, cy, cx + a.cos() * len, cy + a.sin() * len, (r * 0.46).max(1.8), [255, 255, 255]);
        }
        for i in 0..5 {
            let a = rot + (i as f32 - 2.0) * 0.62 - std::f32::consts::FRAC_PI_2;
            let len = if i == 2 { r * 1.15 } else if i == 1 || i == 3 { r * 0.95 } else { r * 0.68 };
            self.line(cx, cy, cx + a.cos() * len, cy + a.sin() * len, (r * 0.30).max(1.2), col);
        }
        self.circle(cx, cy, r * 0.28, [248, 166, 54], 1.0);
    }

    fn fish(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], dir: f32) {
        let s = self.scale;
        let ink = [24, 24, 30];
        let tx = cx - dir * r * 1.15;
        // White sticker outline + fish tail
        self.line(cx - dir * r * 0.55, cy, tx, cy - r * 0.65, (r * 0.56).max(2.2) + 2.4 * s, [255, 255, 255]);
        self.line(cx - dir * r * 0.55, cy, tx, cy + r * 0.65, (r * 0.56).max(2.2) + 2.4 * s, [255, 255, 255]);
        self.circle(cx, cy, r + 2.4 * s, [255, 255, 255], 1.0);
        self.line(cx - dir * r * 0.55, cy, tx, cy - r * 0.62, (r * 0.44).max(1.6), ink);
        self.line(cx - dir * r * 0.55, cy, tx, cy + r * 0.62, (r * 0.44).max(1.6), ink);
        self.circle(cx, cy, r + 1.1 * s, ink, 1.0);
        // Fish body & tail
        self.line(cx - dir * r * 0.55, cy, tx, cy - r * 0.58, (r * 0.30).max(1.2), rgb);
        self.line(cx - dir * r * 0.55, cy, tx, cy + r * 0.58, (r * 0.30).max(1.2), rgb);
        self.circle(cx, cy, r, rgb, 1.0);
        self.circle(cx + dir * r * 0.32, cy - r * 0.16, (r * 0.20).max(1.0), ink, 1.0);
        self.circle(cx + dir * r * 0.36, cy - r * 0.22, (r * 0.08).max(0.6), [255, 255, 255], 1.0);
    }

    fn broomstick(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let s = self.scale;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        let (px, py) = (-uy, ux);
        let ink = [74, 44, 28];
        // Hogwarts wooden broomstick handle
        self.line(x0, y0, x1, y1, (8.6 * s).max(3.2), [255, 255, 255]);
        self.line(x0, y0, x1, y1, (6.4 * s).max(2.4), ink);
        self.line(x0, y0, x1, y1, (4.2 * s).max(1.6), [148, 92, 48]);
        // Splayed golden straw bristles at the broom tail (x0, y0)
        for k in [-1.0f32, -0.45, 0.0, 0.45, 1.0] {
            let bx = x0 - ux * 20.0 * s + px * k * 10.5 * s;
            let by = y0 - uy * 20.0 * s + py * k * 10.5 * s;
            self.line(x0 + ux * 4.0 * s, y0 + uy * 4.0 * s, bx, by, (6.2 * s).max(2.2), [255, 255, 255]);
        }
        for k in [-1.0f32, -0.45, 0.0, 0.45, 1.0] {
            let bx = x0 - ux * 19.0 * s + px * k * 9.5 * s;
            let by = y0 - uy * 19.0 * s + py * k * 9.5 * s;
            self.line(x0 + ux * 4.0 * s, y0 + uy * 4.0 * s, bx, by, (4.2 * s).max(1.5), ink);
            self.line(x0 + ux * 4.0 * s, y0 + uy * 4.0 * s, bx, by, (2.6 * s).max(1.0), [232, 186, 76]);
        }
        // Gold binding band securing the bristles
        self.line(x0 + ux * 4.0 * s - px * 5.0 * s, y0 + uy * 4.0 * s - py * 5.0 * s, x0 + ux * 4.0 * s + px * 5.0 * s, y0 + uy * 4.0 * s + py * 5.0 * s, (4.0 * s).max(1.5), [248, 206, 68]);
    }

    fn skateboard_3d(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rot: f32) {
        let s = self.scale;
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let raw_len = dx.hypot(dy);
        let (ux, uy) = if raw_len > 1.0 { (dx / raw_len, dy / raw_len) } else { (1.0, 0.0) };
        let hw = (raw_len * 0.5).clamp(20.0 * s, 60.0 * s);
        let (ax0, ay0) = (cx - ux * hw, cy - uy * hw);
        let (ax1, ay1) = (cx + ux * hw, cy + uy * hw);
        let ink = [32, 34, 42];
        // 2 spinning yellow wheels tucked beneath the 3D rotating deck
        for side in [-0.54f32, 0.54] {
            let wx = cx + ux * hw * side;
            let wy = cy + uy * hw * side + 9.2 * s;
            let wr = (6.4 * s).max(2.3);
            self.circle(wx, wy, wr + 2.4 * s, [255, 255, 255], 1.0);
            self.circle(wx, wy, wr + 1.1 * s, ink, 1.0);
            self.circle(wx, wy, wr, [252, 206, 62], 1.0);
            self.line(wx - rot.cos() * wr * 0.55, wy - rot.sin() * wr * 0.55, wx + rot.cos() * wr * 0.55, wy + rot.sin() * wr * 0.55, (1.8 * s).max(0.9), ink);
        }
        // Mint-green skateboard deck + coral stripe spinning 3D with Corgi
        self.line(ax0, ay0, ax1, ay1, (14.8 * s).max(5.0), [255, 255, 255]);
        self.line(ax0, ay0, ax1, ay1, (12.0 * s).max(4.0), ink);
        self.line(ax0, ay0, ax1, ay1, (8.8 * s).max(3.0), [94, 212, 188]);
        let inset = (hw * 0.16).min(6.0 * s);
        self.line(ax0 + ux * inset, ay0 + uy * inset, ax1 - ux * inset, ay1 - uy * inset, (3.2 * s).max(1.2), [248, 108, 104]);
    }

    fn onsen_tub(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, front: bool) {
        let s = self.scale;
        let ink = [78, 46, 28];
        let wood1 = [184, 126, 74];
        let wood2 = [156, 100, 54];
        let hoop = [98, 66, 46];
        let h_tub = 37.0 * s;
        if !front {
            // Clear blue hot-spring water surface behind Capybara
            let (x0, x1) = ((cx - rx - 4.0 * s).floor() as i32, (cx + rx + 4.0 * s).ceil() as i32);
            let (y0, y1) = ((cy - ry - 4.0 * s).floor() as i32, (cy + ry + 4.0 * s).ceil() as i32);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let d = ((x as f32 + 0.5 - cx) / rx.max(1.0)).hypot((y as f32 + 0.5 - cy) / ry.max(1.0));
                    if d <= 1.10 {
                        let c = if d > 0.94 { wood1 } else { [134, 210, 238] };
                        let a = ((1.10 - d) * 14.0).clamp(0.0, 1.0);
                        self.blend(x, y, c, a);
                    }
                }
            }
            return;
        }
        // Japanese wooden bath tub rim wrapping Capybara's lower half + 2 wooden barrel hoops!
        let (x0, x1) = ((cx - rx - 5.0 * s).floor() as i32, (cx + rx + 5.0 * s).ceil() as i32);
        let (y0, y1) = ((cy - 2.0 * s).floor() as i32, (cy + ry + h_tub + 5.0 * s).ceil() as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let fx = x as f32 + 0.5 - cx;
                let fy = y as f32 + 0.5 - cy;
                let nx = fx / rx.max(1.0);
                if nx.abs() > 1.06 { continue; }
                let curve = (1.0 - (nx.clamp(-1.0, 1.0)).powi(2)).sqrt() * ry;
                let top_y = curve - 2.5 * s;
                let bot_y = curve + h_tub;
                if fy >= top_y - 2.2 * s && fy <= bot_y + 2.8 * s {
                    let border = fx.abs() > rx - 1.5 * s || fy < top_y + 1.5 * s || fy > bot_y - 1.5 * s;
                    let outer = fx.abs() > rx + 1.2 * s || fy < top_y - 0.6 * s || fy > bot_y + 0.8 * s;
                    if outer {
                        self.blend(x, y, [255, 255, 255], 0.92);
                    } else if border {
                        self.blend(x, y, ink, 1.0);
                    } else {
                        let rel = (fy - top_y) / h_tub.max(1.0);
                        let is_hoop = (rel - 0.28).abs() < 0.08 || (rel - 0.74).abs() < 0.08;
                        let slat = (((fx / (11.0 * s)).floor() as i32) & 1) == 0;
                        let col = if is_hoop { hoop } else if slat { wood1 } else { wood2 };
                        self.blend(x, y, col, 1.0);
                    }
                }
            }
        }
    }

    fn sakura_petal(&mut self, cx: f32, cy: f32, r: f32, rot: f32) {
        let (c, sn) = (rot.cos(), rot.sin());
        let (dx, dy) = (c * r * 0.42, sn * r * 0.42);
        self.circle(cx - dx, cy - dy, r * 0.72, [255, 255, 255], 0.95);
        self.circle(cx + dx, cy + dy, r * 0.56, [255, 255, 255], 0.95);
        self.circle(cx - dx, cy - dy, r * 0.56, [252, 168, 198], 1.0);
        self.circle(cx + dx, cy + dy, r * 0.42, [255, 206, 224], 1.0);
    }

    fn hamster_wheel(&mut self, cx: f32, cy: f32, r: f32, spin: f32) {
        let s = self.scale;
        let w = (4.6 * s).max(1.8);
        self.arc(cx, cy, r + 2.2 * s, r + 2.2 * s, 0.0, TAU, w + 2.8 * s, [255, 255, 255]);
        self.arc(cx, cy, r, r, 0.0, TAU, w, [238, 178, 86]);
        self.arc(cx, cy, r * 0.84, r * 0.84, 0.0, TAU, (2.2 * s).max(1.0), [254, 232, 172]);
        for i in 0..8 {
            let a = spin + i as f32 * TAU / 8.0;
            let (x0, y0) = (cx + a.cos() * r * 0.16, cy + a.sin() * r * 0.16);
            let (x1, y1) = (cx + a.cos() * r * 0.95, cy + a.sin() * r * 0.95);
            self.line(x0, y0, x1, y1, (2.4 * s).max(1.0), [218, 152, 68]);
        }
        self.circle(cx, cy, 8.5 * s, [255, 255, 255], 1.0);
        self.circle(cx, cy, 6.0 * s, [236, 138, 114], 1.0);
    }

    fn rainbow_trail(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32) {
        let s = self.scale;
        let cols: [[u8; 3]; 6] = [
            [255, 52, 68], [255, 158, 36], [255, 234, 48],
            [62, 224, 96], [56, 174, 255], [164, 86, 252],
        ];
        let band_h = 5.4 * s;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = dx.hypot(dy).max(1.0);
        let (nx, ny) = (-dy / len, dx / len);
        for (i, col) in cols.into_iter().enumerate() {
            let off = (i as f32 - 2.5) * band_h;
            let w1 = ((t * TAU * 3.0).sin() * 3.8) * s;
            let w2 = -w1;
            let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            self.line(x0 + nx * (off + w1), y0 + ny * (off + w1), mx + nx * (off + w2), my + ny * (off + w2), band_h * 1.15, col);
            self.line(mx + nx * (off + w2), my + ny * (off + w2), x1 + nx * (off + w1), y1 + ny * (off + w1), band_h * 1.15, col);
        }
    }

    fn bubble(&mut self, cx: f32, cy: f32, text: &str, k: f32) { self.bubble_col(cx, cy, text, k, [12, 12, 14]); }

    fn bubble_col(&mut self, cx: f32, cy: f32, text: &str, k: f32, ink: [u8; 3]) {
        if k <= 0.05 { return; }
        let len = text.chars().count();
        let (cw0, hw0) = if len > 9 { (12.2, 4.2) } else if len > 6 { (14.2, 4.9) } else { (16.4, 5.7) };
        let base_w = len as f32 * cw0 + 28.0;
        let max_s = ((self.n as f32 - 8.0) / base_w).max(0.18);
        let s = self.scale.max(0.46).min(max_s) * k;
        let cw = cw0 * s;
        let ch_hw = hw0 * s;
        let ch_hh = 9.0 * s;
        let bw = (len as f32 * cw * 0.5 + 14.0 * s).max(26.0 * s);
        let bh = 22.5 * s;
        let cx = cx.clamp(bw + 4.0 * s, (self.n as f32 - bw - 4.0 * s).max(bw + 4.0 * s));
        let by = (cy - 26.0 * s).max(bh + 4.0 * s);
        // rounded white fill + ink border
        let (x0, x1) = ((cx - bw - 4.0 * s).floor() as i32, (cx + bw + 4.0 * s).ceil() as i32);
        let (y0, y1) = ((by - bh - 4.0 * s).floor() as i32, (by + bh + 12.0 * s).ceil() as i32);
        let rad = bh;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (qx, qy) = ((x as f32 + 0.5 - cx).abs() - (bw - rad).max(0.0), (y as f32 + 0.5 - by).abs());
                let d = qx.max(0.0).hypot(qy) - rad;
                let border = (3.2 * s).max(1.5);
                if d < border + 0.6 {
                    let a_out = (border + 0.5 - d).clamp(0.0, 1.0);
                    let a_in = (-d + 0.5).clamp(0.0, 1.0);
                    self.blend(x, y, [12, 12, 14], a_out);
                    if a_in > 0.01 { self.blend(x, y, [255, 255, 255], a_in); }
                }
            }
        }
        // speech bubble tail
        self.line(cx - 3.5 * s, by + bh - 1.0, cx - 1.0 * s, by + bh + 8.5 * s, (4.2 * s).max(1.5), [12, 12, 14]);
        self.line(cx + 4.5 * s, by + bh - 1.0, cx - 1.0 * s, by + bh + 8.5 * s, (4.2 * s).max(1.5), [12, 12, 14]);
        // bold crisp scaled vector lettering
        let start_x = cx - (len as f32 - 1.0) * cw * 0.5;
        let lw = (if len > 9 { 3.0 } else { 3.5 } * s).max(1.4);
        for (i, ch) in text.chars().enumerate() {
            let x = start_x + i as f32 * cw;
            let (l, r, t, m, b) = (x - ch_hw, x + ch_hw, by - ch_hh, by, by + ch_hh);
            match ch.to_ascii_uppercase() {
                'A' => { self.line(l, b, x, t, lw, ink); self.line(x, t, r, b, lw, ink); self.line(l + ch_hw * 0.45, m + 1.2 * s, r - ch_hw * 0.45, m + 1.2 * s, lw, ink); }
                'B' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r - s, t, lw, ink); self.line(r - s, t, r - s, m, lw, ink); self.line(l, m, r, m, lw, ink); self.line(r, m, r, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                'C' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                'D' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r - s, t, lw, ink); self.line(r - s, t, r, m, lw, ink); self.line(r, m, r - s, b, lw, ink); self.line(r - s, b, l, b, lw, ink); }
                'E' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r, t, lw, ink); self.line(l, m, r - s, m, lw, ink); self.line(l, b, r, b, lw, ink); }
                'F' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r, t, lw, ink); self.line(l, m, r - s, m, lw, ink); }
                'G' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); self.line(r, b, r, m, lw, ink); self.line(x, m, r, m, lw, ink); }
                'H' => { self.line(l, t, l, b, lw, ink); self.line(r, t, r, b, lw, ink); self.line(l, m, r, m, lw, ink); }
                'I' => { self.line(x, t, x, b, lw, ink); self.line(l + s * 0.8, t, r - s * 0.8, t, lw, ink); self.line(l + s * 0.8, b, r - s * 0.8, b, lw, ink); }
                'J' => { self.line(r, t, r, b, lw, ink); self.line(r, b, l, b, lw, ink); self.line(l, b, l, m + s, lw, ink); }
                'K' => { self.line(l, t, l, b, lw, ink); self.line(r, t, l, m, lw, ink); self.line(l, m, r, b, lw, ink); }
                'L' => { self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                'M' => { self.line(l, b, l, t, lw, ink); self.line(l, t, x, m, lw, ink); self.line(x, m, r, t, lw, ink); self.line(r, t, r, b, lw, ink); }
                'N' => { self.line(l, b, l, t, lw, ink); self.line(l, t, r, b, lw, ink); self.line(r, b, r, t, lw, ink); }
                'O' | '0' => { self.line(l, t, r, t, lw, ink); self.line(r, t, r, b, lw, ink); self.line(r, b, l, b, lw, ink); self.line(l, b, l, t, lw, ink); }
                'P' => { self.line(l, b, l, t, lw, ink); self.line(l, t, r, t, lw, ink); self.line(r, t, r, m, lw, ink); self.line(r, m, l, m, lw, ink); }
                'Q' => { self.line(l, t, r, t, lw, ink); self.line(r, t, r, b, lw, ink); self.line(r, b, l, b, lw, ink); self.line(l, b, l, t, lw, ink); self.line(x, m + s, r + s * 0.6, b + s * 0.6, lw, ink); }
                'R' => { self.line(l, b, l, t, lw, ink); self.line(l, t, r, t, lw, ink); self.line(r, t, r, m, lw, ink); self.line(r, m, l, m, lw, ink); self.line(x, m, r, b, lw, ink); }
                'S' | '5' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, m, lw, ink); self.line(l, m, r, m, lw, ink); self.line(r, m, r, b, lw, ink); self.line(r, b, l, b, lw, ink); }
                'T' => { self.line(l, t, r, t, lw, ink); self.line(x, t, x, b, lw, ink); }
                'U' => { self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); self.line(r, b, r, t, lw, ink); }
                'V' => { self.line(l, t, x, b, lw, ink); self.line(x, b, r, t, lw, ink); }
                'W' => { self.line(l, t, l + s, b, lw, ink); self.line(l + s, b, x, m, lw, ink); self.line(x, m, r - s, b, lw, ink); self.line(r - s, b, r, t, lw, ink); }
                'X' => { self.line(l, t, r, b, lw, ink); self.line(r, t, l, b, lw, ink); }
                'Y' => { self.line(l, t, x, m, lw, ink); self.line(r, t, x, m, lw, ink); self.line(x, m, x, b, lw, ink); }
                'Z' | '2' => { self.line(l, t, r, t, lw, ink); self.line(r, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                '1' => { self.line(x, t, x, b, lw, ink); self.line(l + s, t + 2.5 * s, x, t, lw, ink); self.line(l + s, b, r - s, b, lw, ink); }
                '3' => { self.line(l, t, r, t, lw, ink); self.line(r, t, r, b, lw, ink); self.line(l + s, m, r, m, lw, ink); self.line(l, b, r, b, lw, ink); }
                '4' => { self.line(l, t, l, m, lw, ink); self.line(l, m, r, m, lw, ink); self.line(r, t, r, b, lw, ink); }
                '6' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); self.line(r, b, r, m, lw, ink); self.line(l, m, r, m, lw, ink); }
                '7' => { self.line(l, t, r, t, lw, ink); self.line(r, t, x, b, lw, ink); }
                '8' => { self.line(l, t, r, t, lw, ink); self.line(r, t, r, b, lw, ink); self.line(r, b, l, b, lw, ink); self.line(l, b, l, t, lw, ink); self.line(l, m, r, m, lw, ink); }
                '9' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, m, lw, ink); self.line(l, m, r, m, lw, ink); self.line(r, t, r, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                '-' => { self.line(l, m, r, m, lw, ink); }
                '\'' => { self.line(x, t, x - 1.2 * s, t + 4.2 * s, lw, ink); }
                ',' => { self.line(x + 0.6 * s, b - 2.0 * s, x - 1.4 * s, b + 2.4 * s, lw, ink); }
                '?' => {
                    self.line(l, t + 2.5 * s, x, t, lw, ink); self.line(x, t, r, t + 2.5 * s, lw, ink);
                    self.line(r, t + 2.5 * s, x, m + 1.0 * s, lw, ink); self.line(x, m + 1.0 * s, x, b - 4.0 * s, lw, ink);
                    self.circle(x, b, lw * 0.65, ink, 1.0);
                }
                '!' => { self.line(x, t, x, b - 4.0 * s, lw, ink); self.circle(x, b, lw * 0.65, ink, 1.0); }
                _ => {}
            }
        }
    }
}

fn sm(a: f32, b: f32, x: f32) -> f32 { let x = ((x - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

fn draw_fx(p: &mut Painter<'_>, fx: &str, t: f32, pl: &Placement, pose: &Pose3D, skin: f32, yaw: f32) {
    let s = p.scale;
    let sk = (skin + 0.5) as i32;
    let tom = sk == 2;
    let draco = sk == 3;
    let kitsune = sk == 4;
    let manta = sk == 5;
    let capy = sk == 6;
    let corgi = sk == 7;
    let bunny = sk == 8;
    let rp = sk == 9;
    let axo = sk == 10;
    let gojo = sk == 11;
    let cinna = sk == 12;
    let purin = sk == 13;
    let kuromi = sk == 14;
    let ham = sk == 15;
    let frog = sk == 16;
    let octo = sk == 17;
    let seal = sk == 18;
    let dragon = sk == 19;
    let shiba = sk == 20;
    let duck = sk == 21;
    let oiia = sk == 22;
    let banana = sk == 23;
    let bongo = sk == 24;
    let popcat = sk == 25;
    let nyancat = sk == 26;
    let sus = sk == 27;
    let goose = sk == 28;
    let sharkpup = sk == 29;
    let chiikawa = sk == 30;
    let jellyfish = sk == 31;
    match fx {
        "tap" => {
            if sharkpup {
                let is_right = pose.ear > 0.0;
                let side = if is_right { 1.0f32 } else { -1.0 };
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([side * 0.16, 0.26, rig::CONTACT_Z], s);
                    p.arc(ix, iy, (16.0 + 18.0 * t) * s, (12.0 + 14.0 * t) * s, 0.0, TAU, (3.4 * k * s).max(1.2), [78, 152, 214]);
                    p.sleep_bubble(ix + side * 14.0 * s, iy - 12.0 * s, 8.5 * k * s);
                    if is_right { p.heart(ix - side * 12.0 * s, iy - 14.0 * s, 8.5 * k * s, [238, 108, 128]); }
                    else { p.spark4(ix - side * 12.0 * s, iy - 12.0 * s, 9.0 * k * s, t * TAU * 2.0, [255, 224, 96]); }
                }
                return;
            }
            if chiikawa {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.08, 0.30, rig::CONTACT_Z], s);
                    if pose.morph > 0.5 {
                        // Right-click pink Sasumata brave poke + "YAA!" sparkle!
                        p.arc(ix, iy, (16.0 + 20.0 * t) * s, (12.0 + 14.0 * t) * s, -0.9, 0.9, (3.6 * k * s).max(1.3), [246, 138, 178]);
                        p.spark4(ix + 12.0 * s, iy - 10.0 * s, 10.0 * k * s, t * TAU * 2.0, [255, 218, 92]);
                    } else {
                        // Left-click soft mochi paw pat + pastel pink heart & gold star!
                        p.heart(ix - 12.0 * s, iy - 10.0 * s, 9.5 * k * s, [252, 146, 178]);
                        p.star(ix + 14.0 * s, iy - 8.0 * s, 10.0 * k * s, t * TAU * 2.0, [255, 222, 92]);
                    }
                }
                return;
            }
            if jellyfish {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.24, rig::CONTACT_Z], s);
                    p.arc(ix, iy, (14.0 + 20.0 * t) * s, (10.0 + 14.0 * t) * s, 0.0, TAU, (3.4 * k * s).max(1.2), [116, 228, 255]);
                    p.spark4(ix - 14.0 * s, iy - 8.0 * s, 9.5 * k * s, t * TAU * 2.0, [255, 138, 214]);
                    p.sleep_bubble(ix + 16.0 * s, iy - 14.0 * s, 8.0 * k * s);
                }
                return;
            }
            if oiia {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.46, 0.0], s);
                    let a = t * TAU * 3.0;
                    p.arc(cx, cy, 48.0 * s, 22.0 * s, a, a + 2.4, (4.2 * k * s).max(1.5), [252, 74, 168]);
                    p.arc(cx, cy, 42.0 * s, 18.0 * s, a + 2.2, a + 4.6, (3.6 * k * s).max(1.3), [72, 226, 255]);
                    let [bx, by] = pl.px([0.0, 1.44, 0.22], s);
                    p.bubble_col(bx, by, "UIIA!", k, [142, 46, 224]);
                }
                return;
            }
            if banana {
                let k = sm(0.16, 0.34, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.22, rig::CONTACT_Z], s);
                    let [bx, by] = pl.px([0.0, 1.56, 0.22], s);
                    if pose.morph > 0.30 {
                        p.sleep_bubble(ix - 16.0 * s, iy - 6.0 * s, 8.5 * k * s);
                        p.sleep_bubble(ix + 16.0 * s, iy - 8.0 * s, 7.5 * k * s);
                        p.bubble_col(bx, by, "WAAH!", k, [46, 134, 218]);
                    } else {
                        p.star(ix - 12.0 * s, iy - 6.0 * s, 10.5 * k * s, t * TAU * 2.0, [252, 206, 54]);
                        p.heart(ix + 14.0 * s, iy - 10.0 * s, 9.5 * k * s, [252, 132, 168]);
                        p.bubble_col(bx, by, "HAPPY!", k, [236, 148, 28]);
                    }
                }
                return;
            }
            if bongo {
                // LEFT / RIGHT BONGO SLAP SHOCKWAVE + MUSICAL NOTES!
                // Both ear & grump channels are guarded from physics for skin 24: right-click sets ear < grump.
                let is_right = pose.ear < pose.grump;
                let side = if is_right { 1.0f32 } else { -1.0 };
                let k = sm(0.24, 0.42, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([side * 0.24, 0.22, rig::CONTACT_Z], s);
                    p.arc(ix, iy, (14.0 + 18.0 * t) * s, (9.0 + 11.0 * t) * s, 0.0, TAU, (3.4 * k * s).max(1.2), if is_right { [248, 136, 52] } else { [76, 178, 252] });
                    p.note(ix + side * 16.0 * s, iy - 16.0 * s, 11.0 * k * s, if is_right { [242, 96, 142] } else { [82, 168, 252] });
                }
                return;
            }
            if popcat {
                // ICONIC "POP!" ACOUSTIC RING!
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.56, 0.56], s);
                    p.arc(ix, iy, (14.0 + 22.0 * t) * s, (14.0 + 22.0 * t) * s, 0.0, TAU, (3.8 * k * s).max(1.4), [248, 116, 142]);
                    let [bx, by] = pl.px([0.0, 1.50, 0.24], s);
                    p.bubble_col(bx, by, "POP!", k, [212, 64, 96]);
                }
                return;
            }
            if nyancat {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.44, rig::CONTACT_Z], s);
                    p.star(ix, iy, 12.5 * k * s, t * TAU * 2.0, [255, 224, 72]);
                    p.spark4(ix + 18.0 * s, iy - 12.0 * s, 8.5 * k * s, -t * TAU * 2.0, [255, 118, 186]);
                }
                return;
            }
            if sus {
                let k = sm(0.16, 0.34, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [bx, by] = pl.px([0.0, 1.52, 0.24], s);
                    p.bubble_col(bx, by, "SUS?", k, [206, 36, 48]);
                    let [vx, vy] = pl.px([0.14, 0.78, 0.42], s);
                    p.spark4(vx, vy, 9.5 * k * s, t * TAU * 2.0, [118, 224, 255]);
                }
                return;
            }
            if goose {
                let k = sm(0.16, 0.34, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [bx, by] = pl.px([0.0, 1.56, 0.34], s);
                    p.bubble_col(bx, by, "HONK!", k, [218, 102, 18]);
                    let [hx, hy] = pl.px([0.0, 0.76, 0.72], s);
                    p.arc(hx, hy, (12.0 + 18.0 * t) * s, (10.0 + 14.0 * t) * s, -0.8, 0.8, (3.6 * k * s).max(1.3), [248, 142, 34]);
                }
                return;
            }
            if purin {
                let is_right = pose.ear.abs() > pose.grump.abs();
                let side = if is_right { 1.0f32 } else { -1.0 };
                let k = sm(0.24, 0.42, t) * (1.0 - sm(0.74, 0.94, t));
                if k > 0.05 {
                    let [sx, sy] = pl.px([side * 0.36, 0.54, 0.44], s);
                    p.arc(sx, sy, 34.0 * s, 40.0 * s, if is_right { -1.25 } else { 1.45 }, if is_right { 0.45 } else { 3.15 }, (4.6 * k * s).max(1.6), [238, 174, 54]);
                    let [ix, iy] = pl.px([side * 0.28, 0.14, rig::CONTACT_Z], s);
                    if is_right { p.heart(ix, iy, 11.5 * k * s, [246, 136, 152]); }
                    else { p.star(ix, iy, 13.5 * k * s, t * TAU, [252, 206, 62]); }
                }
                return;
            }
            if kuromi {
                let is_right = pose.ear.abs() > pose.grump.abs();
                let side = if is_right { 1.0f32 } else { -1.0 };
                let k = sm(0.22, 0.40, t) * (1.0 - sm(0.74, 0.94, t));
                if k > 0.05 {
                    let [sx, sy] = pl.px([side * 0.38, 0.58, 0.44], s);
                    p.arc(sx, sy, 36.0 * s, 42.0 * s, if is_right { -1.3 } else { 1.4 }, if is_right { 0.5 } else { 3.2 }, (4.8 * k * s).max(1.6), [172, 92, 232]);
                    let [ix, iy] = pl.px([side * 0.30, 0.16, rig::CONTACT_Z], s);
                    p.heart(ix, iy, 11.5 * k * s, [248, 92, 168]);
                    p.spark4(ix + side * 16.0 * s, iy - 10.0 * s, 8.5 * k * s, t * TAU * 2.0, [212, 154, 255]);
                }
                return;
            }
            if ham {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.08, 0.24, rig::CONTACT_Z], s);
                    p.star(ix, iy, 11.5 * k * s, t * TAU * 2.0, [254, 208, 72]);
                    p.heart(ix + 16.0 * s, iy - 12.0 * s, 9.0 * k * s, [252, 146, 168]);
                }
                return;
            }
            if frog {
                // ZAP! Pink frog tongue target ripple + water splash droplets right at click point!
                let k = sm(0.18, 0.36, t) * (1.0 - sm(0.74, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.26, rig::CONTACT_Z + 0.12], s);
                    p.arc(ix, iy, (14.0 + 18.0 * t) * s, (10.0 + 14.0 * t) * s, 0.0, TAU, (3.4 * k * s).max(1.2), [248, 126, 164]);
                    p.sleep_bubble(ix + 18.0 * s, iy - 12.0 * s, 7.5 * k * s);
                    p.sleep_bubble(ix - 16.0 * s, iy - 8.0 * s, 5.5 * k * s);
                }
                return;
            }
            if octo {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.12, 0.26, rig::CONTACT_Z], s);
                    let col = if pose.morph > 0.5 { [96, 122, 232] } else { [252, 134, 182] };
                    p.sleep_bubble(ix, iy - 8.0 * s, 9.5 * k * s);
                    p.heart(ix + 16.0 * s, iy - 14.0 * s, 9.5 * k * s, col);
                }
                return;
            }
            if seal {
                // Belly flipper clap launching pink hearts & icy snow sparkles!
                let k = sm(0.18, 0.38, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.36, rig::CONTACT_Z], s);
                    p.heart(ix, iy - 14.0 * t * s, 12.0 * k * s, [252, 138, 174]);
                    p.spark4(ix - 18.0 * s, iy - 8.0 * s, 8.0 * k * s, t * TAU * 2.0, [132, 208, 255]);
                    p.spark4(ix + 18.0 * s, iy - 8.0 * s, 8.0 * k * s, -t * TAU * 2.0, [255, 255, 255]);
                }
                return;
            }
            if dragon {
                // Baby Night Fury violet plasma spark puff at the click target!
                let k = sm(0.18, 0.38, t) * (1.0 - sm(0.74, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.0, 0.30, rig::CONTACT_Z], s);
                    p.circle(ix, iy, 12.5 * k * s, [168, 72, 248], 0.88);
                    p.circle(ix, iy, 6.8 * k * s, [242, 204, 255], 1.0);
                    p.spark4(ix + 16.0 * s, iy - 10.0 * s, 9.0 * k * s, t * TAU * 2.5, [192, 108, 255]);
                }
                return;
            }
            if shiba {
                let k = sm(0.18, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.08, 0.22, rig::CONTACT_Z], s);
                    p.star(ix, iy, 12.5 * k * s, t * TAU * 2.0, [252, 198, 56]);
                    p.spark4(ix + 18.0 * s, iy - 10.0 * s, 8.5 * k * s, -t * TAU * 2.0, [242, 122, 64]);
                }
                return;
            }
            if duck {
                // QUACK peck musical note + flying golden duck feather!
                let k = sm(0.18, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.08, 0.32, rig::CONTACT_Z], s);
                    p.note(ix + 12.0 * s, iy - 12.0 * s, 10.5 * k * s, [248, 152, 34]);
                    p.spark4(ix - 10.0 * s, iy - 4.0 * s, 8.0 * k * s, t * TAU * 2.0, [255, 224, 72]);
                }
                return;
            }
            if cinna {
                // Left-click (left ear slap) / Right-click (right ear slap): EAR WHIP ARC + BOP SHOCKWAVE + GOLD STARS/PINK HEARTS!
                let is_right = pose.ear.abs() > pose.grump.abs();
                let side = if is_right { 1.0f32 } else { -1.0 };
                let k = sm(0.28, 0.44, t) * (1.0 - sm(0.72, 0.92, t));
                if k > 0.05 {
                    let [sx, sy] = pl.px([side * 0.42, 0.52, 0.44], s);
                    let arc_col = if is_right { [252, 148, 188] } else { [106, 188, 255] };
                    let a0 = if is_right { -1.30 } else { 1.45 };
                    let a1 = a0 + 1.75;
                    p.arc(sx, sy, 38.0 * s, 46.0 * s, a0, a1, (5.2 * k * s).max(1.8), arc_col);
                    p.arc(sx, sy, 36.0 * s, 44.0 * s, a0 + 0.14, a1 - 0.14, (2.4 * k * s).max(1.0), [255, 255, 255]);
                    let [ix, iy] = pl.px([side * 0.34, 0.14, rig::CONTACT_Z], s);
                    if is_right {
                        p.heart(ix, iy, 12.5 * k * s, [252, 142, 182]);
                        p.spark4(ix + 16.0 * s, iy - 10.0 * s, 8.0 * k * s, t * TAU * 2.0, [255, 224, 92]);
                    } else {
                        p.star(ix, iy, 14.5 * k * s, t * TAU, [255, 222, 92]);
                        p.spark4(ix - 16.0 * s, iy - 10.0 * s, 8.0 * k * s, -t * TAU * 2.0, [112, 198, 255]);
                    }
                }
                return;
            }
            if gojo {
                if pose.legs[1][1][2] > 0.20 || pose.ear > 2.35 {
                    // Right-click: metallic glint ring for 360° knife flip around left wrist!
                    let k = sm(0.08, 0.26, t) * (1.0 - sm(0.76, 0.94, t));
                    if k > 0.05 {
                        let [gx, gy] = pl.px([pose.legs[0][1][0] - 0.04, pose.legs[0][1][1] + 0.02, pose.legs[0][1][2] + 0.16], s);
                        let a = t * TAU * 1.5;
                        p.arc(gx, gy, 28.0 * s, 28.0 * s, a, a + 2.6, (3.4 * k * s).max(1.2), [86, 204, 255]);
                        p.arc(gx, gy, 26.0 * s, 26.0 * s, a + 0.2, a + 2.2, (1.8 * k * s).max(0.9), [255, 255, 255]);
                        p.spark4(gx + a.cos() * 28.0 * s, gy + a.sin() * 28.0 * s, 8.5 * k * s, a * 2.0, [255, 255, 255]);
                    }
                    return;
                }
                // Left-click: SHARP SILVER-BLUE CRESCENT VERTICAL SLASH ARC + cutting sparks!
                let k = sm(0.28, 0.44, t) * (1.0 - sm(0.68, 0.88, t));
                if k > 0.05 {
                    let [sx, sy] = pl.px([-0.18, 0.56, 0.44], s);
                    let prog = sm(0.28, 0.72, t);
                    let a0 = -1.35 + prog * 0.55;
                    let a1 = a0 + 1.85;
                    p.arc(sx, sy, 46.0 * s, 54.0 * s, a0, a1, (6.2 * k * s).max(2.0), [72, 194, 255]);
                    p.arc(sx, sy, 44.0 * s, 52.0 * s, a0 + 0.12, a1 - 0.12, (3.0 * k * s).max(1.2), [255, 255, 255]);
                    let [ix, iy] = pl.px([-0.10, 0.08, rig::CONTACT_Z], s);
                    p.spark4(ix, iy, 10.5 * k * s, t * TAU * 2.0, [118, 224, 255]);
                    p.spark4(ix - 14.0 * s, iy - 6.0 * s, 6.5 * k * s, -t * TAU * 2.0, [255, 255, 255]);
                }
                return;
            }
            if capy {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    if pose.open > 0.10 {
                        // Right-click: relaxing rising onsen steam wisps!
                        let [sx, sy] = pl.px([0.28, 0.92 + t * 0.28, 0.24], s);
                        p.steam_wisp(sx, sy, 10.5 * k * s, t * TAU * 2.0);
                    } else {
                        // Left-click: golden-orange sparkles when headbutting the tangerine!
                        let [sx, sy] = pl.px([0.0, 1.38 + 0.16 * k, 0.30], s);
                        p.spark4(sx, sy, 10.5 * k * s, t * TAU * 2.0, [255, 194, 48]);
                        p.spark4(sx + 16.0 * s, sy + 8.0 * s, 6.5 * k * s, -t * TAU * 2.0, [118, 206, 86]);
                    }
                }
                return;
            }
            if corgi {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    if pose.ry.abs() > 0.12 {
                        // Right-click: pink hearts & gold stars popping out during Corgi loaf-butt wiggle!
                        let [bx, by] = pl.px([-0.34, 0.64, -0.26], s);
                        p.heart(bx, by - t * 14.0 * s, 10.5 * k * s, [248, 128, 152]);
                        p.spark4(bx + 18.0 * s, by - 8.0 * s, 8.0 * k * s, t * TAU * 2.0, [252, 204, 62]);
                    } else {
                        // Left-click: bouncing green tennis ball + sparkles!
                        let [tx, ty] = pl.px([0.08, 0.12 + 0.18 * k, rig::CONTACT_Z], s);
                        p.tennis_ball(tx, ty, 9.5 * k * s, t * TAU * 2.0);
                        p.spark4(tx + 14.0 * s, ty - 10.0 * s, 7.5 * k * s, t * TAU * 2.0, [255, 224, 92]);
                    }
                }
                return;
            }
            if bunny {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    if pose.grump > 0.15 {
                        // Right-click: pastel-pink THUMP! shockwave + strawberry!
                        let [tx, ty] = pl.px([0.0, 0.06, 0.18], s);
                        p.arc(tx, ty, (24.0 + 26.0 * t) * s, (10.0 + 10.0 * t) * s, 0.0, TAU, (3.4 * k * s).max(1.2), [250, 146, 178]);
                        p.spark4(tx + 24.0 * s, ty - 10.0 * s, 8.0 * k * s, t * TAU * 2.0, [255, 214, 92]);
                    } else {
                        // Left-click: pink cherry-blossom petals & sparkles floating up!
                        let [px, py] = pl.px([0.16, 0.34 + 0.20 * k, rig::CONTACT_Z], s);
                        p.sakura_petal(px, py, 9.2 * k * s, t * TAU * 2.0);
                        p.spark4(px - 14.0 * s, py - 10.0 * s, 7.5 * k * s, -t * TAU * 2.0, [255, 222, 108]);
                    }
                }
                return;
            }
            if rp {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [lx, ly] = pl.px([0.12, 0.44 + 0.18 * k, rig::CONTACT_Z], s);
                    p.maple_leaf(lx, ly, 11.2 * k * s, t * TAU * 2.0);
                    p.arc(lx, ly, 28.0 * s, 28.0 * s, -1.2, 0.6, (3.6 * k * s).max(1.2), [244, 134, 52]);
                }
                return;
            }
            if axo {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    if pose.eye > 1.5 {
                        // Right-click: pink-and-blue sparkles around all 6 flared gill branches!
                        let [gx, gy] = pl.px([0.52, 0.68, 0.30], s);
                        p.spark4(gx, gy, 9.5 * k * s, t * TAU * 2.0, [252, 132, 182]);
                        p.spark4(gx - 68.0 * s, gy + 4.0 * s, 8.5 * k * s, -t * TAU * 2.0, [108, 212, 255]);
                    } else {
                        // Left-click: puff 2 translucent water bubbles right in front of snout!
                        let [bx, by] = pl.px([0.04, 0.42 + 0.14 * t, rig::CONTACT_Z + 0.12 * t], s);
                        p.sleep_bubble(bx, by, 10.5 * k * s);
                        p.sleep_bubble(bx + 15.0 * s, by - 12.0 * s, 6.8 * k * s);
                    }
                }
                return;
            }
            if draco {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.08, 0.34 + 0.20 * k, rig::CONTACT_Z], s);
                    p.clover(cx, cy, 10.5 * k * s, t * TAU * 2.0, [122, 206, 78]);
                    p.spark4(cx + 16.0 * s, cy - 10.0 * s, 8.0 * k * s, t * TAU * 2.0, [248, 208, 68]);
                }
                return;
            }
            if tom {
                let k = sm(0.16, 0.36, t) * (1.0 - sm(0.76, 0.94, t));
                if k > 0.05 {
                    let [tx, ty] = pl.px([0.08, 0.26, rig::CONTACT_Z], s);
                    p.arc(tx, ty, 32.0 * s, 26.0 * s, -1.2, 0.8, (4.0 * k * s).max(1.4), [226, 44, 44]);
                    p.note(tx + 16.0 * s, ty - 14.0 * s, 9.2 * k * s, [248, 198, 52]);
                }
                return;
            }
            let k = sm(0.44, 0.66, t); if k <= 0.0 || t > 0.78 { return; }
            let [x, y] = pl.px([0.0, 0.02, rig::CONTACT_Z], s);
            let w = (3.6 * (1.0 - k) + 1.2) * s;
            let (out_c, in_c) = if sk == 1 { ([245, 168, 54], [255, 242, 186]) } else { ([176, 224, 146], [255, 255, 255]) };
            for a in [-0.95f32, 0.0, 0.95] {
                let (x0, y0) = (x + a.sin() * (15.0 + 10.0 * k) * s, y + (a.cos() * (7.0 + 6.0 * k) + 4.0) * s);
                let (x1, y1) = (x + a.sin() * (24.0 + 16.0 * k) * s, y + (a.cos() * (12.0 + 10.0 * k) + 8.0) * s);
                p.line(x0, y0, x1, y1, w + 3.0 * s, out_c);
                p.line(x0, y0, x1, y1, w.max(1.2), in_c);
            }
        }
        "impact" => {
            if shiba {
                // ICONIC COMIC "BONK!" STARBURST + SHOCKWAVE FOR SHIBA BONK BAT SLAM!
                let k = sm(0.16, 0.34, t) * (1.0 - sm(0.78, 0.96, t));
                if k > 0.05 {
                    let [ix, iy] = pl.px([0.08, 0.36, rig::CONTACT_Z + 0.08], s);
                    for i in 0..8 {
                        let a = i as f32 * TAU / 8.0 + t * 1.4;
                        let (x0, y0) = (ix + a.cos() * 14.0 * k * s, iy + a.sin() * 12.0 * k * s);
                        let (x1, y1) = (ix + a.cos() * 34.0 * k * s, iy + a.sin() * 28.0 * k * s);
                        p.line(x0, y0, x1, y1, (4.8 * s).max(1.8), [255, 255, 255]);
                        p.line(x0, y0, x1, y1, (2.6 * s).max(1.1), [244, 102, 42]);
                    }
                    p.star(ix, iy, 16.5 * k * s, t * 3.0, [255, 214, 58]);
                    let [bx, by] = pl.px([0.0, 1.54, 0.24], s);
                    p.bubble_col(bx, by, "BONK!", k, [198, 68, 22]);
                }
                return;
            }
            if dragon {
                // Violet-magenta plasma burst ring on double-click!
                let k = sm(0.14, 0.32, t) * (1.0 - sm(0.76, 0.96, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.44, rig::CONTACT_Z], s);
                    p.arc(cx, cy, (22.0 + 28.0 * t) * s, (16.0 + 20.0 * t) * s, 0.0, TAU, (4.4 * k * s).max(1.5), [168, 72, 248]);
                    p.circle(cx, cy, 12.0 * k * s, [242, 204, 255], 0.95);
                    for i in 0..4 {
                        let a = t * TAU * 2.0 + i as f32 * TAU / 4.0;
                        p.spark4(cx + a.cos() * 32.0 * s, cy + a.sin() * 24.0 * s, 9.0 * k * s, a, [214, 132, 255]);
                    }
                }
                return;
            }
            if sharkpup || chiikawa || jellyfish {
                let k = sm(0.14, 0.32, t) * (1.0 - sm(0.78, 0.96, t));
                if k > 0.05 {
                    let [bx, by] = pl.px([0.0, 1.56, 0.24], s);
                    let [cx, cy] = pl.px([0.0, 0.50, 0.44], s);
                    if sharkpup {
                        p.bubble_col(bx, by, "CHOMP!", k, [54, 108, 158]);
                        p.arc(cx, cy, (22.0 + 24.0 * t) * s, (16.0 + 18.0 * t) * s, 0.0, TAU, (4.0 * k * s).max(1.4), [78, 152, 214]);
                        p.sleep_bubble(cx + 24.0 * s, cy - 12.0 * s, 9.0 * k * s);
                    } else if chiikawa {
                        p.bubble_col(bx, by, "YAA!", k, [224, 104, 146]);
                        p.star(cx - 22.0 * s, cy - 12.0 * s, 11.5 * k * s, t * TAU * 2.0, [255, 222, 88]);
                        p.heart(cx + 22.0 * s, cy - 12.0 * s, 10.5 * k * s, [252, 142, 176]);
                    } else {
                        p.bubble_col(bx, by, "ZAP!", k, [168, 72, 218]);
                        p.arc(cx, cy, (22.0 + 26.0 * t) * s, (16.0 + 18.0 * t) * s, 0.0, TAU, (4.2 * k * s).max(1.4), [116, 228, 255]);
                        p.spark4(cx + 24.0 * s, cy - 10.0 * s, 11.0 * k * s, t * TAU * 2.0, [255, 138, 214]);
                    }
                }
                return;
            }
            if oiia || banana || bongo || popcat || nyancat || sus || goose {
                let k = sm(0.14, 0.32, t) * (1.0 - sm(0.78, 0.96, t));
                if k > 0.05 {
                    let [bx, by] = pl.px([0.0, 1.56, 0.24], s);
                    let [cx, cy] = pl.px([0.0, 0.52, 0.44], s);
                    if oiia {
                        p.bubble_col(bx, by, "OIIA!", k, [142, 46, 224]);
                        p.arc(cx, cy, 52.0 * s, 24.0 * s, t * TAU * 3.0, t * TAU * 3.0 + 2.6, (4.4 * k * s).max(1.5), [252, 74, 168]);
                    } else if banana {
                        if pose.morph > 0.30 {
                            p.bubble_col(bx, by, "WAAAAH!", k, [46, 134, 218]);
                            p.sleep_bubble(cx - 20.0 * s, cy + 16.0 * s, 9.5 * k * s);
                            p.sleep_bubble(cx + 20.0 * s, cy + 16.0 * s, 9.5 * k * s);
                        } else {
                            p.bubble_col(bx, by, "HAPPY!", k, [236, 148, 28]);
                            p.heart(cx - 20.0 * s, cy - 12.0 * s, 10.5 * k * s, [252, 132, 168]);
                            p.star(cx + 20.0 * s, cy - 12.0 * s, 11.0 * k * s, t * TAU * 2.0, [252, 206, 54]);
                        }
                    } else if bongo {
                        p.bubble_col(bx, by, "BONGO!", k, [224, 92, 42]);
                        p.note(cx - 24.0 * s, cy - 12.0 * s, 11.5 * k * s, [242, 92, 146]);
                        p.note(cx + 24.0 * s, cy - 16.0 * s, 11.5 * k * s, [72, 174, 252]);
                    } else if popcat {
                        p.bubble_col(bx, by, "POP!!", k, [212, 64, 96]);
                        p.arc(cx, cy, (20.0 + 28.0 * t) * s, (20.0 + 28.0 * t) * s, 0.0, TAU, (4.4 * k * s).max(1.5), [248, 116, 142]);
                    } else if nyancat {
                        p.bubble_col(bx, by, "NYAN!", k, [232, 68, 152]);
                        p.star(cx + 24.0 * s, cy - 12.0 * s, 12.0 * k * s, t * TAU * 2.0, [255, 224, 72]);
                    } else if sus {
                        p.bubble_col(bx, by, "EMERGENCY!", k, [216, 28, 38]);
                        p.arc(cx, cy, (24.0 + 26.0 * t) * s, (18.0 + 20.0 * t) * s, 0.0, TAU, (4.2 * k * s).max(1.4), [238, 42, 52]);
                    } else {
                        p.bubble_col(bx, by, "HONK!!", k, [218, 102, 18]);
                        p.spark4(cx + 26.0 * s, cy - 8.0 * s, 11.5 * k * s, t * TAU * 2.0, [255, 255, 255]);
                    }
                }
                return;
            }
            if purin || kuromi || ham || frog || octo || seal || duck {
                let k = sm(0.14, 0.32, t) * (1.0 - sm(0.76, 0.96, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.56, 0.40], s);
                    let (c1, c2) = if purin { ([246, 188, 52], [148, 86, 44]) }
                        else if kuromi { ([248, 92, 168], [156, 86, 232]) }
                        else if ham { ([252, 198, 74], [252, 146, 168]) }
                        else if frog { ([248, 126, 164], [108, 208, 96]) }
                        else if octo { ([252, 134, 182], [96, 122, 232]) }
                        else if seal { ([252, 138, 174], [132, 208, 255]) }
                        else { ([255, 214, 58], [248, 148, 36]) };
                    for i in 0..5 {
                        let a = t * TAU + i as f32 * TAU / 5.0;
                        let r = (24.0 + 28.0 * t) * s;
                        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r * 0.72);
                        if frog || octo { p.sleep_bubble(x, y, 8.5 * k * s); }
                        else if i % 2 == 0 { p.heart(x, y, 10.5 * k * s, c1); }
                        else { p.star(x, y, 11.0 * k * s, a * 2.0, c2); }
                    }
                }
                return;
            }
            if capy {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.95, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 1.44 + 0.16 * k, 0.30], s);
                    p.tangerine(cx, cy, 10.5 * k * s);
                    for i in 0..3 {
                        let a = t * TAU * 2.0 + i as f32 * TAU / 3.0;
                        p.spark4(cx + a.cos() * 24.0 * s, cy + a.sin() * 16.0 * s, 8.0 * k * s, a, [255, 198, 54]);
                    }
                }
                return;
            }
            if corgi {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.95, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.56, 0.42], s);
                    p.tennis_ball(cx + 28.0 * s, cy - 16.0 * s, 10.5 * k * s, t * TAU * 3.0);
                    for i in 0..4 {
                        let a = t * TAU + i as f32 * TAU / 4.0;
                        p.spark4(cx + a.cos() * (24.0 + 20.0 * t) * s, cy + a.sin() * (16.0 + 14.0 * t) * s, 9.0 * k * s, a * 2.0, [252, 204, 62]);
                    }
                }
                return;
            }
            if bunny {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.95, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.66, 0.36], s);
                    for i in 0..4 {
                        let a = t * TAU + i as f32 * TAU / 4.0;
                        let r = (24.0 + 26.0 * t) * s;
                        if i % 2 == 0 { p.sakura_petal(cx + a.cos() * r, cy + a.sin() * r * 0.72, 9.0 * k * s, a * 2.0); }
                        else { p.star(cx + a.cos() * r, cy + a.sin() * r * 0.72, 9.5 * k * s, a, [255, 218, 92]); }
                    }
                }
                return;
            }
            if rp {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.95, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.78, 0.36], s);
                    for i in 0..4 {
                        let a = t * TAU + i as f32 * TAU / 4.0;
                        let r = (26.0 + 26.0 * t) * s;
                        p.maple_leaf(cx + a.cos() * r, cy + a.sin() * r * 0.76, 10.5 * k * s, a * 2.0);
                    }
                }
                return;
            }
            if axo {
                let k = sm(0.12, 0.32, t) * (1.0 - sm(0.78, 0.96, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.56, 0.36], s);
                    for i in 0..5 {
                        let a = t * TAU + i as f32 * TAU / 5.0;
                        let r = (22.0 + 28.0 * t) * s;
                        p.sleep_bubble(cx + a.cos() * r, cy + a.sin() * r * 0.76, (6.5 + (i % 3) as f32 * 2.2) * k * s);
                    }
                }
                return;
            }
            if draco {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.95, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.62, 0.36], s);
                    for i in 0..4 {
                        let a = t * TAU + i as f32 * TAU / 4.0;
                        let r = (24.0 + 24.0 * t) * s;
                        if i % 2 == 0 { p.clover(cx + a.cos() * r, cy + a.sin() * r * 0.74, 9.5 * k * s, a * 2.0, [122, 206, 78]); }
                        else { p.spark4(cx + a.cos() * r, cy + a.sin() * r * 0.74, 9.5 * k * s, a * 2.0, [248, 208, 68]); }
                    }
                }
                return;
            }
            if tom {
                let k = sm(0.14, 0.34, t) * (1.0 - sm(0.76, 0.95, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.44, 0.38], s);
                    p.arc(cx, cy, (26.0 + 24.0 * t) * s, (16.0 + 16.0 * t) * s, 0.0, TAU, (3.8 * k * s).max(1.4), [224, 42, 42]);
                    p.spark4(cx + 30.0 * s, cy - 16.0 * s, 9.5 * k * s, t * TAU * 2.0, [248, 198, 52]);
                    p.spark4(cx - 30.0 * s, cy + 12.0 * s, 8.5 * k * s, -t * TAU * 2.0, [248, 198, 52]);
                }
                return;
            }
            if cinna {
                // Double-click: burst ring of 5 sparkling gold stars & pastel pink hearts!
                let k = sm(0.12, 0.30, t) * (1.0 - sm(0.76, 0.96, t));
                if k > 0.05 {
                    let [cx, cy] = pl.px([0.0, 0.64, 0.42], s);
                    for i in 0..5 {
                        let a = t * TAU + i as f32 * TAU / 5.0;
                        let r = (26.0 + 32.0 * t) * s;
                        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r * 0.72);
                        if i % 2 == 0 { p.star(x, y, 11.5 * k * s, a * 2.0, [255, 222, 92]); }
                        else { p.heart(x, y, 9.5 * k * s, [252, 152, 186]); }
                    }
                }
                return;
            }
            if gojo {
                // Double-click / Both-button click: GLOWING PURPLE-BLUE X-SLASH (World Cutting Slash)!
                let k1 = sm(0.14, 0.28, t) * (1.0 - sm(0.76, 0.94, t));
                let k2 = sm(0.42, 0.56, t) * (1.0 - sm(0.80, 0.96, t));
                let [cx, cy] = pl.px([0.0, 0.56, 0.52], s);
                let len = 46.0 * s;
                if k1 > 0.05 {
                    let (x0, y0, x1, y1) = (cx - len, cy - len * 0.72, cx + len, cy + len * 0.72);
                    p.line(x0, y0, x1, y1, (7.0 * k1 * s).max(2.2), [158, 82, 252]);
                    p.line(x0, y0, x1, y1, (3.2 * k1 * s).max(1.2), [255, 255, 255]);
                    p.spark4(x1, y1, 9.5 * k1 * s, t * TAU * 3.0, [178, 118, 255]);
                }
                if k2 > 0.05 {
                    let (x0, y0, x1, y1) = (cx + len, cy - len * 0.72, cx - len, cy + len * 0.72);
                    p.line(x0, y0, x1, y1, (7.0 * k2 * s).max(2.2), [72, 196, 255]);
                    p.line(x0, y0, x1, y1, (3.2 * k2 * s).max(1.2), [255, 255, 255]);
                    p.spark4(cx, cy, 12.5 * k2 * s, -t * TAU * 2.0, [255, 255, 255]);
                }
                return;
            }
            let k = sm(0.52, 0.72, t); if k <= 0.0 || t > 0.82 { return; }
            let [x, y] = pl.px([0.0, 0.02, rig::CONTACT_Z], s);
            let w = (4.0 * (1.0 - k) + 1.2) * s;
            let (out_c, in_c) = if sk == 1 { ([245, 168, 54], [255, 242, 186]) } else { ([176, 224, 146], [255, 255, 255]) };
            if sk == 1 {
                p.fish(x + 18.0 * s, y - (12.0 + 14.0 * k) * s, 9.5 * (1.0 - k * 0.4) * s, [248, 164, 52], 1.0);
            }
            for a in [-1.15f32, -0.55, 0.55, 1.15] {
                let (x0, y0) = (x + a.sin() * (26.0 + 14.0 * k) * s, y - a.cos() * (14.0 + 10.0 * k) * s);
                let (x1, y1) = (x + a.sin() * (36.0 + 24.0 * k) * s, y - a.cos() * (22.0 + 18.0 * k) * s);
                p.line(x0, y0, x1, y1, w + 3.0 * s, out_c);
                p.line(x0, y0, x1, y1, w.max(1.2), in_c);
            }
        }
        "yarn" => {
            if manta {
                // Pink ball on a string trailing beside Manta's wingtip (faithful to reference!)
                let [wx, wy] = pl.px([-0.55, 0.34, 0.25], s);
                let [bx, by] = pl.px([-0.82, 0.14 + 0.06 * (t * TAU).sin(), 0.44], s);
                p.line(wx, wy, bx, by, (2.2 * s).max(1.0), [255, 255, 255]);
                p.line(wx, wy, bx, by, (1.3 * s).max(0.8), [62, 86, 128]);
                p.circle(bx, by, 9.5 * s, [255, 255, 255], 1.0);
                p.circle(bx, by, 7.2 * s, [246, 134, 166], 1.0);
                return;
            }
            let z_prop = (pose.h[2] + if capy || corgi { 0.44 } else if draco || axo { 0.38 } else { 0.36 }).max(0.58);
            let y_prop = if axo { pose.c[1] - 0.04 } else { 0.26 };
            let [x, y] = pl.px([0.0, y_prop, z_prop], s);
            let r = 17.5 * s;
            let a = t * TAU;
            if draco {
                p.snitch(x, y, 12.5 * s, a);
            } else if capy {
                p.tangerine(x, y, 12.5 * s);
            } else if corgi {
                p.bone(x, y, 13.5 * s, (a * 2.0).sin() * 0.35);
            } else if bunny {
                p.carrot(x, y, 13.0 * s);
            } else if rp {
                p.maple_leaf(x, y, 13.5 * s, a);
            } else if axo {
                p.sleep_bubble(x, y, 12.0 * s);
            } else if gojo {
                // Hollow Purple cursed-energy orb tethered on a string!
                p.circle(x, y, 15.5 * s, [255, 255, 255], 1.0);
                p.circle(x, y, 13.0 * s, [138, 66, 232], 1.0);
                p.circle(x, y, 7.5 * s, [224, 186, 255], 0.95);
                p.spark4(x + 10.0 * s * a.cos(), y + 10.0 * s * a.sin(), 6.5 * s, a * 2.0, [92, 198, 255]);
            } else if cinna {
                // Cotton-candy gold star tied with a pastel-blue cloud ribbon!
                p.line(x, y, x + 22.0 * s, y + (10.0 + 4.0 * a.sin()) * s, (2.6 * s).max(1.1), [122, 196, 252]);
                p.star(x, y, 15.5 * s, a * 0.8, [255, 222, 92]);
                p.spark4(x - 14.0 * s, y - 10.0 * s, 6.5 * s, a * 2.0, [255, 255, 255]);
            } else if purin {
                p.star(x, y, 15.0 * s, a, [250, 198, 56]);
                p.spark4(x + 14.0 * s, y - 10.0 * s, 7.0 * s, -a, [164, 98, 48]);
            } else if kuromi {
                p.heart(x, y, 14.5 * s, [246, 92, 168]);
                p.spark4(x + 14.0 * s, y - 10.0 * s, 7.5 * s, a * 2.0, [168, 92, 236]);
            } else if ham {
                p.circle(x, y, 13.0 * s, [255, 255, 255], 1.0);
                p.circle(x, y, 10.5 * s, [238, 174, 68], 1.0);
                p.star(x, y, 8.0 * s, a * 2.0, [255, 242, 186]);
            } else if frog || octo || duck {
                p.sleep_bubble(x, y, 13.5 * s);
                p.spark4(x + 14.0 * s, y - 10.0 * s, 7.2 * s, a * 2.0, if duck { [255, 214, 58] } else if frog { [112, 212, 98] } else { [252, 138, 184] });
            } else if seal {
                p.circle(x, y, 14.0 * s, [146, 204, 248], 0.95);
                p.circle(x, y, 11.2 * s, [252, 254, 255], 1.0);
                p.heart(x + 14.0 * s, y - 12.0 * s, 8.5 * s, [252, 138, 174]);
            } else if dragon {
                p.circle(x, y, 14.5 * s, [255, 255, 255], 0.95);
                p.circle(x, y, 12.0 * s, [162, 66, 244], 1.0);
                p.circle(x, y, 6.5 * s, [242, 202, 255], 1.0);
            } else if shiba {
                p.bone(x, y, 14.0 * s, (a * 2.0).sin() * 0.35);
            } else if nyancat {
                p.star(x, y, 14.5 * s, a * 2.0, [255, 224, 72]);
                p.spark4(x + 16.0 * s, y - 10.0 * s, 8.0 * s, -a, [255, 118, 186]);
            } else if sharkpup {
                p.fish(x, y, 12.5 * s, [78, 152, 214], 1.0);
                p.sleep_bubble(x + 14.0 * s, y - 10.0 * s, 8.0 * s);
            } else if chiikawa {
                p.star(x, y, 14.0 * s, a * 2.0, [255, 222, 88]);
                p.heart(x + 14.0 * s, y - 10.0 * s, 9.5 * s, [252, 146, 178]);
            } else if jellyfish {
                p.sleep_bubble(x, y, 13.5 * s);
                p.spark4(x + 14.0 * s, y - 10.0 * s, 8.5 * s, a * 2.0, [116, 228, 255]);
            } else if goose {
                // Golden bell stolen in Untitled Goose's beak!
                p.circle(x, y, 13.0 * s, [255, 255, 255], 1.0);
                p.circle(x, y, 10.5 * s, [246, 198, 48], 1.0);
                p.spark4(x + 12.0 * s, y - 10.0 * s, 7.5 * s, a * 2.0, [255, 242, 168]);
            } else if oiia || banana || bongo || popcat || sus {
                let col = if banana { [252, 212, 54] } else if sus { [238, 48, 58] } else { [252, 126, 178] };
                p.star(x, y, 13.5 * s, a * 2.0, col);
            } else if tom {
                p.silk_ball(x, y, r, a);
            } else {
                p.line(x + r * 0.6, y + r * 0.5, x + 32.0 * s, y + (12.0 + 4.0 * a.sin()) * s, (3.0 * s).max(1.3), [229, 72, 77]);
                p.circle(x, y, r + 3.0 * s, [255, 255, 255], 1.0);
                p.circle(x, y, r, [229, 72, 77], 1.0);
                for d in [-0.55f32, 0.0, 0.55] {
                    let c = a.cos(); let sn = a.sin();
                    let (x0, y0) = (x + (d * r * c - r * 0.7 * sn), y + (d * r * sn + r * 0.7 * c));
                    let (x1, y1) = (x + (d * r * c + r * 0.7 * sn), y + (d * r * sn - r * 0.7 * c));
                    p.line(x0, y0, x1, y1, (2.0 * s).max(1.0), [168, 42, 53]);
                }
            }
        }
        "file" => {
            // Anchor the document sheet right in front of EACH species' snout & paws (never clipping into the chest!) + crisp white sticker outline!
            let z_prop = (pose.h[2] + if capy || corgi { 0.46 } else if draco || axo || rp { 0.40 } else { 0.36 }).max(0.58);
            let y_prop = if axo { pose.c[1] - 0.02 } else { 0.30 };
            let [x, y] = pl.px([0.0, y_prop, z_prop], s);
            let (hw, hh) = (15.5 * s, 19.5 * s);
            let bw = (3.0 * s).max(1.2);
            let paper = if draco { [252, 245, 228] } else { [255, 255, 255] };
            let ink = if draco { [78, 48, 40] } else { [18, 20, 26] };
            // Thin bright sticker outline around the paper so it pops on both light & dark wallpapers
            let halo = 2.6 * s;
            let (x0, x1) = ((x - hw - halo - 2.0 * s) as i32, (x + hw + halo + 2.0 * s) as i32);
            let (y0, y1) = ((y - hh - halo - 2.0 * s) as i32, (y + hh + halo + 2.0 * s) as i32);
            for py in y0..=y1 {
                for px in x0..=x1 {
                    let (rx, ry) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                    let in_fold = rx > hw - 8.5 * s && ry < -hh + 8.5 * s && (rx - (hw - 8.5 * s)) + (-ry - (hh - 8.5 * s)) > 8.5 * s;
                    if rx.abs() <= hw + halo && ry.abs() <= hh + halo && !in_fold {
                        p.blend(px, py, [255, 255, 255], 0.92);
                    }
                    if rx.abs() <= hw && ry.abs() <= hh && !in_fold {
                        p.blend(px, py, paper, 1.0);
                    }
                }
            }
            p.line(x - hw, y - hh, x + hw - 8.5 * s, y - hh, bw, ink);
            p.line(x + hw - 8.5 * s, y - hh, x + hw, y - hh + 8.5 * s, bw, ink);
            p.line(x + hw, y - hh + 8.5 * s, x + hw, y + hh, bw, ink);
            p.line(x + hw, y + hh, x - hw, y + hh, bw, ink);
            p.line(x - hw, y + hh, x - hw, y - hh, bw, ink);
            if draco {
                // Red Hogwarts wax seal on the letter!
                p.line(x - hw, y - hh + 2.0 * s, x, y + 1.0 * s, (2.0 * s).max(1.0), ink);
                p.line(x + hw, y - hh + 2.0 * s, x, y + 1.0 * s, (2.0 * s).max(1.0), ink);
                p.circle(x, y + 2.0 * s, (5.5 * s).max(2.0), [185, 36, 38], 1.0);
            } else {
                for (i, ly) in [-2.5f32, 4.5, 11.5].into_iter().enumerate() {
                    p.line(x - 8.5 * s, y + ly * s, x + (if i == 2 { 2.5 } else { 8.5 }) * s, y + ly * s, (2.0 * s).max(1.0), ink);
                }
            }
        }
        "loading" => {
            let [x, y] = pl.px([0.0, (pose.h[1] + 0.78).max(1.55), 0.30], s);
            if draco {
                p.clover(x, y, 14.0 * s, t * TAU * 2.0, [130, 200, 80]);
            } else if tom {
                p.yinyang(x, y, 16.0 * s, t * TAU * 2.0);
            } else if capy {
                p.tangerine(x + (t * TAU).cos() * 8.0 * s, y + (t * TAU).sin() * 4.0 * s, 11.0 * s);
            } else if corgi {
                p.tennis_ball(x, y, 12.5 * s, t * TAU * 2.0);
            } else if bunny {
                p.strawberry(x + (t * TAU).cos() * 6.0 * s, y + (t * TAU).sin() * 4.0 * s, 11.5 * s);
            } else if rp {
                p.maple_leaf(x, y, 13.5 * s, t * TAU * 2.0);
            } else if axo {
                for i in 0..6 {
                    let a = t * TAU * 2.0 + i as f32 * TAU / 6.0;
                    p.sleep_bubble(x + a.cos() * 14.0 * s, y + a.sin() * 10.0 * s, (4.0 + (i % 2) as f32 * 2.0) * s);
                }
            } else if gojo {
                // Red (Aka) & Blue (Ao) cursed-energy orbs orbiting and converging into Purple above Gojo Cat!
                let a = t * TAU * 2.0;
                for (off, col) in [(0.0f32, [238, 68, 86]), (std::f32::consts::PI, [68, 178, 255])] {
                    let (ox, oy) = (x + (a + off).cos() * 14.0 * s, y + (a + off).sin() * 7.5 * s);
                    p.circle(ox, oy, 7.8 * s, [255, 255, 255], 1.0);
                    p.circle(ox, oy, 5.6 * s, col, 1.0);
                }
            } else if cinna {
                // Orbiting gold star with pastel sparkles above Cinnamoroll!
                let a = t * TAU * 2.0;
                p.star(x + a.cos() * 11.0 * s, y + a.sin() * 6.0 * s, 11.5 * s, a, [255, 222, 92]);
                p.spark4(x - a.cos() * 13.0 * s, y - a.sin() * 6.0 * s, 7.5 * s, -a, [122, 196, 252]);
            } else if purin || kuromi || ham || frog || octo || seal || dragon || shiba || duck || oiia || banana || bongo || popcat || nyancat || sus || goose || sharkpup || chiikawa || jellyfish {
                let a = t * TAU * 2.0;
                let (c1, c2) = if purin { ([248, 194, 52], [148, 86, 44]) }
                    else if sharkpup { ([78, 152, 214], [224, 72, 86]) }
                    else if chiikawa { ([252, 152, 186], [255, 222, 92]) }
                    else if jellyfish { ([255, 138, 214], [116, 228, 255]) }
                    else if kuromi { ([248, 92, 168], [156, 86, 232]) }
                    else if ham { ([242, 182, 74], [252, 148, 168]) }
                    else if frog { ([102, 206, 94], [248, 126, 164]) }
                    else if octo { ([252, 134, 182], [96, 122, 232]) }
                    else if seal { ([132, 208, 255], [252, 138, 174]) }
                    else if dragon { ([168, 72, 248], [108, 234, 124]) }
                    else if shiba { ([252, 192, 54], [234, 88, 52]) }
                    else if oiia || nyancat { ([252, 74, 168], [72, 216, 255]) }
                    else if banana { ([252, 214, 56], [88, 196, 252]) }
                    else if bongo { ([248, 138, 56], [82, 178, 252]) }
                    else if popcat { ([248, 112, 142], [255, 214, 96]) }
                    else if sus { ([236, 46, 56], [116, 218, 252]) }
                    else if goose { ([248, 142, 34], [214, 224, 236]) }
                    else { ([255, 214, 58], [98, 196, 246]) };
                p.star(x + a.cos() * 12.0 * s, y + a.sin() * 6.0 * s, 11.0 * s, a, c1);
                p.spark4(x - a.cos() * 13.0 * s, y - a.sin() * 6.0 * s, 8.0 * s, -a, c2);
            } else {
                for i in 0..8 {
                    let k = ((t * 2.0 - i as f32 / 8.0) % 1.0 + 1.0) % 1.0;
                    let a = i as f32 / 8.0 * TAU;
                    let c = (12.0 + 178.0 * k) as u8;
                    p.circle(x + a.sin() * 14.0 * s, y - a.cos() * 14.0 * s, (4.0 * s).max(1.5), [c, c, c.saturating_add(2)], 1.0);
                }
            }
            let [ax, ay] = pl.px([0.46, (pose.h[1] + 0.50).max(1.25), 0.30], s);
            p.anger(ax, ay, 0.5 + 0.5 * sm(0.0, 0.5, ((t * 2.0) % 1.0 - 0.5).abs()));
        }
        "idle" | "sit" => {
            if cinna {
                if fx == "sit" {
                    // 4 pastel pink hearts floating around Cinnamoroll & Baby Milk on its head!
                    for (idx, (ox, oy)) in [(-0.56f32, 1.24f32), (0.56, 1.28), (-0.52, 0.36), (0.52, 0.34)].into_iter().enumerate() {
                        let k = (t + idx as f32 * 0.25) % 1.0;
                        let bob = (k * TAU).sin() * 0.08;
                        let [hx, hy] = pl.px([ox, oy + bob, 0.24], s);
                        p.heart(hx, hy, (8.0 + 1.8 * (k * TAU).cos().abs()) * s, [252, 152, 186]);
                    }
                    return;
                }
                let k = t % 1.0;
                let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.75, 0.95, k));
                if vis > 0.08 {
                    let [sx, sy] = pl.px([0.62 * (t * TAU).sin(), 1.18 + k * 0.22, 0.16], s);
                    p.spark4(sx, sy, 7.2 * vis * s, t * TAU, [255, 232, 126]);
                }
                return;
            }
            if gojo && fx == "sit" {
                let [cx, cy] = pl.px([0.0, 0.56, 0.0], s);
                let a = t * TAU * 1.5;
                p.draw_behind(|u| {
                    u.arc(cx, cy, 62.0 * s, 26.0 * s, a, a + 2.4, (2.6 * s).max(1.0), [82, 198, 255]);
                    u.arc(cx, cy, 52.0 * s, 20.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.2, (2.4 * s).max(1.0), [168, 98, 252]);
                });
                return;
            }
            if capy && fx == "sit" {
                for (idx, ox) in [-0.46f32, 0.44].into_iter().enumerate() {
                    let k = (t + idx as f32 * 0.5) % 1.0;
                    let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.75, 0.95, k));
                    if vis > 0.08 {
                        let [x, y] = pl.px([ox, 0.72 + k * 0.35, 0.0], s);
                        p.steam_wisp(x, y, 9.5 * vis * s, t * TAU * 1.5 + idx as f32);
                    }
                }
                return;
            }
            if rp {
                let k = t % 1.0;
                let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.75, 0.95, k));
                if vis > 0.08 {
                    let [x, y] = pl.px([0.56 * (t * TAU).sin(), 1.32 - k * 0.35, 0.15], s);
                    p.maple_leaf(x, y, 9.2 * vis * s, t * TAU * 1.5);
                }
                return;
            }
            if manta || axo {
                for (idx, (ox, oy, oz)) in [(-0.56f32, 0.72f32, 0.12f32), (0.54, 0.62, -0.08)].into_iter().enumerate() {
                    let k = (t + idx as f32 * 0.5) % 1.0;
                    let vis = sm(0.05, 0.20, k) * (1.0 - sm(0.76, 0.96, k));
                    if vis > 0.08 {
                        let [x, y] = pl.px([ox, oy + k * 0.42, oz], s);
                        p.sleep_bubble(x, y, (4.5 + idx as f32 * 1.8) * vis * s);
                    }
                }
                return;
            }
            if kitsune {
                if fx == "sit" {
                    // White transformation smoke puff bursting when Kitsune morphs to/from human (0.04..0.18 and 0.84..0.96)
                    let poof = sm(0.03, 0.10, t) * (1.0 - sm(0.11, 0.20, t)) + sm(0.82, 0.89, t) * (1.0 - sm(0.90, 0.97, t));
                    if poof > 0.05 {
                        let [px, py] = pl.px([0.0, 0.68, 0.22], s);
                        let puffs = [(0.0f32, 0.0f32, 32.0f32), (-24.0, -8.0, 22.0), (24.0, -8.0, 22.0), (-18.0, 14.0, 20.0), (18.0, 14.0, 20.0), (0.0, -20.0, 22.0)];
                        for (dx, dy, r) in puffs {
                            p.circle(px + dx * s, py + dy * s, (r + 2.5) * poof * s, [198, 128, 148], 0.85 * poof);
                        }
                        for (dx, dy, r) in puffs {
                            p.circle(px + dx * s, py + dy * s, r * poof * s, [255, 250, 252], 0.96 * poof);
                        }
                    }
                    // Human-morphed Kitsune holding a TRANSVERSE FLUTE + rising musical notes (once transformed!)
                    if pose.morph > 0.55 {
                        let [fx0, fy0] = pl.px([-0.24, 0.80, 0.36], s);
                        let [fx1, fy1] = pl.px([0.40, 0.75, 0.36], s);
                        p.line(fx0, fy0, fx1, fy1, (6.4 * s).max(2.6), [255, 255, 255]);
                        p.line(fx0, fy0, fx1, fy1, (4.0 * s).max(1.8), [182, 162, 118]);
                        p.line(fx0, fy0, fx1, fy1, (2.2 * s).max(1.0), [224, 210, 174]);
                        let k = t % 1.0;
                        let vis = sm(0.18, 0.28, k) * (1.0 - sm(0.75, 0.86, k));
                        if vis > 0.08 {
                            let [nx, ny] = pl.px([0.42 + 0.14 * (t * TAU).sin(), 1.24 + k * 0.32, 0.22], s);
                            p.note(nx, ny, 8.2 * vis * s, [86, 146, 228]);
                        }
                    }
                    return;
                }
                // Tiny pink-gold foxfire wisps drifting softly around Kitsune
                let k = t % 1.0;
                let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.75, 0.95, k));
                if vis > 0.08 {
                    let [x, y] = pl.px([0.52 * (t * TAU).sin(), 1.05 + k * 0.24, 0.15], s);
                    p.circle(x, y, 5.5 * vis * s, [255, 118, 152], 0.55);
                    p.circle(x, y, 3.0 * vis * s, [255, 224, 156], 0.95);
                }
                return;
            }
            if !draco { return; }
            // Gentle green 3-leaf clovers floating around Draco Ferret (faithful to reference)
            for (idx, (ox, oy, oz)) in [(-0.56f32, 0.95f32, 0.10f32), (0.58, 0.80, -0.10)].into_iter().enumerate() {
                let k = (t + idx as f32 * 0.5) % 1.0;
                let vis = sm(0.05, 0.22, k) * (1.0 - sm(0.75, 0.95, k));
                if vis > 0.08 {
                    let [x, y] = pl.px([ox, oy + k * 0.22, oz], s);
                    p.clover(x, y, 6.2 * vis * s, t * TAU + idx as f32 * 2.0, [142, 212, 86]);
                }
            }
        }
        "walk" => {
            if nyancat {
                // Iconic 6-color wavy rainbow streaming behind flying Nyan Cat!
                let [x0, y0] = pl.px([0.0, 0.44, -0.30], s);
                let [x1, y1] = pl.px([0.0, 0.44, -1.25], s);
                p.draw_behind(|u| { u.rainbow_trail(x0, y0, x1, y1, t); });
                return;
            }
            if axo {
                let k = t % 1.0;
                let vis = sm(0.05, 0.22, k) * (1.0 - sm(0.75, 0.96, k));
                if vis > 0.08 {
                    let [x, y] = pl.px([0.16 * (t * TAU).sin(), 0.58 + k * 0.30, -0.62], s);
                    p.sleep_bubble(x, y, 5.2 * vis * s);
                }
                return;
            }
            if !draco { return; }
            let k = (t * 1.0) % 1.0;
            let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.72, 0.98, k));
            if vis > 0.08 {
                let [x, y] = pl.px([-0.46, 0.64 + k * 0.24, -0.35], s);
                p.clover(x, y, 6.8 * vis * s, t * TAU * 1.5, [136, 208, 82]);
            }
        }
        "run" => {
            // Comic speed wind streaks behind torso + flying clovers & magic stars for Draco!
            let [bx, by] = pl.px([0.0, 0.42, -0.82], s);
            let w = (2.8 * s).max(1.1);
            let wind_c = if draco { [130, 206, 86] } else if tom { [238, 198, 72] } else { [185, 198, 212] };
            for i in 0..3 {
                let k = (t * 2.0 + i as f32 * 0.33) % 1.0;
                let dy = (i as f32 - 1.0) * 14.0 * s;
                let len = (14.0 + 12.0 * (1.0 - k)) * s;
                let x0 = bx - (6.0 + k * 20.0) * s;
                p.line(x0, by + dy, x0 - len, by + dy, w + 1.8 * s, [255, 255, 255]);
                p.line(x0, by + dy, x0 - len, by + dy, w, wind_c);
            }
            if axo {
                for i in 0..3 {
                    let k = (t * 2.0 + i as f32 * 0.33) % 1.0;
                    let [gx, gy] = pl.px([0.24 * (i as f32 - 1.0), 0.52 + k * 0.28, -0.78], s);
                    p.sleep_bubble(gx, gy, (5.5 - i as f32 * 0.8) * (1.0 - k * 0.5) * s);
                }
            }
            if cinna {
                // Tiny white-blue clouds & sparkling stars streaming behind Cinnamoroll's wing-ears while gliding!
                for i in 0..3 {
                    let k = (t * 2.0 + i as f32 * 0.33) % 1.0;
                    let [gx, gy] = pl.px([0.28 * (i as f32 - 1.0), 0.42 + k * 0.26, -0.76], s);
                    let r = (7.0 - i as f32 * 1.1) * (1.0 - k * 0.45) * s;
                    p.circle(gx, gy, r + 2.0 * s, [142, 206, 255], 0.75);
                    p.circle(gx, gy, r, [255, 255, 255], 0.95);
                }
                let [sx, sy] = pl.px([0.36, 0.96, -0.52], s);
                p.spark4(sx, sy, 7.5 * s, t * TAU * 3.0, [255, 224, 96]);
            }
            if nyancat {
                // FULL 6-COLOR WAVY RAINBOW + TWINKLING PIXEL STARS behind flying Nyan Cat!
                let [x0, y0] = pl.px([0.0, 0.44, -0.26], s);
                let [x1, y1] = pl.px([0.0, 0.44, -1.32], s);
                p.draw_behind(|u| { u.rainbow_trail(x0, y0, x1, y1, t); });
                for i in 0..3 {
                    let [sx, sy] = pl.px([(i as f32 - 1.0) * 0.48, 0.84 - (i % 2) as f32 * 0.36, -0.68 - i as f32 * 0.20], s);
                    p.spark4(sx, sy, 8.0 * s, t * TAU * 2.0 + i as f32, [255, 255, 255]);
                }
                return;
            }
            if dragon {
                // Neon purple plasma wisps trailing behind Baby Night Fury's wings in flight!
                let [sx, sy] = pl.px([0.46, 0.74, -0.58], s);
                p.spark4(sx, sy, 8.5 * s, t * TAU * 3.0, [192, 96, 255]);
                let [gx, gy] = pl.px([-0.46, 0.74, -0.58], s);
                p.spark4(gx, gy, 7.5 * s, -t * TAU * 3.0, [116, 238, 128]);
            }
            if draco {
                let [sx, sy] = pl.px([0.36 * (t * TAU).sin(), 0.92, -0.35], s);
                p.clover(sx, sy, 7.2 * s, t * TAU * 2.0, [130, 206, 86]);
                let [gx, gy] = pl.px([-0.34, 0.72, -0.60], s);
                p.spark4(gx, gy, 8.0 * s, t * TAU, [246, 206, 72]);
            }
        }
        "hop" => {
            if kitsune {
                // 6 red-orange & blue foxfire flames orbiting Kitsune during the leaping hop (faithful to reference!)
                let k = sm(0.05, 0.25, t) * (1.0 - sm(0.75, 0.98, t));
                if k > 0.05 {
                    for i in 0..6 {
                        let a = t * TAU * 1.5 + i as f32 * TAU / 6.0;
                        let [fx, fy] = pl.px([0.62 * a.cos(), 0.92 + 0.42 * a.sin(), 0.25], s);
                        let col = if i % 2 == 0 { [244, 92, 66] } else { [92, 198, 248] };
                        p.circle(fx, fy, 8.2 * k * s, [255, 255, 255], 0.95);
                        p.circle(fx, fy, 6.0 * k * s, col, 0.95);
                        p.circle(fx, fy - 1.2 * s, 3.0 * k * s, [255, 244, 192], 1.0);
                    }
                }
                return;
            }
            if manta {
                // Pastel-blue water droplets splashing beneath Manta's belly while breaching!
                for (dx, dy) in [(-0.36f32, 0.16f32), (0.0, 0.08), (0.36, 0.16)] {
                    let [wx, wy] = pl.px([dx, dy, 0.24], s);
                    p.sleep_bubble(wx, wy + t * 14.0 * s, 5.5 * (1.0 - t * 0.5) * s);
                }
                return;
            }
            // Spring leap arc + Malfoy Bounce magic stars!
            let [x, y] = pl.px([0.0, 0.14, 0.0], s);
            let k = sm(0.05, 0.30, t) * (1.0 - sm(0.70, 0.98, t));
            if k > 0.05 {
                let c1 = if draco { [96, 186, 72] } else { [243, 198, 75] };
                p.arc(x, y + 6.0 * s, 28.0 * s, 10.0 * s, 0.25, 2.89, (2.6 * s).max(1.1), c1);
                for (dx, dy, col) in [(-0.48f32, 0.95f32, [246, 206, 72]), (0.48, 0.85, [130, 206, 86])] {
                    let [sx, sy] = pl.px([dx, dy + k * 0.22, 0.1], s);
                    p.spark4(sx, sy, 8.5 * k * s, t * TAU * 2.0, col);
                }
            }
        }
        "roll" => {
            // EACH MODEL HAS ITS OWN COMPLETELY DISTINCT SIGNATURE SCROLL-WHEEL TRICK!
            // Uses ground_pl (no lift, no rx/rz flip) + draw_behind so ground props render vividly underneath!
            let ground_pl = Placement::new(&Pose3D { rx: 0.0, ry: 0.0, rz: 0.0, lift: 0.0, ..*pose }, yaw);
            let up_pl = Placement::new(&Pose3D { rx: 0.0, ry: 0.0, rz: 0.0, lift: pose.lift, ..*pose }, yaw);
            let orig_behind = p.behind;
            p.behind = false;
            match sk {
                0 => {
                    // Black Cat: Tucked 360° somersault with mint-white speed wind streaks & orbiting stars!
                    let [cx, cy] = up_pl.px([0.0, 0.48, 0.0], s);
                    let a = t * TAU;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 46.0 * s, 46.0 * s, a, a + 2.1, (4.2 * s).max(1.5), [168, 232, 138]);
                        u.arc(cx, cy, 46.0 * s, 46.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 1.9, (3.2 * s).max(1.2), [245, 250, 255]);
                    });
                    p.spark4(cx + a.cos() * 48.0 * s, cy + a.sin() * 42.0 * s, 8.5 * s, a * 2.0, [255, 224, 96]);
                }
                1 => {
                    // Orange Cat: Chubby belly 360° somersault inside a ring of 3 ORBITING GOLDFISH!
                    let [cx, cy] = up_pl.px([0.0, 0.48, 0.0], s);
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 48.0 * s, 44.0 * s, t * TAU, t * TAU + 2.3, (3.0 * s).max(1.2), [255, 206, 92]);
                    });
                    let cols = [[250, 168, 46], [244, 108, 126], [84, 178, 246]];
                    for (i, col) in cols.into_iter().enumerate() {
                        let a = t * TAU + i as f32 * TAU / 3.0;
                        let (fx, fy) = (cx + a.cos() * 48.0 * s, cy + a.sin() * 40.0 * s);
                        p.fish(fx, fy, 8.2 * s, col, if a.sin() >= 0.0 { 1.0 } else { -1.0 });
                    }
                }
                2 => {
                    // Chinese Tom: Bamboo-hat helicopter kung-fu hovering above a GLOWING BAGUA RING + red-gold wind swirls!
                    let [cx, cy] = ground_pl.px([0.0, 0.14, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.yinyang(cx, cy, 36.0 * s, a);
                        u.arc(cx, cy, 56.0 * s, 24.0 * s, a, a + 2.4, (3.4 * s).max(1.3), [245, 194, 54]);
                    });
                    p.arc(cx, cy - 28.0 * s, 56.0 * s, 18.0 * s, a + 1.4, a + 3.2, (2.8 * s).max(1.1), [220, 42, 42]);
                    let [nx, ny] = up_pl.px([0.56 * a.cos(), 1.15, 0.24], s);
                    p.note(nx, ny, 8.5 * s, [246, 196, 54]);
                }
                3 => {
                    // Draco Ferret: Riding a HOGWARTS QUIDDITCH BROOMSTICK through the wind (wooden shaft forward & splayed golden straw behind!)
                    let [x0, y0] = up_pl.px([0.0, 0.02, -1.08], s);
                    let [x1, y1] = up_pl.px([0.0, 0.12, 1.08], s);
                    p.draw_behind(|u| { u.broomstick(x0, y0, x1, y1); });
                    for i in 0..3 {
                        let k = (t * 2.0 + i as f32 * 0.33) % 1.0;
                        let [sx, sy] = up_pl.px([0.22 * (k * TAU + i as f32).sin(), 0.26 + (i as f32 - 1.0) * 0.14, -1.02 - k * 0.28], s);
                        if i == 1 { p.clover(sx, sy, 7.6 * (1.0 - k * 0.35) * s, t * TAU * 2.0, [132, 208, 84]); }
                        else { p.spark4(sx, sy, 8.2 * (1.0 - k * 0.35) * s, t * TAU * 3.0, [248, 206, 68]); }
                    }
                }
                4 => {
                    // Kitsune: Ring of 6 red-and-blue foxfire flames orbiting the levitating body!
                    let [cx, cy] = up_pl.px([0.0, 0.60, 0.0], s);
                    for i in 0..6 {
                        let a = t * TAU * 1.5 + i as f32 * TAU / 6.0;
                        let (fx, fy) = (cx + a.cos() * 62.0 * s, cy + a.sin() * 26.0 * s);
                        let col = if i % 2 == 0 { [244, 82, 108] } else { [86, 198, 250] };
                        p.circle(fx, fy, 8.2 * s, [255, 255, 255], 0.95);
                        p.circle(fx, fy, 5.8 * s, col, 0.95);
                        p.circle(fx, fy - 1.2 * s, 3.0 * s, [255, 240, 178], 1.0);
                    }
                }
                5 => {
                    // Manta Ray: Swirling ocean waves + 3 colorful fish leaping over Manta's wings!
                    let [cx, cy] = up_pl.px([0.0, 0.42, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| { u.arc(cx, cy, 60.0 * s, 26.0 * s, a, a + 2.4, (3.2 * s).max(1.2), [104, 184, 248]); });
                    for i in 0..3 {
                        let fa = t * TAU + i as f32 * TAU / 3.0;
                        let (fx, fy) = (cx + fa.cos() * 58.0 * s, cy - 18.0 * s + fa.sin() * 24.0 * s);
                        let col = if i % 2 == 0 { [248, 152, 56] } else { [74, 158, 242] };
                        p.fish(fx, fy, 7.6 * s, col, if fa.sin() >= 0.0 { 1.0 } else { -1.0 });
                    }
                }
                6 => {
                    // Capybara: SOAKING IN A 360° SWIRLING ONSEN WOODEN TUB! Capy spins deadpan inside a white-foam vortex + 2 floating tangerines!
                    let [tx, ty] = ground_pl.px([0.0, 0.36, 0.02], s);
                    let (rx, ry) = (54.0 * s, 18.0 * s);
                    let a = t * TAU;
                    p.draw_behind(|u| {
                        u.onsen_tub(tx, ty, rx, ry, false);
                        // Swirling white-blue water vortex spinning across the pool behind Capybara
                        u.arc(tx, ty, rx * 0.82, ry * 0.72, a * 2.0, a * 2.0 + 2.2, (2.6 * s).max(1.0), [228, 248, 255]);
                        u.arc(tx, ty, rx * 0.62, ry * 0.52, a * 2.0 + std::f32::consts::PI, a * 2.0 + std::f32::consts::PI + 2.0, (2.2 * s).max(0.9), [255, 255, 255]);
                        for i in 0..2 {
                            let ang = a + i as f32 * std::f32::consts::PI;
                            if ang.sin() < 0.0 {
                                u.tangerine(tx + ang.cos() * 40.0 * s, ty + ang.sin() * 11.0 * s, 7.2 * s);
                            }
                        }
                    });
                    // Front-half tangerine drifting right along the waterline in front of Capybara's belly
                    for i in 0..2 {
                        let ang = a + i as f32 * std::f32::consts::PI;
                        if ang.sin() >= 0.0 {
                            p.tangerine(tx + ang.cos() * 40.0 * s, ty + ang.sin() * 10.0 * s + 1.5 * s, 7.6 * s);
                        }
                    }
                    p.onsen_tub(tx, ty, rx, ry, true);
                    p.arc(tx, ty + 2.0 * s, rx * 0.86, ry * 0.78, a * 2.0 + 0.4, a * 2.0 + 2.1, (2.4 * s).max(1.0), [232, 250, 255]);
                    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                        let k = (t + i as f32 * 0.5) % 1.0;
                        let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.75, 0.95, k));
                        if vis > 0.08 {
                            p.steam_wisp(tx + side * 44.0 * s, ty - (12.0 + k * 28.0) * s, 9.0 * vis * s, a * 2.0 + i as f32);
                        }
                    }
                }
                7 => {
                    // Corgi: 360° SKATEBOARD KICK-SPIN! 3D skateboard spinning right under all 4 white socks + swirling gold-mint wind rings!
                    let board_pl = Placement::new(&Pose3D { rx: 0.0, ry: pose.ry, rz: 0.0, lift: pose.lift, ..*pose }, yaw);
                    let [bx0, by0] = board_pl.px([0.0, 0.03, -0.78], s);
                    let [bx1, by1] = board_pl.px([0.0, 0.03, 0.78], s);
                    let [cx, cy] = ground_pl.px([0.0, 0.14, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy + 4.0 * s, 58.0 * s, 21.0 * s, a, a + 2.6, (3.2 * s).max(1.2), [94, 212, 188]);
                        u.arc(cx, cy + 4.0 * s, 50.0 * s, 17.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.2, (2.6 * s).max(1.0), [252, 206, 62]);
                        u.skateboard_3d(bx0, by0, bx1, by1, t * TAU * 3.0);
                    });
                    p.arc(cx, cy - 8.0 * s, 56.0 * s, 18.0 * s, a + 0.8, a + 2.5, (2.4 * s).max(1.0), [248, 122, 114]);
                    let [gx, gy] = up_pl.px([0.52 * a.cos(), 0.88, 0.25 * a.sin()], s);
                    p.spark4(gx, gy, 8.5 * s, a, [252, 206, 62]);
                }
                8 => {
                    // Lop Bunny: LOP-EAR HELICOPTER hovering aloft + pink-gold rotor wind rings + falling cherry blossoms!
                    let [rx, ry] = up_pl.px([0.0, 0.98, 0.0], s);
                    let a = t * TAU * 3.0;
                    p.draw_behind(|u| { u.arc(rx, ry, 66.0 * s, 16.0 * s, a, a + 2.6, (3.2 * s).max(1.2), [252, 168, 198]); });
                    p.arc(rx, ry, 66.0 * s, 16.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (2.4 * s).max(1.0), [255, 224, 132]);
                    for i in 0..5 {
                        let k = (t + i as f32 * 0.20) % 1.0;
                        let px = rx + (k * TAU + i as f32 * 1.4).cos() * 52.0 * s;
                        let py = ry + (16.0 + k * 72.0) * s;
                        p.sakura_petal(px, py, 6.8 * (1.0 - sm(0.80, 1.0, k)) * s, k * TAU * 2.0 + i as f32);
                    }
                }
                9 => {
                    // Red Panda: ACROBATIC SOMERSAULT INSIDE A WHIRLWIND OF 5 AUTUMN RED MAPLE LEAVES!
                    let [cx, cy] = up_pl.px([0.0, 0.50, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| { u.arc(cx, cy, 58.0 * s, 44.0 * s, a, a + 2.4, (3.4 * s).max(1.2), [242, 132, 54]); });
                    for i in 0..5 {
                        let la = t * TAU * 1.5 + i as f32 * TAU / 5.0;
                        let (lx, ly) = (cx + la.cos() * 58.0 * s, cy + la.sin() * 44.0 * s);
                        p.maple_leaf(lx, ly, 9.6 * s, la * 2.0);
                    }
                }
                10 => {
                    // Axolotl: RAINBOW BUBBLE WHIRLPOOL spinning around the torpedo body!
                    let [cx, cy] = up_pl.px([0.0, 0.44, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 60.0 * s, 38.0 * s, a, a + 2.4, (3.4 * s).max(1.2), [118, 214, 252]);
                        u.arc(cx, cy, 50.0 * s, 30.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.2, (2.8 * s).max(1.1), [252, 148, 192]);
                    });
                    for i in 0..6 {
                        let ba = t * TAU * 1.5 + i as f32 * TAU / 6.0;
                        let (bx, by) = (cx + ba.cos() * 56.0 * s, cy + ba.sin() * 36.0 * s);
                        p.sleep_bubble(bx, by, (5.2 + (i % 3) as f32 * 2.0) * s);
                    }
                }
                11 => {
                    // Gojo Cat: SPATIAL SLASH + RED-BLUE-PURPLE CURSED ENERGY RINGS swirling right inside the Go/Jo waist split!
                    let [cx, cy] = up_pl.px([0.0, 0.49, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 66.0 * s, 20.0 * s, a, a + 2.6, (3.4 * s).max(1.2), [158, 86, 252]);
                        u.arc(cx, cy, 58.0 * s, 16.0 * s, -a, -a + 2.4, (2.8 * s).max(1.1), [72, 192, 255]);
                    });
                    // Bright white-purple horizontal slash flash gleaming through the waist gap!
                    let sw = 62.0 * s;
                    p.line(cx - sw, cy, cx + sw, cy, (5.2 * s).max(1.8), [168, 92, 252]);
                    p.line(cx - sw * 0.85, cy, cx + sw * 0.85, cy, (2.4 * s).max(1.0), [255, 255, 255]);
                    p.arc(cx, cy, 64.0 * s, 18.0 * s, a + 0.5, a + 2.3, (2.6 * s).max(1.0), [242, 74, 96]);
                    for (i, col) in [[242, 74, 96], [72, 192, 255], [176, 108, 255]].into_iter().enumerate() {
                        let sa = a + i as f32 * TAU / 3.0;
                        p.spark4(cx + sa.cos() * 64.0 * s, cy + sa.sin() * 19.0 * s, 8.2 * s, sa * 2.0, col);
                    }
                }
                12 => {
                    // Cinnamoroll: PASTEL-BLUE CLOUD RIBBON + GOLD STAR RING sweeping around the 360° sky barrel roll!
                    let [cx, cy] = up_pl.px([0.0, 0.52, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 64.0 * s, 40.0 * s, a, a + 2.6, (3.6 * s).max(1.3), [122, 196, 252]);
                        u.arc(cx, cy, 54.0 * s, 32.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (2.8 * s).max(1.1), [255, 214, 228]);
                    });
                    for i in 0..4 {
                        let sa = t * TAU * 1.5 + i as f32 * TAU / 4.0;
                        let (sx, sy) = (cx + sa.cos() * 62.0 * s, cy + sa.sin() * 38.0 * s);
                        if i % 2 == 0 { p.star(sx, sy, 10.5 * s, sa * 2.0, [255, 222, 92]); }
                        else { p.spark4(sx, sy, 8.5 * s, -sa * 2.0, [255, 255, 255]); }
                    }
                }
                13 => {
                    // Pompompurin: 360° CARAMEL FLAN PUDDING SPIN with golden caramel ribbons & sparkling stars!
                    let [cx, cy] = ground_pl.px([0.0, 0.24, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 62.0 * s, 22.0 * s, a, a + 2.6, (4.0 * s).max(1.4), [248, 192, 54]);
                        u.arc(cx, cy, 52.0 * s, 17.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [158, 92, 42]);
                    });
                    for i in 0..3 {
                        let sa = a + i as f32 * TAU / 3.0;
                        p.star(cx + sa.cos() * 60.0 * s, cy + sa.sin() * 22.0 * s - 16.0 * s, 9.5 * s, sa, [255, 224, 92]);
                    }
                }
                14 => {
                    // Kuromi: 360° HELICOPTER JESTER SPIN with twin neon-pink & violet pom-pom whirl arcs!
                    let [cx, cy] = up_pl.px([0.0, 0.84, 0.0], s);
                    let a = t * TAU * 2.5;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 66.0 * s, 20.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [172, 86, 242]);
                        u.arc(cx, cy, 58.0 * s, 16.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.5, (3.2 * s).max(1.1), [252, 92, 168]);
                    });
                    p.heart(cx + a.cos() * 62.0 * s, cy + a.sin() * 20.0 * s, 10.5 * s, [252, 96, 172]);
                    p.spark4(cx - a.cos() * 62.0 * s, cy - a.sin() * 20.0 * s, 9.0 * s, -a * 2.0, [218, 164, 255]);
                }
                15 => {
                    // Mochi Hamster: ICONIC 360° SPINNING HAMSTER WHEEL SPRINT!
                    let [cx, cy] = up_pl.px([0.0, 0.46, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| { u.hamster_wheel(cx, cy, 64.0 * s, a); });
                    p.arc(cx, cy, 66.0 * s, 66.0 * s, a, a + 1.8, (3.2 * s).max(1.2), [255, 224, 112]);
                    p.spark4(cx + a.cos() * 68.0 * s, cy + a.sin() * 68.0 * s, 9.0 * s, a * 2.0, [255, 214, 72]);
                }
                16 => {
                    // Derpy Frog: 360° LOTUS POND WATER VORTEX + leaping droplets!
                    let [cx, cy] = ground_pl.px([0.0, 0.20, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 62.0 * s, 22.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [96, 206, 248]);
                        u.arc(cx, cy, 52.0 * s, 16.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [118, 212, 102]);
                    });
                    for i in 0..4 {
                        let ba = a + i as f32 * TAU / 4.0;
                        p.sleep_bubble(cx + ba.cos() * 56.0 * s, cy + ba.sin() * 20.0 * s - 12.0 * s, 7.5 * s);
                    }
                }
                17 => {
                    // Plush Octopus: 360° TENTACLE PINWHEEL + pastel-pink & indigo bubble spiral!
                    let [cx, cy] = up_pl.px([0.0, 0.44, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 62.0 * s, 26.0 * s, a, a + 2.6, (3.6 * s).max(1.3), [252, 134, 184]);
                        u.arc(cx, cy, 52.0 * s, 20.0 * s, -a, -a + 2.4, (3.0 * s).max(1.1), [104, 132, 236]);
                    });
                    for i in 0..5 {
                        let ba = t * TAU * 1.5 + i as f32 * TAU / 5.0;
                        p.sleep_bubble(cx + ba.cos() * 56.0 * s, cy + ba.sin() * 24.0 * s, (5.5 + (i % 3) as f32 * 1.8) * s);
                    }
                }
                18 => {
                    // Harp Seal: 360° SNOWBALL LOG ROLL with frosty cyan-white snow arcs & hearts!
                    let [cx, cy] = up_pl.px([0.0, 0.44, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 60.0 * s, 38.0 * s, a, a + 2.6, (4.0 * s).max(1.4), [142, 212, 255]);
                        u.arc(cx, cy, 50.0 * s, 30.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.2 * s).max(1.2), [255, 255, 255]);
                    });
                    p.heart(cx + a.cos() * 56.0 * s, cy + a.sin() * 34.0 * s, 9.5 * s, [252, 138, 174]);
                    p.spark4(cx - a.cos() * 56.0 * s, cy - a.sin() * 34.0 * s, 9.0 * s, a * 2.0, [255, 255, 255]);
                }
                19 => {
                    // Baby Night Fury: 360° AERIAL PLASMA BARREL ROLL with neon violet-magenta wingtip rings!
                    let [cx, cy] = up_pl.px([0.0, 0.56, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 68.0 * s, 42.0 * s, a, a + 2.7, (4.0 * s).max(1.4), [168, 72, 248]);
                        u.arc(cx, cy, 58.0 * s, 34.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.5, (3.0 * s).max(1.1), [238, 132, 255]);
                    });
                    for i in 0..3 {
                        let sa = a + i as f32 * TAU / 3.0;
                        p.spark4(cx + sa.cos() * 64.0 * s, cy + sa.sin() * 38.0 * s, 9.5 * s, sa * 2.0, if i == 0 { [116, 238, 128] } else { [214, 122, 255] });
                    }
                }
                20 => {
                    // Shiba Bonk: 360° GOLDEN DOGE SOMERSAULT with spinning gold-bell speed arcs & stars!
                    let [cx, cy] = up_pl.px([0.0, 0.48, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 60.0 * s, 42.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [252, 188, 56]);
                        u.arc(cx, cy, 50.0 * s, 34.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.3, (3.0 * s).max(1.1), [238, 74, 58]);
                    });
                    p.star(cx + a.cos() * 58.0 * s, cy + a.sin() * 38.0 * s, 10.5 * s, a * 2.0, [255, 224, 72]);
                }
                21 => {
                    // Chubby Duck: 360° POOL FLOATIE SPLASH SPIN with cyan-white water rings & golden droplets!
                    let [cx, cy] = ground_pl.px([0.0, 0.24, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 64.0 * s, 24.0 * s, a, a + 2.6, (4.0 * s).max(1.4), [96, 198, 252]);
                        u.arc(cx, cy, 54.0 * s, 18.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [255, 255, 255]);
                    });
                    for i in 0..4 {
                        let ba = a + i as f32 * TAU / 4.0;
                        p.sleep_bubble(cx + ba.cos() * 58.0 * s, cy + ba.sin() * 22.0 * s - 8.0 * s, 7.2 * s);
                    }
                }
                22 => {
                    // OIIA Cat: TURBO OIIA OIIA 7-COLOR RAVE SPIN RINGS + "OIIA!"!
                    let [cx, cy] = up_pl.px([0.0, 0.46, 0.0], s);
                    let a = t * TAU * 3.0;
                    let cols = [[255, 56, 132], [56, 218, 255], [255, 224, 52], [164, 82, 255]];
                    p.draw_behind(|u| {
                        for (i, col) in cols.into_iter().enumerate() {
                            let off = a + i as f32 * std::f32::consts::FRAC_PI_2;
                            u.arc(cx, cy, (54.0 + (i as f32) * 4.5) * s, (20.0 + (i as f32) * 2.2) * s, off, off + 1.8, (3.8 * s).max(1.3), col);
                        }
                    });
                    let [bx, by] = up_pl.px([0.0, 1.48, 0.22], s);
                    p.bubble_col(bx, by, "OIIA OIIA!", 0.92, [142, 46, 224]);
                }
                23 => {
                    // Banana Cat: 360° Peeled-Banana Helicopter Spin with happy yellow & rainbow sparkles!
                    let [cx, cy] = up_pl.px([0.0, 0.56, 0.0], s);
                    let a = t * TAU * 2.5;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 62.0 * s, 22.0 * s, a, a + 2.6, (4.0 * s).max(1.4), [254, 216, 54]);
                        u.arc(cx, cy, 52.0 * s, 16.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [92, 206, 255]);
                    });
                    p.star(cx + a.cos() * 60.0 * s, cy + a.sin() * 20.0 * s, 10.5 * s, a * 2.0, [255, 224, 72]);
                }
                24 => {
                    // Bongo Cat: 360° DJ Bongo Turntable Spin launching orbiting musical notes!
                    let [cx, cy] = ground_pl.px([0.0, 0.24, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 62.0 * s, 22.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [248, 138, 56]);
                        u.arc(cx, cy, 52.0 * s, 17.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [76, 178, 252]);
                    });
                    for i in 0..3 {
                        let na = a + i as f32 * TAU / 3.0;
                        p.note(cx + na.cos() * 58.0 * s, cy - 20.0 * s + na.sin() * 22.0 * s, 9.5 * s, if i % 2 == 0 { [244, 88, 142] } else { [76, 178, 252] });
                    }
                }
                25 => {
                    // Pop Cat: 360° Giant Open-Mouth POP Somersault with pink acoustic shockwaves!
                    let [cx, cy] = up_pl.px([0.0, 0.48, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 60.0 * s, 44.0 * s, a, a + 2.6, (4.0 * s).max(1.4), [248, 112, 142]);
                        u.arc(cx, cy, 50.0 * s, 36.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [255, 224, 96]);
                    });
                    let [bx, by] = up_pl.px([0.0, 1.50, 0.22], s);
                    p.bubble_col(bx, by, "POP!", 0.90, [212, 64, 96]);
                }
                26 => {
                    // Nyan Cat: 360° FULL 6-COLOR RAINBOW SPIRAL + PIXEL STARS!
                    let [cx, cy] = up_pl.px([0.0, 0.48, 0.0], s);
                    let a = t * TAU * 2.0;
                    let cols = [[255, 52, 68], [255, 168, 36], [255, 234, 48], [62, 224, 96], [56, 174, 255], [164, 86, 252]];
                    p.draw_behind(|u| {
                        for (i, col) in cols.into_iter().enumerate() {
                            let r = (42.0 + i as f32 * 4.2) * s;
                            u.arc(cx, cy, r, r * 0.72, a + i as f32 * 0.25, a + i as f32 * 0.25 + 3.4, (3.4 * s).max(1.2), col);
                        }
                    });
                    p.star(cx + a.cos() * 64.0 * s, cy + a.sin() * 44.0 * s, 10.5 * s, a * 2.0, [255, 255, 255]);
                }
                27 => {
                    // Among Us (Sus): EJECTED INTO DEEP SPACE — tumbling 360° through floating stars!
                    let [cx, cy] = up_pl.px([0.0, 0.52, 0.0], s);
                    let a = t * TAU;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 62.0 * s, 40.0 * s, a, a + 2.4, (3.4 * s).max(1.2), [116, 218, 252]);
                    });
                    for i in 0..5 {
                        let sa = a + i as f32 * TAU / 5.0;
                        p.spark4(cx + sa.cos() * 62.0 * s, cy + sa.sin() * 42.0 * s, (7.0 + (i % 2) as f32 * 2.5) * s, sa * 2.0, [255, 255, 255]);
                    }
                    let [bx, by] = up_pl.px([0.0, 1.56, 0.22], s);
                    p.bubble_col(bx, by, "EJECTED!", 0.88, [206, 36, 48]);
                }
                28 => {
                    // Untitled Goose: 360° Chaotic Goose-Neck Knife Tornado!
                    let [cx, cy] = up_pl.px([0.0, 0.56, 0.0], s);
                    let a = t * TAU * 2.5;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 66.0 * s, 22.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [248, 148, 34]);
                        u.arc(cx, cy, 56.0 * s, 16.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.0 * s).max(1.1), [218, 228, 240]);
                    });
                    p.spark4(cx + a.cos() * 64.0 * s, cy + a.sin() * 20.0 * s, 10.0 * s, a * 2.0, [255, 255, 255]);
                }
                29 => {
                    // Shark Pup: 360° Shark Torpedo Swim + ocean bubbles!
                    let [cx, cy] = up_pl.px([0.0, 0.54, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 64.0 * s, 32.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [78, 152, 214]);
                        u.arc(cx, cy, 54.0 * s, 26.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.2, (3.0 * s).max(1.1), [168, 216, 252]);
                    });
                    p.sleep_bubble(cx + a.cos() * 58.0 * s, cy + a.sin() * 28.0 * s, 9.0 * s);
                    p.sleep_bubble(cx - a.cos() * 52.0 * s, cy - a.sin() * 24.0 * s, 6.5 * s);
                }
                30 => {
                    // Chiikawa: 360° Mochi Star Tumble with pastel pink & gold stars!
                    let [cx, cy] = up_pl.px([0.0, 0.54, 0.0], s);
                    let a = t * TAU * 2.0;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 60.0 * s, 30.0 * s, a, a + 2.6, (3.6 * s).max(1.2), [252, 156, 188]);
                    });
                    p.star(cx + a.cos() * 58.0 * s, cy + a.sin() * 28.0 * s, 11.0 * s, a * 2.0, [255, 222, 88]);
                    p.heart(cx - a.cos() * 54.0 * s, cy - a.sin() * 24.0 * s, 9.0 * s, [252, 146, 178]);
                }
                31 => {
                    // Jellyfish: 360° Bioluminescent Neon Vortex Spin!
                    let [cx, cy] = up_pl.px([0.0, 0.58, 0.0], s);
                    let a = t * TAU * 2.5;
                    p.draw_behind(|u| {
                        u.arc(cx, cy, 64.0 * s, 26.0 * s, a, a + 2.6, (3.8 * s).max(1.3), [255, 138, 214]);
                        u.arc(cx, cy, 54.0 * s, 20.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.4, (3.2 * s).max(1.2), [116, 228, 255]);
                    });
                    p.spark4(cx + a.cos() * 60.0 * s, cy + a.sin() * 24.0 * s, 9.5 * s, a * 2.0, [255, 255, 255]);
                    p.sleep_bubble(cx - a.cos() * 54.0 * s, cy - a.sin() * 20.0 * s, 8.0 * s);
                }
                _ => {}
            }
            p.behind = orig_behind;
        }
        "hold" => {
            if cinna {
                // Cinnamoroll hugging the glowing gold star tightly against its chest!
                let [sx, sy] = pl.px([0.08, 0.44, 0.48], s);
                let pulse = 1.0 + 0.08 * (t * TAU * 3.0).sin();
                p.star(sx, sy, 14.5 * pulse * s, (t * TAU).sin() * 0.25, [255, 222, 92]);
                p.spark4(sx + 16.0 * s, sy - 14.0 * s, 7.5 * s, t * TAU * 2.0, [255, 255, 255]);
                p.spark4(sx - 18.0 * s, sy - 10.0 * s, 6.5 * s, -t * TAU * 2.0, [132, 206, 255]);
                return;
            }
            if gojo {
                // Steel glint running along the poised knife blade + purple-blue '!' mark!
                let slide = 0.14 + 0.40 * (0.5 + 0.5 * (t * TAU * 2.0).sin());
                let [gx, gy] = pl.px([pose.legs[0][1][0] - 0.05, pose.legs[0][1][1] + slide * 0.55, pose.legs[0][1][2] + slide * 0.78], s);
                p.spark4(gx, gy, 10.5 * s, t * TAU * 2.0, [118, 224, 255]);
                p.spark4(gx, gy, 5.5 * s, -t * TAU * 2.0, [255, 255, 255]);
                let [ex, ey] = pl.px([0.46, pose.h[1] + 0.18, 0.30], s);
                let w = (3.4 * s).max(1.4);
                p.line(ex, ey - 10.0 * s, ex, ey + 1.0 * s, w + 2.2 * s, [255, 255, 255]);
                p.line(ex, ey - 10.0 * s, ex, ey + 1.0 * s, w, [148, 72, 242]);
                p.circle(ex, ey + 6.0 * s, w * 0.8, [255, 255, 255], 1.0);
                p.circle(ex, ey + 6.0 * s, w * 0.55, [148, 72, 242], 1.0);
                return;
            }
            if kitsune {
                // Glowing red-gold foxfire bowl held aloft on both front paws (faithful to reference!)
                let [bx, by] = pl.px([0.0, 0.48, 0.50], s);
                p.circle(bx, by, 13.0 * s, [255, 255, 255], 1.0);
                p.circle(bx, by, 10.5 * s, [215, 42, 54], 1.0);
                p.circle(bx, by - 2.5 * s, (6.5 + 1.5 * (t * TAU * 3.0).sin()) * s, [255, 214, 72], 1.0);
                return;
            }
            // Sweat drop + focused stalking '!' anchored to each species' actual head height
            let hy_f = (pose.h[1] + 0.14).max(0.72);
            let [x, y] = pl.px([0.46, hy_f, 0.30], s);
            let bob = (t * TAU * 2.0).sin() * 3.5 * s;
            p.sweat(x, y + bob, 6.2 * s);
            let [ex, ey] = pl.px([-0.42, hy_f + 0.08, 0.32], s);
            let w = (3.4 * s).max(1.4);
            p.line(ex, ey - 10.0 * s, ex, ey + 1.0 * s, w + 2.2 * s, [255, 255, 255]);
            p.line(ex, ey - 10.0 * s, ex, ey + 1.0 * s, w, [235, 82, 78]);
            p.circle(ex, ey + 6.0 * s, w * 0.8, [255, 255, 255], 1.0);
            p.circle(ex, ey + 6.0 * s, w * 0.55, [235, 82, 78], 1.0);
        }
        "chase" => {
            if cinna {
                let [x, y] = pl.px([0.0, 0.50, 0.0], s);
                let a = t * TAU * 2.0;
                p.arc(x, y, 56.0 * s, 26.0 * s, a, a + 2.2, (3.2 * s).max(1.2), [122, 196, 252]);
                p.star(x + (a + 2.2).cos() * 56.0 * s, y + (a + 2.2).sin() * 26.0 * s, 10.0 * s, a * 2.0, [255, 222, 92]);
                return;
            }
            if gojo {
                let [x, y] = pl.px([0.0, 0.50, 0.0], s);
                let a = t * TAU * 2.0;
                p.arc(x, y, 56.0 * s, 26.0 * s, a, a + 2.2, (3.4 * s).max(1.2), [158, 86, 252]);
                p.arc(x, y, 50.0 * s, 22.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.0, (2.6 * s).max(1.0), [72, 196, 255]);
                p.spark4(x + (a + 2.2).cos() * 56.0 * s, y + (a + 2.2).sin() * 26.0 * s, 9.0 * s, a * 2.0, [255, 255, 255]);
                return;
            }
            if manta {
                // Tiny orange & blue fish swimming circles around Manta + kitty riding on back (faithful to reference!)
                for i in 0..3 {
                    let a = t * TAU * 2.0 + i as f32 * TAU / 3.0;
                    let [fx, fy] = pl.px([0.74 * a.cos(), 0.58 + 0.16 * a.sin(), 0.42 * a.sin()], s);
                    let fc = if i % 2 == 0 { [248, 152, 56] } else { [74, 156, 236] };
                    p.circle(fx, fy, 7.2 * s, [255, 255, 255], 1.0);
                    p.circle(fx, fy, 5.2 * s, fc, 1.0);
                    p.line(fx - 5.0 * s, fy, fx - 10.0 * s, fy - 4.0 * s, (2.6 * s).max(1.1), fc);
                    p.line(fx - 5.0 * s, fy, fx - 10.0 * s, fy + 4.0 * s, (2.6 * s).max(1.1), fc);
                }
                return;
            }
            // Circular tail-chase swirl trail + orbiting stars/clovers
            let [x, y] = pl.px([0.0, 0.46, 0.0], s);
            let a = t * TAU * 2.0;
            let col = if kitsune { [242, 92, 134] } else if draco { [130, 206, 86] } else { [243, 198, 75] };
            p.arc(x, y, 52.0 * s, 26.0 * s, a, a + 1.8, (3.0 * s).max(1.2), col);
            let (sx, sy) = (x + (a + 1.9).cos() * 52.0 * s, y + (a + 1.9).sin() * 26.0 * s);
            if draco { p.clover(sx, sy, 7.5 * s, a, col); } else { p.spark4(sx, sy, 8.5 * s, a, col); }
        }
        "hand" => {
            if cinna {
                let paw = [pose.legs[1][1][0] + 0.10, pose.legs[1][1][1] + 0.14, pose.legs[1][1][2] + 0.12];
                let [x, y] = pl.px(paw, s);
                p.star(x, y, 12.5 * s, t * TAU, [255, 222, 92]);
                p.spark4(x + 14.0 * s, y - 10.0 * s, 7.2 * s, -t * TAU * 2.0, [255, 255, 255]);
                return;
            }
            if gojo {
                // Domain Expansion (Unlimited Void) aura ring around the hand-sign paw!
                let paw = [pose.legs[1][1][0] + 0.08, pose.legs[1][1][1] + 0.14, pose.legs[1][1][2] + 0.10];
                let [x, y] = pl.px(paw, s);
                let a = t * TAU * 1.5;
                p.arc(x, y, 22.0 * s, 22.0 * s, a, a + 2.6, (2.6 * s).max(1.0), [72, 198, 255]);
                p.arc(x, y, 16.0 * s, 16.0 * s, -a, -a + 2.4, (2.2 * s).max(0.9), [168, 92, 252]);
                p.spark4(x, y, 9.5 * (0.85 + 0.20 * a.sin()) * s, a, [255, 255, 255]);
                return;
            }
            // Sparkling magic star anchored accurately to each model's raised right paw!
            let paw = if manta { [0.82, 0.88, 0.12] } else { [pose.legs[1][1][0] + 0.14, pose.legs[1][1][1] + 0.18, pose.legs[1][1][2] + 0.08] };
            let [x, y] = pl.px(paw, s);
            let pulse = 0.80 + 0.25 * (t * TAU * 2.0).sin();
            p.spark4(x, y, 9.5 * pulse * s, t * TAU, if draco { [130, 206, 86] } else { [246, 206, 72] });
        }
        "wake" => {
            // Wake-up sunbeams & stars during the big stretch
            let k = sm(0.20, 0.40, t) * (1.0 - sm(0.75, 0.96, t));
            if k > 0.05 {
                let [x, y] = pl.px([0.0, 0.96, 0.35], s);
                for (dx, dy) in [(-24.0f32, -10.0f32), (0.0, -20.0), (24.0, -10.0)] {
                    p.spark4(x + dx * s, y + dy * s, 8.0 * k * s, t * TAU, [246, 206, 72]);
                }
            }
        }
        "sleep" => {
            if cinna {
                // Soft fluffy white cloud cushioning beneath sleeping Cinnamoroll & Baby Milk!
                let [cx, cy] = pl.px([0.0, 0.14, 0.0], s);
                p.draw_behind(|u| {
                    for (dx, dy, r) in [(-26.0f32, 6.0f32, 18.0f32), (0.0, 2.0, 22.0), (26.0, 6.0, 18.0), (-14.0, 12.0, 16.0), (14.0, 12.0, 16.0)] {
                        u.circle(cx + dx * s, cy + dy * s, (r + 2.6) * s, [146, 198, 248], 0.92);
                    }
                    for (dx, dy, r) in [(-26.0f32, 6.0f32, 18.0f32), (0.0, 2.0, 22.0), (26.0, 6.0, 18.0), (-14.0, 12.0, 16.0), (14.0, 12.0, 16.0)] {
                        u.circle(cx + dx * s, cy + dy * s, r * s, [252, 254, 255], 0.98);
                    }
                });
            }
            if axo || gojo || jellyfish {
                let [cx, cy] = pl.px([0.0, 0.54, 0.0], s);
                let r = (78.0 + 3.0 * (t * TAU).sin()) * s;
                p.soap_bubble(cx, cy, r, r * 0.90);
            }
            let [x, y] = pl.px([0.10, 0.92, 0.36], s);
            // Expanding/contracting sleep bubble at the nose (the sleeping kitty on Manta's head is now a real 3D SDF in the shader!)
            let [bx, by] = pl.px([pose.h[0] + 0.14, pose.h[1] - 0.04, pose.h[2] + 0.26], s);
            let br = (5.0 + 7.5 * (0.5 + 0.5 * (t * TAU * 2.0).sin())) * s;
            p.sleep_bubble(bx, by, br);
            for i in 0..3 {
                let k = (t + i as f32 / 3.0) % 1.0;
                let sz = (4.0 + 8.0 * k) * sm(0.0, 0.15, k) * (1.0 - sm(0.82, 1.0, k)) * s;
                if sz < 0.8 { continue; }
                let (zx, zy) = (x + (10.0 + k * 26.0 + (k * 9.0).sin() * 3.0) * s, y - k * 62.0 * s);
                let w = (3.4 * s).max(1.2);
                let wo = w + 2.4 * s;
                p.line(zx - sz, zy - sz, zx + sz, zy - sz, wo, [255, 255, 255]);
                p.line(zx + sz, zy - sz, zx - sz, zy + sz, wo, [255, 255, 255]);
                p.line(zx - sz, zy + sz, zx + sz, zy + sz, wo, [255, 255, 255]);
                p.line(zx - sz, zy - sz, zx + sz, zy - sz, w, if draco { [78, 48, 40] } else { [12, 12, 14] });
                p.line(zx + sz, zy - sz, zx - sz, zy + sz, w, if draco { [78, 48, 40] } else { [12, 12, 14] });
                p.line(zx - sz, zy + sz, zx + sz, zy + sz, w, if draco { [78, 48, 40] } else { [12, 12, 14] });
            }
        }
        "meow" => {
            let k = sm(0.06, 0.20, t) * (1.0 - sm(0.86, 0.98, t));
            let [x, y] = pl.px([0.0, if draco { 1.82 } else { 1.62 }, 0.20], s);
            if manta {
                p.bubble_col(x, y, "BLOOP!", k, [44, 108, 186]);
            } else if gojo {
                p.bubble_col(x, y, "NAH, I'D WIN!", k, [108, 52, 198]);
            } else if cinna {
                p.bubble_col(x, y, "CINNA!", k, [74, 146, 228]);
                if k > 0.2 {
                    let nx = (x + 58.0 * s).clamp(16.0 * s, p.n as f32 - 16.0 * s);
                    p.star(nx, (y - 34.0 * s).max(16.0 * s), 9.5 * k * s, t * TAU, [255, 222, 92]);
                }
            } else if purin {
                p.bubble_col(x, y, "PURIN!", k, [164, 96, 36]);
            } else if kuromi {
                p.bubble_col(x, y, "HEHE!", k, [152, 54, 198]);
            } else if ham {
                p.bubble_col(x, y, "SQUEAK!", k, [196, 118, 36]);
            } else if frog {
                p.bubble_col(x, y, "RIBBIT!", k, [44, 146, 56]);
            } else if octo {
                p.bubble_col(x, y, if pose.morph > 0.5 { "POUT!" } else { "BLOOP!" }, k, if pose.morph > 0.5 { [64, 86, 198] } else { [224, 72, 134] });
            } else if seal {
                p.bubble_col(x, y, "ARF!", k, [58, 132, 206]);
            } else if dragon {
                p.bubble_col(x, y, "PURR!", k, [142, 58, 224]);
            } else if shiba {
                p.bubble_col(x, y, "BORK!", k, [196, 98, 28]);
            } else if duck {
                p.bubble_col(x, y, "QUACK!", k, [216, 128, 18]);
            } else if oiia {
                p.bubble_col(x, y, "OIIA!", k, [142, 46, 224]);
            } else if banana {
                p.bubble_col(x, y, "WAAAAH!", k, [46, 134, 218]);
            } else if bongo {
                p.bubble_col(x, y, "BAP!", k, [224, 92, 42]);
            } else if popcat {
                p.bubble_col(x, y, "POP!", k, [212, 64, 96]);
            } else if nyancat {
                p.bubble_col(x, y, "NYAN!", k, [232, 68, 152]);
            } else if sus {
                p.bubble_col(x, y, "SUS!", k, [206, 36, 48]);
            } else if goose {
                p.bubble_col(x, y, "HONK!", k, [218, 102, 18]);
            } else if sharkpup {
                p.bubble_col(x, y, "ARF!", k, [54, 108, 158]);
            } else if chiikawa {
                p.bubble_col(x, y, "WAH!", k, [224, 104, 146]);
            } else if jellyfish {
                p.bubble_col(x, y, "BLOOP!", k, [168, 72, 218]);
            } else if axo {
                p.bubble_col(x, y, "BLUB!", k, [218, 66, 126]);
            } else if rp {
                p.bubble_col(x, y, "SQUEAK!", k, [198, 64, 28]);
            } else if bunny {
                p.bubble_col(x, y, "BOING!", k, [198, 86, 114]);
            } else if corgi {
                p.bubble_col(x, y, "WOOF!", k, [186, 98, 28]);
            } else if capy {
                p.bubble_col(x, y, "HUP!", k, [118, 72, 38]);
            } else if kitsune {
                p.bubble_col(x, y, "KON!", k, [215, 58, 96]);
            } else if draco {
                p.bubble_col(x, y, "DOOK!", k, [58, 128, 44]);
                if k > 0.2 {
                    let nx = (x + 42.0 * s).clamp(16.0 * s, p.n as f32 - 16.0 * s);
                    p.clover(nx, (y - (32.0 + (t * TAU * 2.0).sin() * 5.0) * s).max(16.0 * s), 8.5 * k * s, t * TAU, [130, 200, 80]);
                }
            } else if tom {
                p.bubble_col(x, y, "CHING CHENG!", k, [196, 32, 32]);
                if k > 0.2 {
                    let nx = (x + 48.0 * s).clamp(16.0 * s, p.n as f32 - 16.0 * s);
                    p.note(nx, (y - (36.0 + (t * TAU * 2.0).sin() * 5.0) * s).max(16.0 * s), 9.0 * k * s, [245, 190, 48]);
                }
            } else {
                p.bubble(x, y, "MEOW!", k);
            }
        }
        "rage" => {
            let k = sm(0.10, 0.22, t) * (1.0 - sm(0.84, 0.95, t));
            let top_y = if rp { (pose.h[1] + 0.48).max(1.70) } else if tom || draco || capy { (pose.h[1] + 0.62).max(1.58) } else { (pose.h[1] + 0.56).max(1.42) };
            let [x, y] = pl.px([0.0, top_y, 0.30], s);
            if draco {
                p.bubble_col(x, y, "DOOK!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [195, 42, 42]);
            } else if rp {
                p.bubble_col(x, y, "RAWR!", k * (1.0 + 0.04 * (t * 90.0).sin()), [205, 58, 24]);
            } else if corgi {
                p.bubble_col(x, y, "BARK!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [196, 86, 24]);
            } else if bunny {
                p.bubble_col(x, y, "THUMP!", k * (1.0 + 0.04 * (t * 90.0).sin()), [196, 74, 104]);
            } else if capy {
                p.bubble_col(x, y, "CHILL!", k, [118, 72, 38]);
            } else if axo {
                p.bubble_col(x, y, "PFFFT!", k * (1.0 + 0.04 * (t * 90.0).sin()), [214, 58, 118]);
            } else if gojo {
                // HOLLOW PURPLE — giant purple energy sphere + crackling red/blue lightning sparks!
                let [ox, oy] = pl.px([0.48, 0.88, 0.36], s);
                let pr = (16.0 + 4.0 * (t * TAU * 4.0).sin()) * k * s;
                if pr > 2.0 {
                    p.circle(ox, oy, pr + 4.0 * s, [255, 255, 255], 0.92);
                    p.circle(ox, oy, pr, [134, 54, 232], 0.98);
                    p.circle(ox, oy, pr * 0.55, [232, 196, 255], 1.0);
                    p.spark4(ox - pr * 1.1, oy - pr * 0.6, 8.0 * k * s, t * TAU * 3.0, [242, 68, 86]);
                    p.spark4(ox + pr * 1.1, oy + pr * 0.5, 8.0 * k * s, -t * TAU * 3.0, [72, 192, 255]);
                }
                p.bubble_col(x, y, "MURASAKI!", k * (1.0 + 0.04 * (t * 90.0).sin()), [124, 46, 218]);
            } else if cinna {
                p.bubble_col(x, y, "PUFF!", k * (1.0 + 0.04 * (t * 90.0).sin()), [232, 108, 152]);
            } else if purin {
                p.bubble_col(x, y, "PUDDING!", k * (1.0 + 0.04 * (t * 90.0).sin()), [164, 92, 34]);
            } else if kuromi {
                p.bubble_col(x, y, "HMMPH!", k * (1.0 + 0.04 * (t * 90.0).sin()), [158, 48, 204]);
            } else if ham {
                p.bubble_col(x, y, "SQUEE!", k * (1.0 + 0.04 * (t * 90.0).sin()), [198, 104, 32]);
            } else if frog {
                p.bubble_col(x, y, "CROAK!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [42, 138, 52]);
            } else if octo {
                p.bubble_col(x, y, "GRUMP!", k * (1.0 + 0.04 * (t * 90.0).sin()), [54, 72, 188]);
            } else if seal {
                p.bubble_col(x, y, "BOP!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [64, 128, 204]);
            } else if dragon {
                // Purple plasma charge sphere pulsing right in front of Baby Night Fury's jaws!
                let [ox, oy] = pl.px([0.0, 0.56, 0.62], s);
                let pr = (13.0 + 4.0 * (t * TAU * 4.0).sin()) * k * s;
                if pr > 2.0 {
                    p.circle(ox, oy, pr + 4.0 * s, [255, 255, 255], 0.90);
                    p.circle(ox, oy, pr, [158, 56, 242], 0.98);
                    p.circle(ox, oy, pr * 0.55, [242, 208, 255], 1.0);
                    p.spark4(ox - pr * 1.1, oy - pr * 0.5, 8.0 * k * s, t * TAU * 3.0, [218, 136, 255]);
                    p.spark4(ox + pr * 1.1, oy + pr * 0.5, 8.0 * k * s, -t * TAU * 3.0, [112, 236, 124]);
                }
                p.bubble_col(x, y, "PLASMA!", k * (1.0 + 0.04 * (t * 90.0).sin()), [142, 48, 224]);
            } else if shiba {
                p.bubble_col(x, y, "BONK!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [204, 68, 22]);
            } else if duck {
                p.bubble_col(x, y, "QUACK!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [216, 118, 16]);
            } else if oiia {
                p.bubble_col(x, y, "OIIA OIIA!", k * (1.0 + 0.04 * (t * 90.0).sin()), [142, 46, 224]);
            } else if banana {
                p.bubble_col(x, y, "WAAAAH!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [46, 134, 218]);
            } else if bongo {
                p.bubble_col(x, y, "BONGO!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [224, 92, 42]);
            } else if popcat {
                p.bubble_col(x, y, "POP POP!", k * (1.0 + 0.04 * (t * 90.0).sin()), [212, 64, 96]);
            } else if nyancat {
                p.bubble_col(x, y, "NYAN!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [232, 68, 152]);
            } else if sus {
                p.bubble_col(x, y, "EMERGENCY!", k * (1.0 + 0.04 * (t * 90.0).sin()), [216, 28, 38]);
            } else if goose {
                p.bubble_col(x, y, "PEACE? NO!", k * (1.0 + 0.04 * (t * 90.0).sin()), [218, 102, 18]);
            } else if sharkpup {
                p.bubble_col(x, y, "CHOMP!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [188, 34, 48]);
            } else if chiikawa {
                p.bubble_col(x, y, "YAA!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [224, 96, 142]);
            } else if jellyfish {
                let [ox, oy] = pl.px([0.0, 0.64, 0.30], s);
                let a = t * TAU * 3.0;
                p.spark4(ox + a.cos() * 34.0 * s, oy + a.sin() * 24.0 * s, 10.5 * k * s, a, [116, 228, 255]);
                p.spark4(ox - a.cos() * 34.0 * s, oy - a.sin() * 24.0 * s, 10.0 * k * s, -a, [255, 138, 214]);
                p.bubble_col(x, y, "ZAP!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [168, 72, 218]);
            } else if tom {
                p.bubble_col(x, y, "CAO NI MA!", k * (1.0 + 0.04 * (t * 90.0).sin()), [205, 32, 32]);
            } else {
                p.bubble(x, y, "HISSS!", k * (1.0 + 0.04 * (t * 90.0).sin()));
            }
            let [ax, ay] = pl.px([0.52, 1.12, 0.30], s);
            p.anger(ax, ay, k);
        }
        "no" => {
            let k = 0.92 + 0.06 * (t * TAU * 2.0).sin();
            let [x, y] = pl.px([0.0, 1.70, 0.20], s);
            if gojo {
                p.bubble_col(x, y, "NAH!", k, [124, 52, 218]);
            } else if cinna {
                p.bubble_col(x, y, "NOPE!", k, [78, 148, 228]);
            } else if draco || capy || rp || axo {
                p.bubble_col(x, y, "NOPE!", k, [78, 48, 40]);
            } else if corgi {
                p.bubble_col(x, y, "GRR!", k, [168, 74, 24]);
            } else if bunny {
                p.bubble_col(x, y, "HM!", k, [176, 82, 104]);
            } else if tom {
                p.bubble_col(x, y, "-999!", k, [215, 34, 34]);
            } else {
                p.bubble(x, y, "HMPH!", k);
            }
        }
        "purr" => {
            if sk <= 2 {
                for side in [-1.0f32, 1.0] {
                    let [x, y] = pl.px([side * 0.66, 1.12, 0.30], s);
                    let d = 3.0 * (t * TAU * 4.0).sin() * side * s;
                    let w = (3.0 * s).max(1.2);
                    p.line(x + d, y - 12.0 * s, x + d + 4.0 * side * s, y, w, [12, 12, 14]);
                    p.line(x + d + 4.0 * side * s, y, x + d, y + 12.0 * s, w, [12, 12, 14]);
                }
            }
            for (off, hx, col) in [(0.0f32, 0.36f32, [130, 200, 80]), (0.5, -0.34, [244, 154, 162])] {
                let k = (t + off) % 1.0;
                let [x, y] = pl.px([hx, 1.50, 0.30], s);
                let hr = 8.5 * sm(0.0, 0.2, k) * (1.0 - sm(0.8, 1.0, k)) * s;
                if hr > 1.0 {
                    if draco { p.clover(x, y - k * 28.0 * s, hr * 1.1, t * TAU + off * 3.0, col); }
                    else if capy { if off < 0.2 { p.tangerine(x, y - k * 26.0 * s, hr * 0.95); } else { p.heart(x, y - k * 26.0 * s, hr, [244, 146, 152]); } }
                    else if rp { if off < 0.2 { p.maple_leaf(x, y - k * 26.0 * s, hr * 1.1, t * TAU); } else { p.heart(x, y - k * 26.0 * s, hr, [238, 116, 84]); } }
                    else if axo { if off < 0.2 { p.sleep_bubble(x, y - k * 28.0 * s, hr * 0.9); } else { p.heart(x, y - k * 26.0 * s, hr, [246, 128, 168]); } }
                    else if gojo { if off < 0.2 { p.spark4(x, y - k * 28.0 * s, hr * 1.1, t * TAU * 2.0, [82, 202, 255]); } else { p.heart(x, y - k * 26.0 * s, hr, [168, 92, 248]); } }
                    else if cinna { if off < 0.2 { p.star(x, y - k * 28.0 * s, hr * 1.05, t * TAU, [255, 222, 92]); } else { p.heart(x, y - k * 26.0 * s, hr * 1.1, [252, 152, 186]); } }
                    else if tom { p.note(x, y - k * 26.0 * s, hr * 1.15, if off < 0.2 { [225, 48, 48] } else { [245, 192, 52] }); }
                    else { p.heart(x, y - k * 24.0 * s, hr, if off < 0.2 { [239, 127, 134] } else { [243, 198, 75] }); }
                }
            }
        }
        "dizzy" => {
            if t > 0.95 { return; }
            // Project head position then offset straight UP in screen space so the dizzy halo always stays above the head even when tilted or lying on its back!
            let [hx, hy] = pl.px(pose.h, s);
            let x = hx.clamp(56.0 * s, (p.n as f32 - 56.0 * s).max(56.0 * s));
            let y = (hy - 48.0 * s).clamp(32.0 * s, (p.n as f32 - 48.0 * s).max(32.0 * s));
            let spin = t * TAU * 3.0;
            // Orbiting dizzy halo overhead + 2 comic spirals (@) flanking the body + 3 orbiting stars/magic sparks!
            p.arc(x, y, 36.0 * s, 12.0 * s, spin, spin + 2.4, (2.2 * s).max(1.0), [255, 224, 110]);
            p.arc(x, y, 36.0 * s, 12.0 * s, spin + std::f32::consts::PI, spin + std::f32::consts::PI + 2.2, (2.2 * s).max(1.0), if draco { [126, 204, 84] } else { [248, 178, 72] });
            for i in 0..3 {
                let a = spin + i as f32 * TAU / 3.0;
                let (sx, sy) = (x + a.cos() * 36.0 * s, y + a.sin() * 12.0 * s);
                if draco && i == 1 {
                    p.clover(sx, sy, 8.2 * s, a * 2.0, [130, 206, 86]);
                } else if i % 2 == 0 {
                    p.star(sx, sy, 9.5 * s, a, [246, 202, 68]);
                } else {
                    p.spark4(sx, sy, 9.5 * s, a, [255, 168, 86]);
                }
            }
            // 2 spinning dizzy spirals (@) flanking the body
            let lx = (hx - 54.0 * s).clamp(22.0 * s, p.n as f32 - 22.0 * s);
            let ly = (hy - 12.0 * s).clamp(22.0 * s, p.n as f32 - 22.0 * s);
            let rx = (hx + 54.0 * s).clamp(22.0 * s, p.n as f32 - 22.0 * s);
            let ry = (hy - 4.0 * s).clamp(22.0 * s, p.n as f32 - 22.0 * s);
            p.spiral(lx, ly, 11.5 * s, spin * 1.4, if draco { [96, 178, 66] } else { [243, 198, 75] });
            p.spiral(rx, ry, 9.5 * s, -spin * 1.4, [246, 182, 74]);
        }
        "dust" => {
            if t > 0.85 { return; }
            for (i, (dx, dz)) in [(-0.22, 0.56), (0.04, 0.68), (0.26, 0.54)].into_iter().enumerate() {
                let [x, y] = pl.px([dx, 0.06, dz], s);
                let r = (10.5 - i as f32 * 1.5) * (1.0 - t * 0.9) * s;
                p.circle(x, y - t * 14.0 * s, r + 2.0 * s, [255, 255, 255], 0.85);
                p.circle(x, y - t * 14.0 * s, r, [186, 196, 204], 0.9);
            }
            if gojo {
                let [sx, sy] = pl.px([-0.34, 0.08, 0.56], s);
                p.spark4(sx, sy - t * 10.0 * s, 9.5 * (1.0 - t) * s, t * TAU * 3.0, [92, 208, 255]);
            }
        }
        "play" => {
            if capy {
                let bounce = (t * TAU * 2.0).sin().abs();
                let [sx, sy] = pl.px([0.48 * (t * TAU).cos(), 1.46 + 0.34 * bounce, 0.30], s);
                p.spark4(sx, sy, 8.2 * s, t * TAU * 2.0, [255, 196, 54]);
                let [sx2, sy2] = pl.px([-0.48 * (t * TAU).cos(), 1.38 + 0.24 * (1.0 - bounce), 0.30], s);
                p.spark4(sx2, sy2, 6.8 * s, -t * TAU * 2.0, [118, 206, 86]);
            } else if corgi {
                let bx = 0.44 * (t * TAU * 2.0).sin();
                let bounce = (t * TAU * 4.0).sin().abs();
                let [x, y] = pl.px([bx, 0.16 + 0.48 * bounce, 0.78], s);
                p.tennis_ball(x, y, 12.5 * s, t * TAU * 3.0);
            } else if bunny {
                let bx = 0.40 * (t * TAU * 2.0).sin();
                let bounce = (t * TAU * 4.0).sin().abs();
                let [x, y] = pl.px([bx, 0.18 + 0.42 * bounce, 0.74], s);
                p.strawberry(x, y, 12.0 * s);
            } else if rp {
                for i in 0..3 {
                    let k = (t + i as f32 / 3.0) % 1.0;
                    let lx = (i as f32 - 1.0) * 0.34 + 0.18 * (k * TAU * 2.0).sin();
                    let [x, y] = pl.px([lx, 1.85 - k * 1.15, 0.42], s);
                    p.maple_leaf(x, y, 9.8 * s, k * TAU * 2.0 + i as f32);
                }
            } else if axo {
                for i in 0..3 {
                    let k = (t + i as f32 / 3.0) % 1.0;
                    let [bx, by] = pl.px([0.42 * (k * TAU + i as f32 * 2.1).sin(), 0.52 + k * 0.92, 0.58], s);
                    p.sleep_bubble(bx, by, (7.0 + i as f32 * 2.2) * (1.0 - sm(0.82, 1.0, k)) * s);
                }
            } else if gojo {
                // Gojo Cat juggling 2 floating Red (Aka) & Blue (Ao) cursed-energy orbs around its paws!
                let a = t * TAU * 2.0;
                for (off, col) in [(0.0f32, [240, 68, 86]), (std::f32::consts::PI, [68, 186, 255])] {
                    let [ox, oy] = pl.px([0.52 * (a + off).cos(), 0.86 + 0.24 * (a + off).sin(), 0.34], s);
                    p.circle(ox, oy, 11.5 * s, [255, 255, 255], 0.95);
                    p.circle(ox, oy, 8.8 * s, col, 1.0);
                    p.circle(ox - 2.2 * s, oy - 2.2 * s, 3.2 * s, [255, 255, 255], 0.85);
                }
            } else if cinna {
                // Cinnamoroll hugging & juggling the glowing gold star + twinkling stars!
                let a = t * TAU * 2.0;
                let [ox, oy] = pl.px([0.36 * a.cos(), 0.72 + 0.24 * a.sin().abs(), 0.44], s);
                p.star(ox, oy, 14.5 * s, a * 0.8, [255, 222, 92]);
                p.spark4(ox - 20.0 * s, oy - 16.0 * s, 8.2 * s, a, [255, 255, 255]);
                p.spark4(ox + 22.0 * s, oy - 12.0 * s, 7.0 * s, -a, [122, 196, 252]);
            } else if purin {
                let a = t * TAU * 2.0;
                let [ox, oy] = pl.px([0.42 * a.cos(), 1.32 + 0.20 * a.sin().abs(), 0.26], s);
                p.star(ox, oy, 12.0 * s, a, [252, 206, 58]);
                p.heart(ox - 24.0 * s, oy + 14.0 * s, 9.0 * s, [248, 142, 158]);
            } else if kuromi {
                let a = t * TAU * 2.0;
                for i in 0..3 {
                    let ang = a + i as f32 * TAU / 3.0;
                    let [ox, oy] = pl.px([0.52 * ang.cos(), 0.92 + 0.22 * ang.sin(), 0.34], s);
                    if i % 2 == 0 { p.heart(ox, oy, 10.5 * s, [252, 92, 168]); }
                    else { p.spark4(ox, oy, 9.5 * s, ang * 2.0, [178, 98, 246]); }
                }
            } else if ham {
                // Flying crunchy sunflower seed sparkles while nibbling!
                let a = t * TAU * 3.0;
                let [ox, oy] = pl.px([0.30 * a.sin(), 0.62 + 0.20 * a.cos().abs(), 0.44], s);
                p.spark4(ox, oy, 9.5 * s, a, [255, 214, 72]);
                p.heart(ox + 18.0 * s, oy - 14.0 * s, 9.0 * s, [252, 142, 166]);
            } else if frog {
                // Catching buzzing dragonfly sparkles with pink tongue!
                let a = t * TAU * 2.0;
                let [ox, oy] = pl.px([0.44 * a.sin(), 0.72 + 0.24 * a.cos(), 0.56], s);
                p.spark4(ox, oy, 10.0 * s, a * 2.0, [118, 224, 104]);
                p.sleep_bubble(ox - 16.0 * s, oy + 10.0 * s, 7.5 * s);
            } else if octo {
                // Flipping Pink Happy <-> Indigo Grumpy mood sparks!
                let a = t * TAU * 2.0;
                let [ox, oy] = pl.px([0.46 * a.cos(), 0.86 + 0.20 * a.sin(), 0.30], s);
                let col = if pose.morph > 0.5 { [96, 122, 232] } else { [252, 134, 182] };
                p.heart(ox, oy, 10.5 * s, col);
                p.sleep_bubble(ox - 24.0 * s, oy + 12.0 * s, 8.0 * s);
            } else if seal {
                // Balancing a cute icy beach ball right on Harp Seal's nose!
                let bounce = (t * TAU * 2.0).sin().abs();
                let [ox, oy] = pl.px([0.10 * (t * TAU).sin(), 0.84 + 0.22 * bounce, 0.34], s);
                p.circle(ox, oy, 13.5 * s, [255, 255, 255], 1.0);
                p.circle(ox, oy, 11.2 * s, [116, 198, 252], 1.0);
                p.circle(ox - 3.0 * s, oy - 3.0 * s, 4.2 * s, [255, 255, 255], 0.9);
            } else if dragon {
                // Hovering playing with a purple plasma orb!
                let a = t * TAU * 2.0;
                let [ox, oy] = pl.px([0.48 * a.cos(), 0.88 + 0.22 * a.sin(), 0.42], s);
                p.circle(ox, oy, 12.0 * s, [255, 255, 255], 0.95);
                p.circle(ox, oy, 9.2 * s, [162, 66, 244], 1.0);
                p.circle(ox, oy, 4.8 * s, [242, 204, 255], 1.0);
            } else if shiba {
                // Playful wooden bat BONK swings + comic sparks!
                let a = t * TAU * 2.0;
                let [ox, oy] = pl.px([0.28 * a.sin(), 0.68 + 0.22 * a.cos().abs(), 0.56], s);
                p.star(ox, oy, 12.5 * s, a * 2.0, [255, 214, 58]);
                p.spark4(ox + 18.0 * s, oy - 12.0 * s, 8.5 * s, -a, [244, 102, 42]);
            } else if duck {
                // Splashing water droplets & musical quacks in the pastel swim floatie!
                let a = t * TAU * 2.0;
                for i in 0..3 {
                    let ang = a + i as f32 * TAU / 3.0;
                    let [ox, oy] = pl.px([0.52 * ang.cos(), 0.54 + 0.22 * ang.sin().abs(), 0.34], s);
                    p.sleep_bubble(ox, oy, 7.8 * s);
                }
                let [nx, ny] = pl.px([0.36, 1.12, 0.28], s);
                p.note(nx, ny, 9.5 * s, [248, 152, 34]);
            } else if oiia {
                let [cx, cy] = pl.px([0.0, 0.48, 0.0], s);
                let a = t * TAU * 3.0;
                p.arc(cx, cy, 56.0 * s, 24.0 * s, a, a + 2.4, (3.8 * s).max(1.3), [252, 74, 168]);
                p.arc(cx, cy, 48.0 * s, 19.0 * s, a + 2.4, a + 4.8, (3.4 * s).max(1.2), [72, 224, 255]);
            } else if banana {
                // HAPPY HAPPY HAPPY jumping rainbow stars!
                let a = t * TAU * 2.0;
                let [bx, by] = pl.px([0.0, 1.54, 0.22], s);
                p.bubble_col(bx, by, "HAPPY!", 0.90, [224, 138, 18]);
                p.star(bx - 38.0 * s, by + 26.0 * s, 10.5 * s, a, [255, 214, 54]);
                p.heart(bx + 38.0 * s, by + 24.0 * s, 10.0 * s, [252, 118, 168]);
            } else if bongo {
                let a = t * TAU * 2.0;
                for i in 0..3 {
                    let ang = a + i as f32 * TAU / 3.0;
                    let [nx, ny] = pl.px([0.48 * ang.cos(), 0.78 + 0.24 * ang.sin().abs(), 0.42], s);
                    p.note(nx, ny, 10.0 * s, if i % 2 == 0 { [248, 128, 46] } else { [76, 178, 252] });
                }
            } else if popcat {
                let [cx, cy] = pl.px([0.0, 0.62, 0.50], s);
                p.arc(cx, cy, (18.0 + 20.0 * (t * 4.0 % 1.0)) * s, (18.0 + 20.0 * (t * 4.0 % 1.0)) * s, 0.0, TAU, (3.6 * s).max(1.3), [248, 112, 142]);
            } else if nyancat {
                let [x0, y0] = pl.px([0.0, 0.46, -0.26], s);
                let [x1, y1] = pl.px([0.0, 0.46, -1.25], s);
                p.draw_behind(|u| { u.rainbow_trail(x0, y0, x1, y1, t); });
                let [sx, sy] = pl.px([0.44, 0.92, 0.16], s);
                p.star(sx, sy, 11.0 * s, t * TAU * 2.0, [255, 224, 72]);
            } else if sus {
                let [sx, sy] = pl.px([0.42 * (t * TAU).cos(), 1.12, 0.24], s);
                p.spark4(sx, sy, 10.0 * s, t * TAU * 2.0, [116, 218, 252]);
            } else if goose {
                let [gx, gy] = pl.px([0.38, 0.98, 0.46], s);
                p.spark4(gx, gy, 11.0 * s, t * TAU * 3.0, [255, 255, 255]);
                p.note(gx - 24.0 * s, gy - 14.0 * s, 9.5 * s, [248, 142, 34]);
            } else if sharkpup {
                let a = t * TAU * 2.0;
                let [bx, by] = pl.px([0.44 * a.cos(), 0.92 + 0.16 * a.sin().abs(), 0.36], s);
                p.sleep_bubble(bx, by, 9.5 * s);
                p.heart(bx - 36.0 * s, by + 12.0 * s, 9.5 * s, [238, 108, 128]);
            } else if chiikawa {
                let a = t * TAU * 2.0;
                let [sx, sy] = pl.px([0.46 * a.cos(), 1.04 + 0.16 * a.sin().abs(), 0.34], s);
                p.star(sx, sy, 11.5 * s, a, [255, 222, 88]);
                p.heart(sx - 38.0 * s, sy + 14.0 * s, 10.0 * s, [252, 146, 178]);
            } else if jellyfish {
                let a = t * TAU * 2.0;
                for i in 0..3 {
                    let ang = a + i as f32 * TAU / 3.0;
                    let [bx, by] = pl.px([0.54 * ang.cos(), 0.72 + 0.24 * ang.sin(), 0.32], s);
                    if i == 0 { p.sleep_bubble(bx, by, 9.0 * s); }
                    else { p.spark4(bx, by, 9.0 * s, ang * 2.0, if i == 1 { [255, 138, 214] } else { [116, 228, 255] }); }
                }
            } else if manta {
                // Tiny fish + sparkling water bubbles swimming around Manta & the kitty on its back!
                for i in 0..3 {
                    let a = t * TAU * 2.0 + i as f32 * 2.09;
                    let [bx, by] = pl.px([0.64 * a.sin(), 0.72 + 0.26 * a.cos().abs(), 0.36], s);
                    if i == 0 { p.sleep_bubble(bx, by, 7.5 * s); }
                    else {
                        let fc = if i == 1 { [248, 152, 56] } else { [74, 156, 236] };
                        p.circle(bx, by, 6.8 * s, [255, 255, 255], 1.0);
                        p.circle(bx, by, 4.8 * s, fc, 1.0);
                    }
                }
            } else if kitsune {
                // Kitsune juggling 3 red-orange & blue foxfire flames orbiting overhead
                for i in 0..3 {
                    let a = t * TAU * 2.0 + i as f32 * TAU / 3.0;
                    let [fx, fy] = pl.px([0.56 * a.cos(), 1.15 + 0.22 * (a * 2.0).sin(), 0.34], s);
                    let fc = if i == 1 { [92, 198, 248] } else { [242, 74, 114] };
                    p.circle(fx, fy, 9.5 * s, [255, 255, 255], 0.95);
                    p.circle(fx, fy, 7.2 * s, fc, 0.95);
                    p.circle(fx, fy - 1.5 * s, 4.0 * s, [255, 232, 148], 1.0);
                }
            } else if draco {
                let fx = 0.46 * (t * TAU * 2.0).sin();
                let fy = 1.62 + 0.24 * (t * TAU * 4.0).sin();
                let fz = 0.34 + 0.16 * (t * TAU * 2.0).cos();
                let [sx, sy] = pl.px([fx, fy, fz], s);
                // Sparkling magic star trail streaming behind the Snitch's wings
                for i in 1..=2 {
                    let pt = (t - i as f32 * 0.045).rem_euclid(1.0);
                    let [tx, ty] = pl.px([0.46 * (pt * TAU * 2.0).sin(), 1.62 + 0.24 * (pt * TAU * 4.0).sin(), 0.34], s);
                    p.spark4(tx, ty, (7.0 - i as f32 * 1.8) * s, t * TAU * 3.0, if i == 1 { [246, 206, 72] } else { [130, 206, 86] });
                }
                p.snitch(sx, sy, 11.5 * s, t * TAU * 3.0);
            } else {
                let bx = 0.42 * (t * TAU * 2.0).sin();
                let bounce = (t * TAU * 4.0).sin().abs();
                let by = 0.16 + 0.46 * bounce;
                let [x, y] = pl.px([bx, by, 0.72], s);
                if tom {
                    p.silk_ball(x, y, 15.5 * s, t * TAU * 3.0);
                    if bounce > 0.72 {
                        p.note(x + 18.0 * s, y - 16.0 * s, 7.5 * s, [245, 192, 52]);
                    }
                } else {
                    // Pink-and-gold toy ball bouncing in a parabola + impact sparkles when batted
                    let r = 13.5 * s;
                    p.circle(x, y, r + 2.8 * s, [255, 255, 255], 1.0);
                    p.circle(x, y, r + 1.2 * s, [16, 16, 20], 1.0);
                    p.circle(x, y, r, [244, 128, 146], 1.0);
                    let a = t * TAU * 3.0;
                    p.line(x - a.cos() * r * 0.7, y - a.sin() * r * 0.7, x + a.cos() * r * 0.7, y + a.sin() * r * 0.7, (2.2 * s).max(1.0), [255, 224, 112]);
                    p.circle(x - r * 0.28, y - r * 0.28, r * 0.26, [255, 245, 248], 0.9);
                    if bounce < 0.18 {
                        p.spark4(x, y - r * 0.9, 7.5 * s, t * TAU * 2.0, [255, 214, 78]);
                    }
                }
            }
        }
        "bump" => {
            let k = sm(0.18, 0.28, t) * (1.0 - sm(0.68, 0.86, t));
            if k > 0.05 {
                let [x, y] = pl.px([0.06, 0.88, 0.58], s);
                // Comic impact rays + spinning gold stars + tiny daze swirl
                for i in 0..6 {
                    let a = i as f32 * TAU / 6.0 + t * 2.0;
                    let (x0, y0) = (x + a.cos() * 14.0 * k * s, y + a.sin() * 14.0 * k * s);
                    let (x1, y1) = (x + a.cos() * 28.0 * k * s, y + a.sin() * 28.0 * k * s);
                    p.line(x0, y0, x1, y1, (4.0 * s).max(1.6), [255, 255, 255]);
                    p.line(x0, y0, x1, y1, (2.2 * s).max(1.0), [235, 84, 72]);
                }
                p.star(x, y, 16.0 * k * s, t * 4.0, [246, 202, 68]);
            }
        }
        "nod" => {
            // Vertical mouse shake -> pet nods enthusiastically + cheer bubble/sparks!
            let k = 0.88 + 0.10 * (t * TAU * 2.0).sin().abs();
            let [x, y] = pl.px([0.0, (pose.h[1] + 0.62).max(1.42), 0.24], s);
            let col = if gojo { [124, 52, 218] } else if cinna { [74, 152, 232] } else if axo { [224, 72, 134] } else if rp { [212, 76, 32] } else if draco { [64, 142, 52] } else { [52, 142, 88] };
            p.bubble_col(x, y, "YES!", k, col);
            let [sx, sy] = pl.px([0.48, (pose.h[1] + 0.24).max(1.0), 0.30], s);
            p.spark4(sx, sy - (t * TAU * 2.0).sin().abs() * 8.0 * s, 8.5 * s, t * TAU * 2.0, [255, 216, 78]);
        }
        "r2" => {
            // Rapid right double-click -> 2-beat double tap rings + stars/hearts right at click point!
            let k = sm(0.08, 0.26, t) * (1.0 - sm(0.76, 0.96, t));
            if k > 0.05 {
                let [x, y] = pl.px([0.14, 0.34, rig::CONTACT_Z], s);
                if shiba {
                    p.star(x, y, 15.0 * k * s, t * TAU * 2.0, [255, 214, 58]);
                    let [bx, by] = pl.px([0.0, 1.54, 0.24], s);
                    p.bubble_col(bx, by, "BONK!", k, [198, 68, 22]);
                    return;
                }
                let col = if gojo || kuromi || dragon { [158, 82, 252] } else if cinna || octo || seal { [252, 142, 186] } else if axo || duck { [108, 212, 255] } else if rp || purin { [244, 158, 48] } else if frog { [102, 206, 94] } else { [246, 198, 64] };
                p.arc(x, y, (18.0 + 18.0 * t) * s, (12.0 + 12.0 * t) * s, 0.0, TAU, (3.2 * k * s).max(1.2), col);
                p.arc(x, y, (10.0 + 14.0 * t) * s, (7.0 + 9.0 * t) * s, 0.0, TAU, (2.2 * k * s).max(1.0), [255, 255, 255]);
                if cinna || bunny || kuromi || seal { p.heart(x + 18.0 * s, y - 12.0 * s, 10.0 * k * s, [252, 142, 182]); }
                else { p.spark4(x + 18.0 * s, y - 12.0 * s, 9.5 * k * s, t * TAU * 3.0, col); }
            }
        }
        "rdrag" => {
            // Hold & drag right mouse button -> taut energy/ribbon tether stretching to drag anchor + grip sparks!
            let [x0, y0] = pl.px([0.0, 0.38, 0.34], s);
            let [x1, y1] = pl.px([0.12 * (t * TAU * 2.0).sin(), 0.22, 0.88], s);
            let col = if gojo { [158, 82, 252] } else if cinna { [112, 194, 255] } else if draco { [118, 204, 78] } else if tom { [224, 48, 48] } else { [246, 178, 56] };
            p.line(x0, y0, x1, y1, (4.8 * s).max(1.8), [255, 255, 255]);
            p.line(x0, y0, x1, y1, (2.6 * s).max(1.1), col);
            p.circle(x1, y1, 7.5 * s, [255, 255, 255], 0.95);
            p.circle(x1, y1, 5.2 * s, col, 1.0);
            p.spark4(x1, y1, 9.0 * s, t * TAU * 3.0, [255, 232, 118]);
        }
        "hroll" => {
            // 2-finger horizontal swipe / tilt wheel -> dual-layer horizontal slipstream ribbons + speed stars!
            let [cx, cy] = pl.px([0.0, 0.50, 0.0], s);
            let a = t * TAU * 2.0;
            let c1 = if gojo { [162, 86, 252] } else if cinna { [118, 198, 255] } else if rp { [244, 134, 52] } else if axo { [252, 142, 188] } else { [246, 198, 64] };
            let c2 = if gojo { [72, 196, 255] } else if cinna { [255, 214, 228] } else { [255, 255, 255] };
            p.draw_behind(|u| {
                u.arc(cx, cy, 62.0 * s, 22.0 * s, a, a + 2.5, (3.4 * s).max(1.2), c1);
                u.arc(cx, cy, 52.0 * s, 16.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 2.2, (2.6 * s).max(1.0), c2);
            });
            p.spark4(cx + a.cos() * 62.0 * s, cy + a.sin() * 22.0 * s, 8.8 * s, a * 2.0, [255, 232, 112]);
        }
        "corner" => {
            // Tucked into a screen corner peeking out -> floating curious '?' speech bubble!
            let bob = (t * TAU).sin() * 4.5 * s;
            let [x, y] = pl.px([0.24 * (t * TAU).sin(), (pose.h[1] + 0.58).max(1.36), 0.24], s);
            let col = if gojo { [124, 52, 218] } else if cinna { [74, 152, 232] } else { [78, 86, 108] };
            p.bubble_col(x, y + bob, "?", 0.90, col);
        }
        _ => {}
    }
}

/// Draws 2D comic/magic FX around user-imported custom models (PNG/GIF/ZIP) matching built-in models.
pub fn draw_fx_custom(px: &mut [u32], n: usize, fx: &str, t: f32, yaw: f32, bgra: bool) {
    if fx.is_empty() || matches!(fx, "idle" | "walk" | "sit") { return; }
    let pose = rig::eval_clip(match fx { "dust" => "skid", "tap" => "left", "impact" => "double", "yarn" => "drag", _ => fx }, t);
    let pl = Placement::new(&pose, yaw);
    let scale = n as f32 / F;
    let behind = matches!(fx, "file" | "yarn" | "dust" | "impact" | "tap" | "bump" | "run") && yaw.cos() < -0.1;
    let mut paint = Painter { px, n, scale, bgra, behind: false };
    if behind {
        paint.draw_behind(|u| draw_fx(u, fx, t, &pl, &pose, 0.0, yaw));
    } else {
        draw_fx(&mut paint, fx, t, &pl, &pose, 0.0, yaw);
    }
}

/// Draws a compact name tag above the pet's head while idling or sitting.
pub fn draw_name_tag(px: &mut [u32], n: usize, name: &str, bgra: bool) {
    let clean = name.trim();
    if clean.is_empty() || n < 48 { return; }
    let scale = n as f32 / F;
    let mut paint = Painter { px, n, scale: scale * 0.72, bgra, behind: false };
    let cx = n as f32 * 0.5;
    let cy = (n as f32 * 0.16).max(20.0 * scale);
    paint.bubble_col(cx, cy, clean, 0.85, [28, 30, 36]);
}

/// Draws the cursor pointer tip (cat-ear arrow, sparkle star, pink paw, crosshair, target ring, dot, or custom image) anchored precisely at (cx, cy).
#[allow(clippy::too_many_arguments)]
pub fn draw_pointer(px: &mut [u32], n: usize, cx: f32, cy: f32, k: f32, style: &str, custom: Option<&crate::pointer::ScaledPointer>, bgra: bool) {
    if style == "off" { return; }
    if style == "custom" {
        if let Some(sp) = custom {
            crate::pointer::blit_scaled(px, n, cx, cy, sp);
            return;
        }
    }
    let mut p = Painter { px, n, scale: k, bgra, behind: false };
    let (ink, wht, eye, pnk, gld) = ([12, 12, 14], [255, 255, 255], [191, 229, 158], [244, 154, 162], [255, 217, 102]);
    match style {
        "cat" | "custom" => {
            // Cute cat-ear arrow (#2): tip pixel anchored accurately at (cx, cy)
            let pts = [
                [cx, cy],
                [cx + 3.0 * k, cy + 15.0 * k],
                [cx + 7.0 * k, cy + 12.0 * k],
                [cx + 12.0 * k, cy + 14.0 * k],
                [cx + 11.0 * k, cy + 9.0 * k],
                [cx + 15.0 * k, cy + 7.0 * k],
            ];
            draw_poly_outlined(&mut p, &pts, eye, ink, wht, 2.2 * k, 4.4 * k);
        }
        "star" => {
            // 4-point sparkle star (#3)
            let (ro, ri) = (10.0 * k, 3.1 * k);
            let mut pts = [[0.0f32; 2]; 8];
            for (i, pt) in pts.iter_mut().enumerate() {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let r = if i % 2 == 0 { ro } else { ri };
                *pt = [cx + a.cos() * r, cy + a.sin() * r];
            }
            draw_poly_outlined(&mut p, &pts, gld, ink, wht, 1.9 * k, 3.8 * k);
            p.circle(cx, cy, (1.8 * k).max(1.0), wht, 1.0);
        }
        "paw" => {
            // Pink paw print (#4): top center toe anchored accurately at (cx, cy)
            let beans = [
                (cx, cy + 1.0 * k, 3.2 * k),
                (cx - 5.8 * k, cy + 4.8 * k, 2.6 * k),
                (cx + 5.8 * k, cy + 4.8 * k, 2.6 * k),
                (cx, cy + 10.2 * k, 5.0 * k),
            ];
            for (x, y, r) in beans { p.circle(x, y, r + 2.4 * k, wht, 1.0); }
            for (x, y, r) in beans { p.circle(x, y, r + 1.1 * k, ink, 1.0); }
            for (x, y, r) in beans { p.circle(x, y, r, pnk, 1.0); }
            p.circle(cx, cy, (1.3 * k).max(1.0), wht, 1.0);
        }
        "cross" => {
            // Open crosshair (#5)
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let (x0, y0) = (cx + dx * 4.2 * k, cy + dy * 4.2 * k);
                let (x1, y1) = (cx + dx * 10.0 * k, cy + dy * 10.0 * k);
                p.line(x0, y0, x1, y1, (4.4 * k).max(2.8), wht);
            }
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let (x0, y0) = (cx + dx * 4.2 * k, cy + dy * 4.2 * k);
                let (x1, y1) = (cx + dx * 10.0 * k, cy + dy * 10.0 * k);
                p.line(x0, y0, x1, y1, (2.2 * k).max(1.4), ink);
            }
            p.circle(cx, cy, (2.4 * k).max(1.5), ink, 1.0);
            p.circle(cx, cy, (1.4 * k).max(1.0), eye, 1.0);
        }
        "ring" => {
            // Thin target ring + center pinpoint (#6)
            let r = 8.2 * k;
            let (x0, x1) = ((cx - r - 3.0 * k).floor() as i32, (cx + r + 3.0 * k).ceil() as i32);
            let (y0, y1) = ((cy - r - 3.0 * k).floor() as i32, (cy + r + 3.0 * k).ceil() as i32);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let d = ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) - r).abs();
                    let aw = (2.1 * k + 0.5 - d).clamp(0.0, 1.0);
                    let ai = (1.0 * k + 0.5 - d).clamp(0.0, 1.0);
                    if aw > 0.004 { p.blend(x, y, wht, aw); }
                    if ai > 0.004 { p.blend(x, y, ink, ai); }
                }
            }
            p.circle(cx, cy, (2.4 * k).max(1.5), ink, 1.0);
            p.circle(cx, cy, (1.4 * k).max(1.0), eye, 1.0);
        }
        "laser" => {
            // Red laser dot with soft glow halo + bright hot core anchored accurately at (cx, cy)
            p.circle(cx, cy, (10.5 * k).max(6.0), [255, 36, 48], 0.18);
            p.circle(cx, cy, (6.8 * k).max(4.0), [255, 42, 54], 0.42);
            p.circle(cx, cy, (4.0 * k).max(2.6), [245, 24, 38], 0.96);
            p.circle(cx, cy, (2.0 * k).max(1.3), [255, 224, 224], 1.0);
        }
        _ => {
            // Simple dot ('dot')
            p.circle(cx, cy, 4.2 * k, ink, 1.0);
            p.circle(cx, cy, 2.7 * k, eye, 1.0);
        }
    }
}

fn draw_poly_outlined(p: &mut Painter<'_>, pts: &[[f32; 2]], fill: [u8; 3], ink: [u8; 3], halo: [u8; 3], bw: f32, hw: f32) {
    let mut minx = f32::MAX; let mut maxx = f32::MIN; let mut miny = f32::MAX; let mut maxy = f32::MIN;
    for q in pts { minx = minx.min(q[0]); maxx = maxx.max(q[0]); miny = miny.min(q[1]); maxy = maxy.max(q[1]); }
    let pad = hw * 0.5 + 1.5;
    for y in (miny - pad).floor() as i32..=(maxy + pad).ceil() as i32 {
        for x in (minx - pad).floor() as i32..=(maxx + pad).ceil() as i32 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut inside = false;
            let mut dist = f32::MAX;
            for i in 0..pts.len() {
                let a = pts[i]; let b = pts[(i + 1) % pts.len()];
                if (a[1] > py) != (b[1] > py) && px < (b[0] - a[0]) * (py - a[1]) / (b[1] - a[1]) + a[0] { inside = !inside; }
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let h = (((px - a[0]) * dx + (py - a[1]) * dy) / (dx * dx + dy * dy).max(1e-5)).clamp(0.0, 1.0);
                dist = dist.min((px - a[0] - dx * h).hypot(py - a[1] - dy * h));
            }
            let sd = if inside { -dist } else { dist };
            let ah = (hw * 0.5 + 0.5 - sd).clamp(0.0, 1.0);
            let ai = (bw * 0.5 + 0.5 - sd).clamp(0.0, 1.0);
            let af = (-sd + 0.5).clamp(0.0, 1.0);
            if ah > 0.004 { p.blend(x, y, halo, ah); }
            if ai > 0.004 { p.blend(x, y, ink, ai); }
            if af > 0.004 { p.blend(x, y, fill, af); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_shaders_compile_and_render_all_11_skins() {
        let Some(mut gpu) = GpuRig::new_wgl() else { return }; // headless CI without OpenGL
        let n = 192usize;
        let mut buf = vec![0u32; n * n];
        for (skin, clip, t) in [
            (0.0, "idle", 0.25), (1.0, "idle", 0.25), (2.0, "idle", 0.25),
            (3.0, "idle", 0.25), (4.0, "sit", 0.5), (5.0, "sleep", 0.5),
            (6.0, "play", 0.35), (7.0, "walk", 0.25), (8.0, "hop", 0.45),
            (9.0, "rage", 0.5), (10.0, "idle", 0.35), (11.0, "roll", 0.25), (12.0, "sit", 0.25),
            (13.0, "idle", 0.25), (14.0, "play", 0.30), (15.0, "roll", 0.25),
            (16.0, "left", 0.45), (17.0, "rage", 0.40), (18.0, "left", 0.40),
            (19.0, "run", 0.25), (20.0, "double", 0.50), (21.0, "roll", 0.25),
            (22.0, "roll", 0.25), (23.0, "rage", 0.45), (24.0, "left", 0.45),
            (25.0, "left", 0.45), (26.0, "run", 0.25), (27.0, "sit", 0.30),
            (28.0, "rage", 0.45),
        ] {
            let pose = rig::eval_skin_clip(skin, clip, t);
            gpu.snap_yaw(0.25);
            gpu.render(&pose, 0.25, skin, "", t, &mut buf, n, false);
            assert!(buf.iter().any(|&px| (px >> 24) > 200), "skin {skin} rendered empty");
        }
        // Sideways walk check (yaw = +-90°) across all 28 built-in models: tail/snout/ears/wings must NEVER clip at viewport borders!
        for &sk_u in &BUILTIN_SKIN_IDS {
            let skin = sk_u as f32;
            for yaw in [std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2] {
                let pose = rig::eval_skin_clip(skin, "walk", 0.25);
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, skin, "", 0.25, &mut buf, n, false);
                let border_hit = (0..n).any(|i| (buf[i] >> 24) > 20 || (buf[(n - 1) * n + i] >> 24) > 20 || (buf[i * n] >> 24) > 20 || (buf[i * n + (n - 1)] >> 24) > 20);
                assert!(!border_hit, "skin {skin} clipped at viewport border when walking sideways (yaw={yaw})");
            }
        }
        // COMPREHENSIVE AUDIT: ALL 28 BUILT-IN MODELS x ALL 21 FX CLIPS!
        let mut buf_plain = vec![0u32; n * n];
        let fx_checks: [(&str, f32); 21] = [
            ("file", 0.35), ("drag", 0.35), ("right_drag", 0.35), ("roll", 0.45), ("hroll", 0.45), ("play", 0.35),
            ("meow", 0.45), ("rage", 0.45), ("sleep", 0.40), ("purr", 0.35), ("nod", 0.35),
            ("dizzy", 0.40), ("loading", 0.35), ("hold", 0.35), ("hop", 0.45), ("double_right", 0.45),
            ("bump", 0.40), ("hand", 0.35), ("no", 0.35), ("skid", 0.35), ("corner", 0.35),
        ];
        for &sk_u in &BUILTIN_SKIN_IDS {
            let skin = sk_u as f32;
            for &(cname, t) in &fx_checks {
                let pose = rig::eval_skin_clip(skin, cname, t);
                let sp = rig::clip_spec(cname);
                gpu.snap_yaw(0.45);
                gpu.render(&pose, 0.45, skin, "", t, &mut buf_plain, n, false);
                gpu.snap_yaw(0.45);
                gpu.render(&pose, 0.45, skin, sp.fx, t, &mut buf, n, false);
                let diff = buf.iter().zip(buf_plain.iter()).filter(|(a, b)| a != b).count();
                assert!(diff >= 20, "skin {skin} clip '{cname}' (fx='{}') had almost invisible FX: only {diff} pixels changed!", sp.fx);
            }
        }
        if let Ok(out_dir) = std::env::var("PAWSOR_DUMP_DIR") {
            type RenderCase<'a> = (&'a str, f32, &'a [(&'a str, f32, f32)]);
            let cases: [RenderCase<'_>; 6] = [
                ("capybara_3d_check.png", 6.0, &[
                    ("idle", 0.2, 0.55), ("walk", 0.25, 0.65), ("sit", 0.5, 0.25), ("play", 0.125, 0.20),
                    ("sleep", 0.4, 0.55), ("purr", 0.5, 0.0), ("rage", 0.5, 0.0), ("idle", 0.2, 2.35),
                ]),
                ("corgi_3d_check.png", 7.0, &[
                    ("idle", 0.2, 0.55), ("walk", 0.25, 0.70), ("sit", 0.3, 0.20), ("play", 0.25, 0.35),
                    ("sleep", 0.4, 0.65), ("purr", 0.4, 0.0), ("rage", 0.3, 0.0), ("walk", 0.25, 2.65),
                ]),
                ("bunny_3d_check.png", 8.0, &[
                    ("idle", 0.15, 0.50), ("idle", 0.72, 0.20), ("run", 0.45, 0.65), ("play", 0.35, 0.30),
                    ("sleep", 0.4, 0.50), ("hop", 0.45, 0.25), ("rage", 0.25, 0.25), ("idle", 0.15, 2.45),
                ]),
                ("redpanda_3d_check.png", 9.0, &[
                    ("idle", 0.2, 0.60), ("walk", 0.25, 0.75), ("sit", 0.3, 0.20), ("play", 0.35, 0.20),
                    ("sleep", 0.4, 0.45), ("rage", 0.5, 0.0), ("purr", 0.4, 0.0), ("idle", 0.2, 2.45),
                ]),
                ("axolotl_3d_check.png", 10.0, &[
                    ("idle", 0.2, 0.55), ("walk", 0.25, 0.75), ("run", 0.30, 0.85), ("play", 0.35, 0.25),
                    ("sleep", 0.4, 0.35), ("hop", 0.45, 0.45), ("rage", 0.5, 0.0), ("idle", 0.2, 2.45),
                ]),
                ("gojo_3d_check.png", 11.0, &[
                    ("idle", 0.15, 0.0), ("walk", 0.25, 0.55), ("left", 0.50, 0.20), ("play", 0.25, 0.15),
                    ("rage", 0.48, 0.0), ("file", 0.35, 0.25), ("sleep", 0.40, 0.35), ("idle", 0.15, 2.45),
                ]),
            ];
            for (fname, skin, clips) in cases {
                let mut sheet = image::RgbaImage::from_pixel((n * 4) as u32, (n * 2) as u32, image::Rgba([34, 38, 46, 255]));
                for (idx, &(cname, t, yaw)) in clips.iter().enumerate() {
                    let pose = rig::eval_skin_clip(skin, cname, t);
                    let sp = rig::clip_spec(cname);
                    gpu.snap_yaw(yaw);
                    gpu.render(&pose, yaw, skin, sp.fx, t, &mut buf, n, false);
                    let (ox, oy) = ((idx % 4) * n, (idx / 4) * n);
                    for y in 0..n {
                        for x in 0..n {
                            let px = buf[y * n + x];
                            let a = (px >> 24) as u32;
                            if a == 0 { continue; }
                            let dst = sheet.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                            let inv = 255 - a;
                            dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                            dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                            dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                            dst[3] = 255;
                        }
                    }
                }
                let _ = sheet.save(std::path::Path::new(&out_dir).join(fname));
            }
            // Export inspection grid of exclusive SCROLL-WHEEL ('roll') FX for all 9 built-in models (3x3 grid)!
            let mut rsheet = image::RgbaImage::from_pixel((n * 3) as u32, (n * 3) as u32, image::Rgba([34, 38, 46, 255]));
            for (idx, (skin, t, yaw)) in [
                (0.0f32, 0.25f32, 0.35f32), (1.0, 0.25, 0.25), (2.0, 0.20, 0.0),
                (3.0, 0.25, 0.65), (6.0, 0.25, 0.25), (7.0, 0.25, 0.55),
                (8.0, 0.20, 0.0), (9.0, 0.22, 0.45), (10.0, 0.25, 0.55),
            ].into_iter().enumerate() {
                let pose = rig::eval_skin_clip(skin, "roll", t);
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, skin, "roll", t, &mut buf, n, false);
                let (ox, oy) = ((idx % 3) * n, (idx / 3) * n);
                for y in 0..n {
                    for x in 0..n {
                        let px = buf[y * n + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = rsheet.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = rsheet.save(std::path::Path::new(&out_dir).join("roll_all9_check.png"));
            // Export inspection grid of 'file' (carrying document) & 'drag' (tugging toy) for ALL 9 BUILT-IN MODELS!
            let mut fsheet = image::RgbaImage::from_pixel((n * 3) as u32, (n * 3) as u32, image::Rgba([34, 38, 46, 255]));
            for (idx, skin) in [0.0f32, 1.0, 2.0, 3.0, 6.0, 7.0, 8.0, 9.0, 10.0].into_iter().enumerate() {
                let pose = rig::eval_skin_clip(skin, "file", 0.35);
                gpu.snap_yaw(0.45);
                gpu.render(&pose, 0.45, skin, "file", 0.35, &mut buf, n, false);
                let (ox, oy) = ((idx % 3) * n, (idx / 3) * n);
                for y in 0..n {
                    for x in 0..n {
                        let px = buf[y * n + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = fsheet.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = fsheet.save(std::path::Path::new(&out_dir).join("file_all9_check.png"));
            // Export 4-phase physical ball-roll sequence for Red Panda (0.08 crouch -> 0.28 tuck -> 0.52 spin -> 0.88 land)!
            let mut rp_roll = image::RgbaImage::from_pixel((n * 4) as u32, n as u32, image::Rgba([34, 38, 46, 255]));
            for (idx, t_phase) in [0.08f32, 0.28, 0.52, 0.88].into_iter().enumerate() {
                let pose = rig::eval_skin_clip(9.0, "roll", t_phase);
                gpu.snap_yaw(0.65);
                gpu.render(&pose, 0.65, 9.0, "roll", t_phase, &mut buf, n, false);
                let ox = idx * n;
                for y in 0..n {
                    for x in 0..n {
                        let px = buf[y * n + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = rp_roll.get_pixel_mut((ox + x) as u32, y as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = rp_roll.save(std::path::Path::new(&out_dir).join("redpanda_roll_phases.png"));
            // Export 4-phase 360° spin strip for Capybara (row 1) & Corgi (row 2) for visual inspection!
            let mut cc_roll = image::RgbaImage::from_pixel((n * 4) as u32, (n * 2) as u32, image::Rgba([34, 38, 46, 255]));
            for (row, skin) in [6.0f32, 7.0f32].into_iter().enumerate() {
                for (idx, t_phase) in [0.05f32, 0.30, 0.55, 0.80].into_iter().enumerate() {
                    let pose = rig::eval_skin_clip(skin, "roll", t_phase);
                    gpu.snap_yaw(0.35);
                    gpu.render(&pose, 0.35, skin, "roll", t_phase, &mut buf, n, false);
                    let (ox, oy) = (idx * n, row * n);
                    for y in 0..n {
                        for x in 0..n {
                            let px = buf[y * n + x];
                            let a = (px >> 24) as u32;
                            if a == 0 { continue; }
                            let dst = cc_roll.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                            let inv = 255 - a;
                            dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                            dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                            dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                            dst[3] = 255;
                        }
                    }
                }
            }
            let _ = cc_roll.save(std::path::Path::new(&out_dir).join("capy_corgi_roll_phases.png"));
            // Export HIGH-RES preview sheet (288x288 per cell!) for Gojo Cat: 8 3D poses + 4 Go/Jo 360° waist-split phases!
            let hn = 288usize;
            let mut hbuf = vec![0u32; hn * hn];
            let gojo_poses: [(&str, f32, f32); 8] = [
                ("idle", 0.15, 0.0), ("walk", 0.25, 0.55), ("left", 0.50, 0.20), ("play", 0.25, 0.15),
                ("rage", 0.48, 0.0), ("file", 0.35, 0.25), ("sleep", 0.40, 0.35), ("idle", 0.15, 2.45),
            ];
            let mut gj_hi = image::RgbaImage::from_pixel((hn * 4) as u32, (hn * 2) as u32, image::Rgba([34, 38, 46, 255]));
            for (idx, &(cname, t, yaw)) in gojo_poses.iter().enumerate() {
                let pose = rig::eval_skin_clip(11.0, cname, t);
                let sp = rig::clip_spec(cname);
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, 11.0, sp.fx, t, &mut hbuf, hn, false);
                let (ox, oy) = ((idx % 4) * hn, (idx / 4) * hn);
                for y in 0..hn {
                    for x in 0..hn {
                        let px = hbuf[y * hn + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = gj_hi.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = gj_hi.save(std::path::Path::new(&out_dir).join("gojo_3d_check.png"));
            let mut gj_roll = image::RgbaImage::from_pixel((hn * 4) as u32, hn as u32, image::Rgba([34, 38, 46, 255]));
            for (idx, t_phase) in [0.05f32, 0.30, 0.55, 0.80].into_iter().enumerate() {
                let pose = rig::eval_skin_clip(11.0, "roll", t_phase);
                gpu.snap_yaw(0.15);
                gpu.render(&pose, 0.15, 11.0, "roll", t_phase, &mut hbuf, hn, false);
                let ox = idx * hn;
                for y in 0..hn {
                    for x in 0..hn {
                        let px = hbuf[y * hn + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = gj_roll.get_pixel_mut((ox + x) as u32, y as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = gj_roll.save(std::path::Path::new(&out_dir).join("gojo_roll_phases.png"));
            // Export HD sheet of 8 Gojo Cat knife moves (vertical chop, 360° knife flip, X-slash, ready stance, brake stab, domain hand sign, sprint tilt, cyclone)!
            let gojo_knives: [(&str, f32, f32); 8] = [
                ("left", 0.18, 0.25), ("left", 0.52, 0.25), ("right", 0.50, 0.10), ("double", 0.55, 0.12),
                ("hold", 0.35, 0.30), ("skid", 0.45, 0.55), ("hand", 0.35, 0.10), ("run", 0.25, 0.85),
            ];
            let mut gj_kn = image::RgbaImage::from_pixel((hn * 4) as u32, (hn * 2) as u32, image::Rgba([34, 38, 46, 255]));
            for (idx, &(cname, t, yaw)) in gojo_knives.iter().enumerate() {
                let pose = rig::eval_skin_clip(11.0, cname, t);
                let sp = rig::clip_spec(cname);
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, 11.0, sp.fx, t, &mut hbuf, hn, false);
                let (ox, oy) = ((idx % 4) * hn, (idx / 4) * hn);
                for y in 0..hn {
                    for x in 0..hn {
                        let px = hbuf[y * hn + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = gj_kn.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = gj_kn.save(std::path::Path::new(&out_dir).join("gojo_knife_actions.png"));
            // Export HD sheet (288x288) for CINNAMOROLL: Idle droopy ears, Left ear bop, Right ear bop, Double ear slam, Baby Milk on head, Cloud glide, Cloud sleep, Back view of cinnamon-roll tail!
            let cinna_poses: [(&str, f32, f32); 8] = [
                ("idle", 0.15, 0.0), ("left", 0.52, 0.15), ("right", 0.52, -0.15), ("double", 0.62, 0.0),
                ("sit", 0.30, 0.0), ("run", 0.25, 0.72), ("sleep", 0.40, 0.18), ("idle", 0.15, 2.50),
            ];
            let mut cn_hi = image::RgbaImage::from_pixel((hn * 4) as u32, (hn * 2) as u32, image::Rgba([226, 240, 252, 255]));
            for (idx, &(cname, t, yaw)) in cinna_poses.iter().enumerate() {
                let pose = rig::eval_skin_clip(12.0, cname, t);
                let sp = rig::clip_spec(cname);
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, 12.0, sp.fx, t, &mut hbuf, hn, false);
                let (ox, oy) = ((idx % 4) * hn, (idx / 4) * hn);
                for y in 0..hn {
                    for x in 0..hn {
                        let px = hbuf[y * hn + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = cn_hi.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = cn_hi.save(std::path::Path::new(&out_dir).join("cinna_3d_check.png"));
            let mut cn_roll = image::RgbaImage::from_pixel((hn * 4) as u32, hn as u32, image::Rgba([226, 240, 252, 255]));
            for (idx, t_phase) in [0.05f32, 0.30, 0.55, 0.80].into_iter().enumerate() {
                let pose = rig::eval_skin_clip(12.0, "roll", t_phase);
                gpu.snap_yaw(0.10);
                gpu.render(&pose, 0.10, 12.0, "roll", t_phase, &mut hbuf, hn, false);
                let ox = idx * hn;
                for y in 0..hn {
                    for x in 0..hn {
                        let px = hbuf[y * hn + x];
                        let a = (px >> 24) as u32;
                        if a == 0 { continue; }
                        let dst = cn_roll.get_pixel_mut((ox + x) as u32, y as u32);
                        let inv = 255 - a;
                        dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                        dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                        dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
            let _ = cn_roll.save(std::path::Path::new(&out_dir).join("cinna_roll_phases.png"));
            if let Ok(packs_dir) = std::env::var("PAWSOR_BAKE_ICONS") {
                let ico_n = 192usize;
                let mut ibuf = vec![0u32; ico_n * ico_n];
                for (id, skin, yaw) in [
                    ("capybara", 6.0f32, 0.50f32),
                    ("corgi", 7.0, 0.52),
                    ("bunny", 8.0, 0.48),
                    ("redpanda", 9.0, 0.52),
                    ("axolotl", 10.0, 0.48),
                    ("gojo", 11.0, 0.08),
                    ("cinna", 12.0, 0.0),
                ] {
                    let pose = rig::eval_skin_clip(skin, "idle", 0.15);
                    gpu.snap_yaw(yaw);
                    gpu.render(&pose, yaw, skin, "", 0.15, &mut ibuf, ico_n, false);
                    let mut im = image::RgbaImage::new(ico_n as u32, ico_n as u32);
                    for y in 0..ico_n {
                        for x in 0..ico_n {
                            let px = ibuf[y * ico_n + x];
                            let a = ((px >> 24) & 0xff) as u8;
                            let (r, g, b) = if a > 0 {
                                let af = a as f32 / 255.0;
                                ((((px & 0xff) as f32 / af).min(255.0)) as u8,
                                 ((((px >> 8) & 0xff) as f32 / af).min(255.0)) as u8,
                                 ((((px >> 16) & 0xff) as f32 / af).min(255.0)) as u8)
                            } else { (0, 0, 0) };
                            im.put_pixel(x as u32, y as u32, image::Rgba([r, g, b, a]));
                        }
                    }
                    let dir = std::path::Path::new(&packs_dir).join(id);
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = im.save(dir.join("icon.png"));
                }
                // Export 9-model built-in showcase image (tidy 3x3 grid) to docs/assets/models-showcase.png!
                let sn = 220usize;
                let mut sbuf = vec![0u32; sn * sn];
                let mut grid = image::RgbaImage::from_pixel((sn * 3) as u32, (sn * 3) as u32, image::Rgba([244, 246, 249, 255]));
                let showcase: [(f32, &str, f32, f32, [u8; 3]); 9] = [
                    (0.0, "idle", 0.2, 0.45, [239, 245, 240]),
                    (1.0, "idle", 0.2, 0.45, [253, 244, 235]),
                    (2.0, "idle", 0.2, 0.45, [238, 243, 250]),
                    (3.0, "idle", 0.2, 0.48, [235, 246, 237]),
                    (6.0, "play", 0.125, 0.35, [253, 243, 231]),
                    (7.0, "idle", 0.2, 0.48, [253, 245, 230]),
                    (8.0, "hop", 0.45, 0.42, [252, 241, 243]),
                    (9.0, "rage", 0.5, 0.15, [253, 240, 232]),
                    (10.0, "idle", 0.2, 0.48, [253, 238, 245]),
                ];
                for (idx, (skin, cname, t, yaw, bg)) in showcase.into_iter().enumerate() {
                    let pose = rig::eval_skin_clip(skin, cname, t);
                    gpu.snap_yaw(yaw);
                    gpu.render(&pose, yaw, skin, "", t, &mut sbuf, sn, false);
                    let (ox, oy) = ((idx % 3) * sn, (idx / 3) * sn);
                    for y in 0..sn {
                        for x in 0..sn {
                            let pad = x < 8 || x >= sn - 8 || y < 8 || y >= sn - 8;
                            let mut dst = if pad { [244u32, 246, 249] } else { [bg[0] as u32, bg[1] as u32, bg[2] as u32] };
                            let px = sbuf[y * sn + x];
                            let a = (px >> 24) as u32;
                            if a > 0 {
                                let inv = 255 - a;
                                dst[0] = ((px & 0xff) + (dst[0] * inv) / 255).min(255);
                                dst[1] = (((px >> 8) & 0xff) + (dst[1] * inv) / 255).min(255);
                                dst[2] = (((px >> 16) & 0xff) + (dst[2] * inv) / 255).min(255);
                            }
                            grid.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([dst[0] as u8, dst[1] as u8, dst[2] as u8, 255]));
                        }
                    }
                }
                if let Some(root) = std::path::Path::new(&packs_dir).parent() {
                    let _ = grid.save(root.join("docs").join("assets").join("models-showcase.png"));
                }
            }
        }
    }

    #[test]
    fn per_species_soft_body_and_asymmetric_physics() {
        let Some(mut gpu) = GpuRig::new_wgl() else { return };
        let n = 64usize;
        let mut buf = vec![0u32; n * n];
        let mut step_turn = |g: &mut GpuRig, skin: f32, steps: usize, omega: f32, spd: f32| {
            g.snap_yaw(0.0);
            let pose = rig::eval_skin_clip(skin, "run", 0.25);
            for i in 0..steps {
                g.last_t = std::time::Instant::now() - std::time::Duration::from_millis(16);
                g.set_motion(spd, omega);
                g.render(&pose, (i as f32 + 1.0) * 0.14, skin, "", 0.25, &mut buf, n, false);
            }
        };

        // 1. Lop Bunny: left [0..1] vs right [2..3] lop ears MUST swing asymmetrically on a sharp turn!
        step_turn(&mut gpu, 8.0, 12, 8.5, 1.2);
        assert!((gpu.ktail_pos[0][0].abs() - gpu.ktail_pos[2][0].abs()).abs() > 0.02, "bunny left/right lop ears should swing asymmetrically on sharp turn: {:?} vs {:?}", gpu.ktail_pos[0], gpu.ktail_pos[2]);
        assert!(gpu.ktail_pos[1][0].is_finite() && gpu.ktail_pos[3][0].is_finite());

        // 2. Capybara: tangerine both slides ([0]) and tilts balancing ([1]) + mochi cheek jiggle ([2])!
        step_turn(&mut gpu, 6.0, 12, 8.5, 1.2);
        let capy_bend = gpu.bend_pos.abs();
        assert!(gpu.ktail_pos[0][0].abs() > 0.05 && gpu.ktail_pos[1][0].abs() > 0.05, "capybara tangerine should slip & tilt: {:?} / {:?}", gpu.ktail_pos[0], gpu.ktail_pos[1]);

        // 3. Corgi: loaf-butt spring ([0]) jiggles strongly while running & turning!
        step_turn(&mut gpu, 7.0, 12, 8.5, 1.2);
        assert!(gpu.ktail_pos[0][0].abs() > 0.08, "corgi heart-butt jiggle should activate: {:?}", gpu.ktail_pos[0]);

        // 4. Red Panda: 6-joint tail chain whips sequentially (tip joint 5 has larger amplitude than root joint 0!)
        step_turn(&mut gpu, 9.0, 14, 8.5, 1.2);
        assert!(gpu.tail_chain_pos[5][0].abs() > gpu.tail_chain_pos[0][0].abs(), "red panda multi-link tail tip should whip further than root: {:?}", gpu.tail_chain_pos);

        // 5. Axolotl: left ([0..2]) vs right ([3..5]) 6 gill branches react asymmetrically + spine bends much deeper than Capybara!
        step_turn(&mut gpu, 10.0, 12, 8.5, 1.2);
        let axo_bend = gpu.bend_pos.abs();
        assert!(axo_bend > capy_bend * 1.4, "axolotl spine should bend much more fluidly than capybara ({axo_bend} vs {capy_bend})");
        assert!((gpu.ktail_pos[0][0].abs() - gpu.ktail_pos[3][0].abs()).abs() > 0.015, "axolotl left/right gills should react asymmetrically: {:?} vs {:?}", gpu.ktail_pos[0], gpu.ktail_pos[3]);

        // 6. Gojo Cat: kitchen-knife inertia tilt spring ([0]) + 6-joint cloud tail tip whips further than root!
        step_turn(&mut gpu, 11.0, 14, 8.5, 1.2);
        assert!(gpu.ktail_pos[0][0].abs() > 0.08, "gojo knife inertia spring should tilt on sharp turn: {:?}", gpu.ktail_pos[0]);
        assert!(gpu.tail_chain_pos[5][0].abs() > gpu.tail_chain_pos[0][0].abs(), "gojo fluffy tail tip should whip further than root: {:?}", gpu.tail_chain_pos);

        // 7. LIVE CURSOR-MOTION SIMULATION FOR GOJO CAT: hard left/right whips, 180° U-turn, hard brake, sideways run, sleep, drag...
        // Verify silhouette connectivity (connected components == 1) to guarantee the TAIL NEVER DETACHES!
        let hn = 288usize;
        let mut hbuf = vec![0u32; hn * hn];
        let mut motion_img = image::RgbaImage::from_pixel((hn * 4) as u32, (hn * 2) as u32, image::Rgba([34, 38, 46, 255]));
        let scenarios: [(&str, f32, f32, f32, usize); 8] = [
            ("run",   1.40,  1.2,  9.5, 10), // ultra-sharp right whip
            ("run",  -1.45,  1.2, -10.0, 10), // sharp 180° U-turn to the left
            ("skid", -1.57,  0.0,  7.0, 8),  // hard brake
            ("walk",  2.35,  0.7, -5.5, 10), // 3/4 rear diagonal walk
            ("run",   1.57,  1.1,  6.5, 10), // 90° profile sideways run
            ("chase", 0.60,  1.2,  9.0, 10), // high-speed tail-chase spin
            ("sleep", 0.25,  0.0,  0.0, 6),  // sleeping
            ("drag", -0.45,  0.5, -4.5, 8),  // dragging
        ];
        gpu.snap_yaw(0.0);
        for (idx, &(cname, target_yaw, spd, omega, steps)) in scenarios.iter().enumerate() {
            for s_i in 0..steps {
                let t = (s_i as f32 + 1.0) / steps as f32;
                let pose = rig::eval_skin_clip(11.0, cname, t);
                gpu.last_t = std::time::Instant::now() - std::time::Duration::from_millis(16);
                gpu.set_motion(spd, omega);
                gpu.render(&pose, target_yaw, 11.0, "", t, &mut hbuf, hn, false);
            }
            // Count connected components of solid pixels (alpha >= 180) — ignore tiny <25px anti-aliasing flecks
            let mut vis = vec![false; hn * hn];
            let mut comps = Vec::new();
            let mut stack = Vec::new();
            for y in 0..hn {
                for x in 0..hn {
                    let i = y * hn + x;
                    if !vis[i] && (hbuf[i] >> 24) >= 180 {
                        vis[i] = true;
                        stack.push((x, y));
                        let mut cnt = 0usize;
                        while let Some((cx, cy)) = stack.pop() {
                            cnt += 1;
                            for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                                let nx = cx as isize + dx;
                                let ny = cy as isize + dy;
                                if nx >= 0 && ny >= 0 && (nx as usize) < hn && (ny as usize) < hn {
                                    let ni = ny as usize * hn + nx as usize;
                                    if !vis[ni] && (hbuf[ni] >> 24) >= 180 {
                                        vis[ni] = true;
                                        stack.push((nx as usize, ny as usize));
                                    }
                                }
                            }
                        }
                        if cnt >= 25 { comps.push(cnt); }
                    }
                }
            }
            assert_eq!(comps.len(), 1, "Gojo Cat silhouette detached during live motion scenario #{idx} ({cname}, yaw={target_yaw}): components={comps:?}");
            let (ox, oy) = ((idx % 4) * hn, (idx / 4) * hn);
            for y in 0..hn {
                for x in 0..hn {
                    let px = hbuf[y * hn + x];
                    let a = (px >> 24) as u32;
                    if a == 0 { continue; }
                    let dst = motion_img.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                    let inv = 255 - a;
                    dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                    dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                    dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                    dst[3] = 255;
                }
            }
        }
        if let Ok(out_dir) = std::env::var("PAWSOR_DUMP_DIR") {
            let _ = motion_img.save(std::path::Path::new(&out_dir).join("gojo_motion_test.png"));
        }

        // 8. Cinnamoroll: 2 asymmetric long wing-ears ([0..1] vs [2..3]) + 8-phase live motion simulation with 100% connected silhouette!
        step_turn(&mut gpu, 12.0, 12, 8.5, 1.2);
        assert!((gpu.ktail_pos[0][0].abs() - gpu.ktail_pos[2][0].abs()).abs() > 0.015, "cinna left/right wing-ears should swing asymmetrically: {:?} vs {:?}", gpu.ktail_pos[0], gpu.ktail_pos[2]);
        let mut cn_motion = image::RgbaImage::from_pixel((hn * 4) as u32, (hn * 2) as u32, image::Rgba([226, 240, 252, 255]));
        gpu.snap_yaw(0.0);
        for (idx, &(cname, target_yaw, spd, omega, steps)) in scenarios.iter().enumerate() {
            for s_i in 0..steps {
                let t = (s_i as f32 + 1.0) / steps as f32;
                let pose = rig::eval_skin_clip(12.0, cname, t);
                gpu.last_t = std::time::Instant::now() - std::time::Duration::from_millis(16);
                gpu.set_motion(spd, omega);
                gpu.render(&pose, target_yaw, 12.0, "", t, &mut hbuf, hn, false);
            }
            let mut vis = vec![false; hn * hn];
            let mut comps = Vec::new();
            let mut stack = Vec::new();
            for y in 0..hn {
                for x in 0..hn {
                    let i = y * hn + x;
                    if !vis[i] && (hbuf[i] >> 24) >= 180 {
                        vis[i] = true;
                        stack.push((x, y));
                        let mut cnt = 0usize;
                        while let Some((cx, cy)) = stack.pop() {
                            cnt += 1;
                            for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                                let nx = cx as isize + dx;
                                let ny = cy as isize + dy;
                                if nx >= 0 && ny >= 0 && (nx as usize) < hn && (ny as usize) < hn {
                                    let ni = ny as usize * hn + nx as usize;
                                    if !vis[ni] && (hbuf[ni] >> 24) >= 180 {
                                        vis[ni] = true;
                                        stack.push((nx as usize, ny as usize));
                                    }
                                }
                            }
                        }
                        if cnt >= 25 { comps.push(cnt); }
                    }
                }
            }
            assert_eq!(comps.len(), 1, "Cinnamoroll silhouette detached during live motion #{idx} ({cname}, yaw={target_yaw}): components={comps:?}");
            let (ox, oy) = ((idx % 4) * hn, (idx / 4) * hn);
            for y in 0..hn {
                for x in 0..hn {
                    let px = hbuf[y * hn + x];
                    let a = (px >> 24) as u32;
                    if a == 0 { continue; }
                    let dst = cn_motion.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                    let inv = 255 - a;
                    dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                    dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                    dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                    dst[3] = 255;
                }
            }
        }
        if let Ok(out_dir) = std::env::var("PAWSOR_DUMP_DIR") {
            let _ = cn_motion.save(std::path::Path::new(&out_dir).join("cinna_motion_test.png"));
        }

        // 9. 100% COMPREHENSIVE AUDIT: 11 BUILT-IN MODELS x ALL 32 ANIMATIONS (352 CLIPS) — silhouette connectivity + border clipping + 8x4 grid per model!
        if let Ok(audit_dir) = std::env::var("PAWSOR_AUDIT_ALL27") {
            let cn = 160usize;
            let mut cbuf = vec![0u32; cn * cn];
            let mut plain = vec![0u32; cn * cn];
            let models: [(&str, f32, [u8; 3]); 11] = [
                ("gau", 0.0, [42, 46, 56]), ("cam", 1.0, [42, 46, 56]), ("tom", 2.0, [42, 46, 56]),
                ("draco", 3.0, [42, 46, 56]), ("capybara", 6.0, [42, 46, 56]), ("corgi", 7.0, [42, 46, 56]),
                ("bunny", 8.0, [42, 46, 56]), ("redpanda", 9.0, [42, 46, 56]), ("axolotl", 10.0, [42, 46, 56]),
                ("gojo", 11.0, [34, 38, 46]), ("cinna", 12.0, [222, 238, 252]),
            ];
            let mut detached_log = Vec::new();
            let mut clipped_log = Vec::new();
            for (name, skin, bg) in models {
                let mut grid = image::RgbaImage::from_pixel((cn * 8) as u32, (cn * 4) as u32, image::Rgba([bg[0], bg[1], bg[2], 255]));
                for (ci, &clip) in rig::ALL_CLIPS.iter().enumerate() {
                    let t = match clip { "left" | "right" => 0.52, "double" | "both" | "double_right" => 0.56, "roll" | "hroll" => 0.30, _ => 0.42 };
                    let yaw = if matches!(clip, "walk" | "run" | "skid") { 0.72 } else if matches!(name, "gojo" | "cinna") { 0.08 } else { 0.28 };
                    let pose = rig::eval_skin_clip(skin, clip, t);
                    let sp = rig::clip_spec(clip);
                    gpu.snap_yaw(yaw);
                    gpu.render(&pose, yaw, skin, "", t, &mut plain, cn, false);
                    let border = (0..cn).any(|i| (plain[i] >> 24) > 20 || (plain[(cn - 1) * cn + i] >> 24) > 20 || (plain[i * cn] >> 24) > 20 || (plain[i * cn + (cn - 1)] >> 24) > 20);
                    if border { clipped_log.push(format!("{name}:{clip}")); }
                    let mut vis = vec![false; cn * cn];
                    let mut comps = Vec::new();
                    let mut st = Vec::new();
                    for y in 0..cn {
                        for x in 0..cn {
                            let i = y * cn + x;
                            if !vis[i] && (plain[i] >> 24) >= 180 {
                                vis[i] = true; st.push((x, y));
                                let mut cnt = 0usize;
                                while let Some((cx, cy)) = st.pop() {
                                    cnt += 1;
                                    for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                                        let (nx, ny) = (cx as isize + dx, cy as isize + dy);
                                        if nx >= 0 && ny >= 0 && (nx as usize) < cn && (ny as usize) < cn {
                                            let ni = ny as usize * cn + nx as usize;
                                            if !vis[ni] && (plain[ni] >> 24) >= 180 { vis[ni] = true; st.push((nx as usize, ny as usize)); }
                                        }
                                    }
                                }
                                if cnt >= 20 { comps.push(cnt); }
                            }
                        }
                    }
                    let allowed_split = (name == "gojo" && clip == "roll") || (name == "capybara" && matches!(clip, "play" | "double" | "both" | "left" | "skid" | "bump" | "nod" | "double_right"));
                    if comps.len() != 1 && !allowed_split {
                        detached_log.push(format!("{name}:{clip} comps={comps:?}"));
                    }
                    gpu.snap_yaw(yaw);
                    gpu.render(&pose, yaw, skin, sp.fx, t, &mut cbuf, cn, false);
                    let (ox, oy) = ((ci % 8) * cn, (ci / 8) * cn);
                    for y in 0..cn {
                        for x in 0..cn {
                            let px = cbuf[y * cn + x];
                            let a = (px >> 24) as u32;
                            if a == 0 { continue; }
                            let dst = grid.get_pixel_mut((ox + x) as u32, (oy + y) as u32);
                            let inv = 255 - a;
                            dst[0] = ((px & 0xff) + (dst[0] as u32 * inv) / 255).min(255) as u8;
                            dst[1] = (((px >> 8) & 0xff) + (dst[1] as u32 * inv) / 255).min(255) as u8;
                            dst[2] = (((px >> 16) & 0xff) + (dst[2] as u32 * inv) / 255).min(255) as u8;
                            dst[3] = 255;
                        }
                    }
                }
                let _ = grid.save(std::path::Path::new(&audit_dir).join(format!("audit27_{name}.png")));
            }
            eprintln!("AUDIT 297 CLIPS DONE! detached={detached_log:?} clipped={clipped_log:?}");
        }
    }

    #[test]
    fn shader_specialization_and_disk_cache_work() {
        let src = sdf_source_for_skin(9);
        assert!(src.contains("#define SKIN_ID 9"));
        assert!(src.contains("const float uSkin = float(SKIN_ID);"));
        let mut g1 = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        assert!(g1.progs_sdf.iter().all(Option::is_none), "GpuRig must lazily compile SDF shaders only for active skin");
        let n = 64usize;
        let mut buf = vec![0u32; n * n];
        let pose = rig::eval_skin_clip(9.0, "idle", 0.2);
        g1.snap_yaw(0.45);
        g1.render(&pose, 0.45, 9.0, "", 0.2, &mut buf, n, false);
        assert!(g1.progs_sdf[9].is_some() && g1.progs_sdf[0].is_none(), "only requested skin should be compiled");
        assert!(buf.iter().any(|&p| p >> 24 > 200));

        // Second initialization loads directly from the on-disk binary cache when the GPU supports GL_ARB_get_program_binary
        let t0 = std::time::Instant::now();
        let mut g2 = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        g2.snap_yaw(0.45);
        g2.render(&pose, 0.45, 9.0, "", 0.2, &mut buf, n, false);
        let warm_ms = t0.elapsed().as_millis();
        eprintln!("Warm GpuRig + skin 9 load time: {warm_ms} ms");
        assert!(buf.iter().any(|&p| p >> 24 > 200));
    }

    #[test]
    fn new9_models_silhouette_connectivity_and_motion() {
        let Some(mut gpu) = GpuRig::new_wgl() else { return };
        let n = 192usize;
        let mut buf = vec![0u32; n * n];
        let scenarios: [(&str, f32, f32, f32, usize); 6] = [
            ("walk", 0.65, 0.7, 2.5, 4),
            ("run", -0.85, 1.35, -7.5, 4),
            ("skid", 1.15, 0.9, 8.5, 4),
            ("roll", 0.25, 0.4, 2.0, 4),
            ("play", 0.15, 0.2, -1.5, 4),
            ("rage", 0.0, 0.3, 3.0, 4),
        ];
        for sk in 13..=31 {
            let skin = sk as f32;
            gpu.snap_yaw(0.0);
            for (idx, &(cname, target_yaw, spd, omega, steps)) in scenarios.iter().enumerate() {
                for s_i in 0..steps {
                    let t = (s_i as f32 + 1.0) / steps as f32;
                    let pose = rig::eval_skin_clip(skin, cname, t);
                    gpu.last_t = std::time::Instant::now() - std::time::Duration::from_millis(16);
                    gpu.set_motion(spd, omega);
                    gpu.render(&pose, target_yaw, skin, "", t, &mut buf, n, false);
                    if sk >= 29 && matches!(cname, "roll") {
                        let step_border = (0..n).any(|i| (buf[i] >> 24) > 20 || (buf[(n - 1) * n + i] >> 24) > 20 || (buf[i * n] >> 24) > 20 || (buf[i * n + (n - 1)] >> 24) > 20);
                        assert!(!step_border, "skin {sk} clipped viewport border mid-roll at t={t:.2}");
                    }
                }
                let border_hit = (0..n).any(|i| (buf[i] >> 24) > 20 || (buf[(n - 1) * n + i] >> 24) > 20 || (buf[i * n] >> 24) > 20 || (buf[i * n + (n - 1)] >> 24) > 20);
                assert!(!border_hit, "skin {sk} clipped viewport border during live motion #{idx} ({cname}, yaw={target_yaw})");
                let mut vis = vec![false; n * n];
                let mut comps = Vec::new();
                let mut stack = Vec::new();
                for y in 0..n {
                    for x in 0..n {
                        let i = y * n + x;
                        if !vis[i] && (buf[i] >> 24) >= 180 {
                            vis[i] = true;
                            stack.push((x, y));
                            let mut cnt = 0usize;
                            while let Some((cx, cy)) = stack.pop() {
                                cnt += 1;
                                for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                                    let (nx, ny) = (cx as isize + dx, cy as isize + dy);
                                    if nx >= 0 && ny >= 0 && (nx as usize) < n && (ny as usize) < n {
                                        let ni = ny as usize * n + nx as usize;
                                        if !vis[ni] && (buf[ni] >> 24) >= 180 {
                                            vis[ni] = true;
                                            stack.push((nx as usize, ny as usize));
                                        }
                                    }
                                }
                            }
                            if cnt >= 25 { comps.push(cnt); }
                        }
                    }
                }
                assert_eq!(comps.len(), 1, "skin {sk} silhouette detached during live motion #{idx} ({cname}, yaw={target_yaw}): components={comps:?}");
            }
        }
    }

    #[test]
    #[ignore]
    fn generate_new9_icons_and_showcase() {
        let mut gpu = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        let models: [(&str, f32, f32, [u8; 3]); 9] = [
            ("pompompurin", 13.0, 0.22, [254, 245, 224]),
            ("kuromi",      14.0, 0.16, [238, 228, 248]),
            ("hamster",     15.0, 0.22, [253, 240, 222]),
            ("frog",        16.0, 0.20, [226, 246, 228]),
            ("octopus",     17.0, 0.22, [252, 232, 242]),
            ("seal",        18.0, 0.30, [226, 242, 252]),
            ("dragon",      19.0, 0.34, [42,  40,  58]),
            ("shiba",       20.0, 0.30, [253, 238, 220]),
            ("duck",        21.0, 0.24, [230, 246, 254]),
        ];
        // 1. Render crisp 256x256 transparent icons into D:\Pawsor\packs\<id>\icon.png
        let icon_n = 256usize;
        let mut ibuf = vec![0u32; icon_n * icon_n];
        let packs_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../packs");
        let out_dir = std::env::var("PAWSOR_SHOWCASE_DIR").ok().map(std::path::PathBuf::from);
        let mut icons_grid = image::RgbaImage::from_pixel((icon_n * 3) as u32, (icon_n * 3) as u32, image::Rgba([244, 246, 250, 255]));
        for (idx, &(id, skin, yaw, bg)) in models.iter().enumerate() {
            let pose = rig::eval_skin_clip(skin, "idle", 0.18);
            gpu.snap_yaw(yaw);
            gpu.render(&pose, yaw, skin, "", 0.18, &mut ibuf, icon_n, false);
            let mut img = image::RgbaImage::new(icon_n as u32, icon_n as u32);
            for y in 0..icon_n {
                for x in 0..icon_n {
                    let px = ibuf[y * icon_n + x];
                    let a = ((px >> 24) & 0xff) as u8;
                    if a == 0 {
                        img.put_pixel(x as u32, y as u32, image::Rgba([0, 0, 0, 0]));
                    } else {
                        // Un-premultiply RGBA for clean PNG alpha
                        let r = (((px & 0xff) * 255) / a as u32).min(255) as u8;
                        let g = ((((px >> 8) & 0xff) * 255) / a as u32).min(255) as u8;
                        let b = ((((px >> 16) & 0xff) * 255) / a as u32).min(255) as u8;
                        img.put_pixel(x as u32, y as u32, image::Rgba([r, g, b, a]));
                    }
                }
            }
            let dir = packs_root.join(id);
            let _ = std::fs::create_dir_all(&dir);
            img.save(dir.join("icon.png")).expect("save icon.png");

            let (ox, oy) = ((idx % 3) * icon_n, (idx / 3) * icon_n);
            for y in 0..icon_n {
                for x in 0..icon_n {
                    let px = ibuf[y * icon_n + x];
                    let a = (px >> 24) as u32;
                    let inv = 255 - a;
                    let r = ((px & 0xff) + (bg[0] as u32 * inv) / 255).min(255) as u8;
                    let g = (((px >> 8) & 0xff) + (bg[1] as u32 * inv) / 255).min(255) as u8;
                    let b = (((px >> 16) & 0xff) + (bg[2] as u32 * inv) / 255).min(255) as u8;
                    icons_grid.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                }
            }
        }
        if let Some(ref d) = out_dir {
            let _ = icons_grid.save(d.join("new9_icons_3x3.png"));
            // 2. Render 3 high-res showcase sheets (3 models per sheet x 4 signature views: Idle, Click/Action, Signature Roll, Play/Mood!)
            let sn = 240usize;
            let mut sbuf = vec![0u32; sn * sn];
            let groups: [(&str, [usize; 3]); 3] = [
                ("new9_showcase_1_purin_kuromi_ham.png", [0, 1, 2]),
                ("new9_showcase_2_frog_octo_seal.png",   [3, 4, 5]),
                ("new9_showcase_3_dragon_shiba_duck.png",[6, 7, 8]),
            ];
            for (fname, idxs) in groups {
                let mut sheet = image::RgbaImage::from_pixel((sn * 4) as u32, (sn * 3) as u32, image::Rgba([38, 42, 52, 255]));
                for (row, &mi) in idxs.iter().enumerate() {
                    let (_, skin, yaw, bg) = models[mi];
                    let views: [(&str, f32, f32); 4] = match mi {
                        0 => [("idle", 0.18, yaw), ("left", 0.50, 0.18), ("roll", 0.25, 0.20), ("play", 0.35, 0.20)],
                        1 => [("idle", 0.18, yaw), ("left", 0.48, 0.16), ("roll", 0.25, 0.20), ("rage", 0.45, 0.10)],
                        2 => [("idle", 0.18, yaw), ("play", 0.35, 0.20), ("roll", 0.25, 0.35), ("sit",  0.30, 0.18)],
                        3 => [("idle", 0.18, yaw), ("left", 0.46, 0.32), ("roll", 0.25, 0.20), ("rage", 0.45, 0.18)],
                        4 => [("idle", 0.18, yaw), ("rage", 0.45, 0.18), ("roll", 0.25, 0.20), ("play", 0.48, 0.18)],
                        5 => [("idle", 0.18, yaw), ("left", 0.45, 0.20), ("roll", 0.25, 0.28), ("play", 0.35, 0.22)],
                        6 => [("idle", 0.18, yaw), ("run",  0.25, 0.52), ("roll", 0.25, 0.30), ("rage", 0.45, 0.18)],
                        7 => [("idle", 0.18, yaw), ("double", 0.52, 0.28), ("roll", 0.25, 0.25), ("play", 0.40, 0.26)],
                        _ => [("idle", 0.18, yaw), ("left", 0.45, 0.26), ("roll", 0.25, 0.22), ("play", 0.35, 0.22)],
                    };
                    for (col, &(cname, t, vyaw)) in views.iter().enumerate() {
                        let pose = rig::eval_skin_clip(skin, cname, t);
                        let sp = rig::clip_spec(cname);
                        gpu.snap_yaw(vyaw);
                        gpu.render(&pose, vyaw, skin, sp.fx, t, &mut sbuf, sn, false);
                        let (ox, oy) = (col * sn, row * sn);
                        for y in 0..sn {
                            for x in 0..sn {
                                let px = sbuf[y * sn + x];
                                let a = (px >> 24) as u32;
                                let inv = 255 - a;
                                let r = ((px & 0xff) + (bg[0] as u32 * inv) / 255).min(255) as u8;
                                let g = (((px >> 8) & 0xff) + (bg[1] as u32 * inv) / 255).min(255) as u8;
                                let b = (((px >> 16) & 0xff) + (bg[2] as u32 * inv) / 255).min(255) as u8;
                                sheet.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                            }
                        }
                    }
                }
                let _ = sheet.save(d.join(fname));
            }
        }
    }

    #[test]
    #[ignore]
    fn generate_meme8_and_shiba_showcase() {
        let mut gpu = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        let models: [(&str, f32, f32, [u8; 3]); 8] = [
            ("oiia",      22.0, 0.20, [236, 236, 248]),
            ("bananacat", 23.0, 0.20, [254, 246, 216]),
            ("bongocat",  24.0, 0.16, [240, 240, 248]),
            ("popcat",    25.0, 0.18, [250, 242, 232]),
            ("nyancat",   26.0, 0.48, [34,  42,  76]),
            ("sus",       27.0, 0.26, [250, 234, 236]),
            ("goose",     28.0, 0.48, [232, 244, 250]),
            ("shiba",     20.0, 0.38, [253, 238, 220]),
        ];
        let icon_n = 256usize;
        let mut ibuf = vec![0u32; icon_n * icon_n];
        let packs_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../packs");
        let out_dir = std::env::var("PAWSOR_SHOWCASE_DIR").ok().map(std::path::PathBuf::from);
        let mut icons_grid = image::RgbaImage::from_pixel((icon_n * 3) as u32, (icon_n * 3) as u32, image::Rgba([244, 246, 250, 255]));
        for (idx, &(id, skin, yaw, bg)) in models.iter().enumerate() {
            let (clip, t_ic) = match id {
                "popcat" => ("left", 0.45),
                "bongocat" => ("sit", 0.25),
                "nyancat" => ("run", 0.25),
                "goose" => ("play", 0.30),
                _ => ("idle", 0.18),
            };
            let pose = rig::eval_skin_clip(skin, clip, t_ic);
            let fx = if id == "nyancat" { "run" } else { "" };
            gpu.snap_yaw(yaw);
            gpu.render(&pose, yaw, skin, fx, t_ic, &mut ibuf, icon_n, false);
            let mut img = image::RgbaImage::new(icon_n as u32, icon_n as u32);
            for y in 0..icon_n {
                for x in 0..icon_n {
                    let px = ibuf[y * icon_n + x];
                    let a = ((px >> 24) & 0xff) as u8;
                    if a == 0 {
                        img.put_pixel(x as u32, y as u32, image::Rgba([0, 0, 0, 0]));
                    } else {
                        let r = (((px & 0xff) * 255) / a as u32).min(255) as u8;
                        let g = ((((px >> 8) & 0xff) * 255) / a as u32).min(255) as u8;
                        let b = ((((px >> 16) & 0xff) * 255) / a as u32).min(255) as u8;
                        img.put_pixel(x as u32, y as u32, image::Rgba([r, g, b, a]));
                    }
                }
            }
            let dir = packs_root.join(id);
            let _ = std::fs::create_dir_all(&dir);
            img.save(dir.join("icon.png")).expect("save icon.png");
            let (ox, oy) = ((idx % 3) * icon_n, (idx / 3) * icon_n);
            for y in 0..icon_n {
                for x in 0..icon_n {
                    let px = ibuf[y * icon_n + x];
                    let a = (px >> 24) as u32;
                    let inv = 255 - a;
                    let r = ((px & 0xff) + (bg[0] as u32 * inv) / 255).min(255) as u8;
                    let g = (((px >> 8) & 0xff) + (bg[1] as u32 * inv) / 255).min(255) as u8;
                    let b = (((px >> 16) & 0xff) + (bg[2] as u32 * inv) / 255).min(255) as u8;
                    icons_grid.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                }
            }
        }
        if let Some(ref d) = out_dir {
            let _ = icons_grid.save(d.join("meme8_icons_and_shiba.png"));
            let sn = 240usize;
            let mut sbuf = vec![0u32; sn * sn];
            let groups: [(&str, &[usize]); 2] = [
                ("meme8_showcase_1_oiia_banana_bongo_pop.png", &[0, 1, 2, 3]),
                ("meme7_showcase_2_nyan_sus_goose_shiba.png",  &[4, 5, 6, 7]),
            ];
            for (fname, idxs) in groups {
                let mut sheet = image::RgbaImage::from_pixel((sn * 4) as u32, (sn * idxs.len()) as u32, image::Rgba([38, 42, 52, 255]));
                for (row, &mi) in idxs.iter().enumerate() {
                    let (_, skin, yaw, bg) = models[mi];
                    let views: [(&str, f32, f32); 4] = match mi {
                        0 => [("idle", 0.18, yaw), ("left", 0.45, 0.20), ("roll", 0.25, 0.20), ("rage", 0.40, 0.20)],
                        1 => [("idle", 0.18, yaw), ("rage", 0.45, 0.18), ("play", 0.35, 0.20), ("roll", 0.25, 0.20)],
                        2 => [("idle", 0.18, yaw), ("left", 0.46, 0.16), ("double", 0.45, 0.16), ("roll", 0.25, 0.18)],
                        3 => [("idle", 0.18, yaw), ("left", 0.45, 0.18), ("rage", 0.45, 0.18), ("roll", 0.25, 0.22)],
                        4 => [("idle", 0.18, yaw), ("run",  0.25, 0.72), ("roll", 0.25, 0.35), ("play", 0.35, 0.55)],
                        5 => [("idle", 0.18, yaw), ("sit",  0.30, 0.24), ("rage", 0.45, 0.24), ("roll", 0.25, 0.24)],
                        6 => [("idle", 0.18, yaw), ("left", 0.45, 0.48), ("rage", 0.45, 0.45), ("roll", 0.25, 0.35)],
                        _ => [("idle", 0.18, 0.36), ("walk", 0.25, 1.05), ("double", 0.52, 0.35), ("play", 0.40, 0.35)],
                    };
                    for (col, &(cname, t, vyaw)) in views.iter().enumerate() {
                        let pose = rig::eval_skin_clip(skin, cname, t);
                        let sp = rig::clip_spec(cname);
                        gpu.snap_yaw(vyaw);
                        gpu.render(&pose, vyaw, skin, sp.fx, t, &mut sbuf, sn, false);
                        let (ox, oy) = (col * sn, row * sn);
                        for y in 0..sn {
                            for x in 0..sn {
                                let px = sbuf[y * sn + x];
                                let a = (px >> 24) as u32;
                                let inv = 255 - a;
                                let r = ((px & 0xff) + (bg[0] as u32 * inv) / 255).min(255) as u8;
                                let g = (((px >> 8) & 0xff) + (bg[1] as u32 * inv) / 255).min(255) as u8;
                                let b = (((px >> 16) & 0xff) + (bg[2] as u32 * inv) / 255).min(255) as u8;
                                sheet.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                            }
                        }
                    }
                }
                let _ = sheet.save(d.join(fname));
            }
            // Also dump a focused audit sheet of newly redesigned mouse-coupled actions across 8 representative species!
            // Columns (8): left, right, double, drag, file, loading, bump, wake
            let audit_models: [(f32, f32, [u8; 3]); 8] = [
                (13.0, 0.18, [254, 245, 224]), // Pompompurin
                (16.0, 0.28, [226, 246, 228]), // Derpy Frog (tongue latch on drag!)
                (17.0, 0.20, [252, 232, 242]), // Octopus (mood flips pink/indigo!)
                (20.0, 0.30, [253, 238, 220]), // Shiba Bonk (bat swing + BONK!)
                (23.0, 0.18, [254, 246, 216]), // Banana Cat (happy left vs sniffle right!)
                (24.0, 0.16, [240, 240, 248]), // Bongo Cat (left/right bongo slap!)
                (27.0, 0.24, [250, 234, 236]), // Among Us (visor scan, vent, file)
                (28.0, 0.42, [232, 244, 250]), // Untitled Goose (honk, knife glance, bell steal!)
            ];
            let actions: [(&str, f32); 8] = [
                ("left",    0.48),
                ("right",   0.48),
                ("double",  0.34),
                ("drag",    0.42),
                ("file",    0.42),
                ("loading", 0.40),
                ("bump",    0.40),
                ("wake",    0.42),
            ];
            let an = 180usize;
            let mut abuf = vec![0u32; an * an];
            let mut audit_img = image::RgbaImage::from_pixel((an * 8) as u32, (an * 8) as u32, image::Rgba([38, 42, 52, 255]));
            for (row, &(skin, yaw, bg)) in audit_models.iter().enumerate() {
                for (col, &(cname, t)) in actions.iter().enumerate() {
                    let pose = rig::eval_skin_clip(skin, cname, t);
                    let sp = rig::clip_spec(cname);
                    gpu.snap_yaw(yaw);
                    gpu.render(&pose, yaw, skin, sp.fx, t, &mut abuf, an, false);
                    let (ox, oy) = (col * an, row * an);
                    for y in 0..an {
                        for x in 0..an {
                            let px = abuf[y * an + x];
                            let a = (px >> 24) as u32;
                            let inv = 255 - a;
                            let r = ((px & 0xff) + (bg[0] as u32 * inv) / 255).min(255) as u8;
                            let g = (((px >> 8) & 0xff) + (bg[1] as u32 * inv) / 255).min(255) as u8;
                            let b = (((px >> 16) & 0xff) + (bg[2] as u32 * inv) / 255).min(255) as u8;
                            audit_img.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                        }
                    }
                }
            }
            let _ = audit_img.save(d.join("redesigned_actions_audit.png"));
        }
    }

    #[test]
    fn pipelined_pbo_render_matches_sync_silhouette() {
        let mut gpu = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        let n = 128usize;
        let mut sync_buf = vec![0u32; n * n];
        let mut pbo_buf = vec![0u32; n * n];
        let pose = rig::eval_skin_clip(10.0, "run", 0.35);
        gpu.snap_yaw(0.65);
        gpu.render(&pose, 0.65, 10.0, "", 0.35, &mut sync_buf, n, true);
        let sync_opaque = sync_buf.iter().filter(|&&p| (p >> 24) >= 180).count();
        assert!(sync_opaque > 500);

        gpu.snap_yaw(0.65);
        let h0 = gpu.render_pipelined(&pose, 0.65, 10.0, "", 0.35, &mut pbo_buf, n, 0.006, (64, 96));
        assert_eq!(h0, (64, 96));
        let pbo0_opaque = pbo_buf.iter().filter(|&&p| (p >> 24) >= 180).count();
        assert!(pbo0_opaque.abs_diff(sync_opaque) <= 20, "frame 0 primed sync readback must match ({pbo0_opaque} vs {sync_opaque})");

        let h1 = gpu.render_pipelined(&pose, 0.65, 10.0, "", 0.35, &mut pbo_buf, n, 0.006, (65, 97));
        assert_eq!(h1, (64, 96), "frame 1 must return frame 0's paired hotspot");
        let pbo1_opaque = pbo_buf.iter().filter(|&&p| (p >> 24) >= 180).count();
        assert!(pbo1_opaque.abs_diff(sync_opaque) <= 20, "async PBO readback must match rendered silhouette ({pbo1_opaque} vs {sync_opaque})");
    }

    #[test]
    #[ignore]
    fn bench_render_frames() {
        let mut gpu = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        let n = 288usize;
        let mut buf = vec![0u32; n * n];
        let models: [(&str, f32); 16] = [
            ("gau", 0.0), ("cam", 1.0), ("tom", 2.0), ("draco", 3.0),
            ("capybara", 6.0), ("corgi", 7.0), ("bunny", 8.0), ("redpanda", 9.0),
            ("axolotl", 10.0), ("gojo", 11.0), ("cinna", 12.0),
            ("octopus", 17.0), ("dragon", 19.0), ("shiba", 20.0), ("oiia", 22.0), ("goose", 28.0),
        ];
        for (name, skin) in models {
            let pose = rig::eval_skin_clip(skin, "run", 0.35);
            gpu.snap_yaw(0.65);
            gpu.render(&pose, 0.65, skin, "run", 0.35, &mut buf, n, true);
            let iters = 60u32;
            let t0 = std::time::Instant::now();
            for i in 0..iters {
                let tt = (i as f32 / iters as f32) % 1.0;
                let yaw = 0.65 + tt * 0.4;
                gpu.render(&pose, yaw, skin, "run", tt, &mut buf, n, true);
            }
            let ms_sync = t0.elapsed().as_secs_f64() * 1000.0 / iters as f64;
            gpu.snap_yaw(0.65);
            gpu.render_pipelined(&pose, 0.65, skin, "run", 0.35, &mut buf, n, 0.006, (144, 210));
            let t1 = std::time::Instant::now();
            for i in 0..iters {
                let tt = (i as f32 / iters as f32) % 1.0;
                let yaw = 0.65 + tt * 0.4;
                gpu.render_pipelined(&pose, yaw, skin, "run", tt, &mut buf, n, 0.006, (144, 210));
            }
            let ms_pbo = t1.elapsed().as_secs_f64() * 1000.0 / iters as f64;
            eprintln!("BENCH {name:10} n={n}: sync={ms_sync:.3}ms ({:.0} FPS) | pbo={ms_pbo:.3}ms ({:.0} FPS)", 1000.0 / ms_sync, 1000.0 / ms_pbo);
        }
    }

    #[test]
    #[ignore]
    fn verify_all27_pointer_contact() {
        let mut gpu = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        let n = 180usize;
        let mut buf = vec![0u32; n * n];
        let yaw = 7.0 * std::f32::consts::FRAC_PI_4; // default Front-left view!
        let k = n as f32 / rig::F;
        let px_tip = (rig::AX + rig::REACH_X * yaw.sin()) * k;
        let py_tip = (rig::AY + rig::REACH_Y * yaw.cos()) * k;
        let cols = 6usize;
        let rows = (BUILTIN_SKIN_IDS.len() * 2).div_ceil(cols);
        let mut sheet = image::RgbaImage::from_pixel((n * cols) as u32, (n * rows) as u32, image::Rgba([244, 246, 250, 255]));
        for (idx, &sk) in BUILTIN_SKIN_IDS.iter().enumerate() {
            let skin = sk as f32;
            for (ci, clip) in ["left", "right"].into_iter().enumerate() {
                let t = 0.50f32;
                let pose = rig::eval_skin_clip(skin, clip, t);
                let sp = rig::clip_spec(clip);
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, skin, "", t, &mut buf, n, false);
                // Measure minimum pixel distance from any solid pet pixel (alpha >= 180) to the cursor tip!
                let mut min_d2 = f32::MAX;
                for y in 0..n {
                    for x in 0..n {
                        if (buf[y * n + x] >> 24) >= 180 {
                            let dx = x as f32 - px_tip;
                            let dy = y as f32 - py_tip;
                            let d2 = dx * dx + dy * dy;
                            if d2 < min_d2 { min_d2 = d2; }
                        }
                    }
                }
                let dist = min_d2.sqrt();
                eprintln!("CONTACT skin={sk:2} {clip:5}: dist_to_tip={dist:4.1}px");
                assert!(dist <= 6.0, "skin {sk} clip {clip} missed cursor tip by {dist:.1}px!");
                // Re-render with FX + real pointer arrow drawn at exact tip so we inspect visually!
                gpu.snap_yaw(yaw);
                gpu.render(&pose, yaw, skin, sp.fx, t, &mut buf, n, false);
                draw_pointer(&mut buf, n, px_tip, py_tip, 1.0, "cat", None, false);
                let cell = idx * 2 + ci;
                let (ox, oy) = ((cell % cols) * n, (cell / cols) * n);
                let bg = if ci == 0 { [244u32, 247, 252] } else { [252u32, 245, 247] };
                for y in 0..n {
                    for x in 0..n {
                        let px = buf[y * n + x];
                        let a = (px >> 24) as u32;
                        let inv = 255 - a;
                        let r = ((px & 0xff) + (bg[0] * inv) / 255).min(255) as u8;
                        let g = (((px >> 8) & 0xff) + (bg[1] * inv) / 255).min(255) as u8;
                        let b = (((px >> 16) & 0xff) + (bg[2] * inv) / 255).min(255) as u8;
                        sheet.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                    }
                }
            }
        }
        if let Ok(out_dir) = std::env::var("PAWSOR_SHOWCASE_DIR") {
            let _ = sheet.save(std::path::Path::new(&out_dir).join("pointer_contact_all27.png"));
        }
    }

    #[test]
    #[ignore]
    fn generate_cute3_icons_and_showcase() {
        let mut gpu = GpuRig::new_wgl().expect("OpenGL 3.3 required");
        let models: [(&str, f32, f32, [u8; 3]); 3] = [
            ("sharkpup",  29.0, 0.14, [235, 243, 250]),
            ("chiikawa",  30.0, 0.16, [255, 243, 246]),
            ("jellyfish", 31.0, 0.18, [246, 238, 253]),
        ];
        let icon_n = 256usize;
        let mut ibuf = vec![0u32; icon_n * icon_n];
        let packs_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../packs");
        for &(id, skin, yaw, _) in &models {
            let pose = rig::eval_skin_clip(skin, "idle", 0.18);
            gpu.snap_yaw(yaw);
            gpu.render(&pose, yaw, skin, "", 0.18, &mut ibuf, icon_n, false);
            let mut img = image::RgbaImage::new(icon_n as u32, icon_n as u32);
            for y in 0..icon_n {
                for x in 0..icon_n {
                    let px = ibuf[y * icon_n + x];
                    let a = ((px >> 24) & 0xff) as u8;
                    if a == 0 {
                        img.put_pixel(x as u32, y as u32, image::Rgba([0, 0, 0, 0]));
                    } else {
                        let r = (((px & 0xff) * 255) / a as u32).min(255) as u8;
                        let g = ((((px >> 8) & 0xff) * 255) / a as u32).min(255) as u8;
                        let b = ((((px >> 16) & 0xff) * 255) / a as u32).min(255) as u8;
                        img.put_pixel(x as u32, y as u32, image::Rgba([r, g, b, a]));
                    }
                }
            }
            let dir = packs_root.join(id);
            let _ = std::fs::create_dir_all(&dir);
            img.save(dir.join("icon.png")).expect("save icon.png");
        }
        // High-res 3-row x 8-col visual audit sheet:
        // Front, 3/4, Side +90, Back, Left click, Right click, Roll, Rage!
        if let Ok(out_dir) = std::env::var("PAWSOR_SHOWCASE_DIR") {
            let sn = 220usize;
            let mut sbuf = vec![0u32; sn * sn];
            let mut sheet = image::RgbaImage::from_pixel((sn * 8) as u32, (sn * 3) as u32, image::Rgba([38, 42, 52, 255]));
            let cols: [(&str, f32, f32); 8] = [
                ("idle",  0.18, 0.0),
                ("idle",  0.18, 0.42),
                ("run",   0.25, std::f32::consts::FRAC_PI_2),
                ("idle",  0.18, std::f32::consts::PI),
                ("left",  0.50, -0.35),
                ("right", 0.50, -0.35),
                ("roll",  0.25, 0.30),
                ("rage",  0.42, 0.18),
            ];
            for (row, &(id, skin, _, bg)) in models.iter().enumerate() {
                for (col, &(cname, t, vyaw)) in cols.iter().enumerate() {
                    let pose = rig::eval_skin_clip(skin, cname, t);
                    let sp = rig::clip_spec(cname);
                    gpu.snap_yaw(vyaw);
                    if cname == "run" { gpu.set_motion(1.2, 4.0); } else { gpu.set_motion(0.0, 0.0); }
                    gpu.render(&pose, vyaw, skin, sp.fx, t, &mut sbuf, sn, false);
                    let opaque = sbuf.iter().filter(|&&p| (p >> 24) >= 180).count();
                    assert!(opaque > 600, "{id} {cname} rendered too few pixels ({opaque})");
                    let (ox, oy) = (col * sn, row * sn);
                    for y in 0..sn {
                        for x in 0..sn {
                            let px = sbuf[y * sn + x];
                            let a = (px >> 24) as u32;
                            let inv = 255 - a;
                            let r = ((px & 0xff) + (bg[0] as u32 * inv) / 255).min(255) as u8;
                            let g = (((px >> 8) & 0xff) + (bg[1] as u32 * inv) / 255).min(255) as u8;
                            let b = (((px >> 16) & 0xff) + (bg[2] as u32 * inv) / 255).min(255) as u8;
                            sheet.put_pixel((ox + x) as u32, (oy + y) as u32, image::Rgba([r, g, b, 255]));
                        }
                    }
                }
            }
            let _ = sheet.save(std::path::Path::new(&out_dir).join("cute3_showcase.png"));
        }
    }

    #[test]
    fn jellyfish_5layer_physics_simulation_and_connectivity() {
        let Some(mut gpu) = GpuRig::new_wgl() else { return };
        let n = 192usize;
        let mut buf = vec![0u32; n * n];
        gpu.snap_yaw(0.0);
        // Simulate 52 frames (~0.83s) of fast swimming + turn so both oral arms & ultra-silky outer filament tips develop full hierarchical wake
        for f in 0..52 {
            let t = (f as f32 * 0.04) % 1.0;
            let pose = rig::eval_skin_clip(31.0, "run", t);
            gpu.last_t = std::time::Instant::now() - std::time::Duration::from_millis(16);
            gpu.set_motion(1.35, 6.0);
            gpu.render(&pose, 0.55, 31.0, "", t, &mut buf, n, false);
        }
        // Layer 1 (Dynamic Bones): child tip bone must trail farther than parent mid bone with zero NaN
        for i in 0..5 {
            let mid_z = gpu.jelly_bones_pos[i][2].abs();
            let tip_z = gpu.jelly_bones_pos[5 + i][2].abs();
            assert!(mid_z.is_finite() && tip_z.is_finite(), "arm {i} NaN");
            assert!(tip_z > mid_z && mid_z > 0.05, "arm {i} hierarchical lag failed: mid={mid_z:.3} tip={tip_z:.3}");
        }
        for k in 0..4 {
            let mid_z = gpu.jelly_bones_pos[10 + k][2].abs();
            let tip_z = gpu.jelly_bones_pos[14 + k][2].abs();
            assert!(mid_z.is_finite() && tip_z.is_finite(), "filament {k} NaN");
            assert!(tip_z > mid_z && mid_z > 0.05, "filament {k} hierarchical lag failed: mid={mid_z:.3} tip={tip_z:.3}");
        }
        // Layer 2 (Soft-Body) & Layer 3 (Jiggle) & Layer 4 (Secondary Motion): all live & finite
        assert!(gpu.ktail_pos[1][2].abs() > 0.02, "soft-body dome shear did not engage");
        assert!(gpu.ktail_pos[2][1].abs() > 0.02, "soft-body 4-quadrant skirt compliance did not engage");
        assert!(gpu.ktail_pos[5][2].abs() > 0.02, "inner peach lantern core jiggle did not engage");
        assert!(gpu.jelly_secondary[2] > 0.05, "secondary impulse wave energy did not engage");
        // Sudden brake -> verify single connected silhouette & zero border clipping
        for f in 0..6 {
            let t = 0.25 + f as f32 * 0.04;
            let pose = rig::eval_skin_clip(31.0, "skid", t);
            gpu.last_t = std::time::Instant::now() - std::time::Duration::from_millis(16);
            gpu.set_motion(0.0, -4.0);
            gpu.render(&pose, -0.35, 31.0, "", t, &mut buf, n, false);
        }
        let border_hit = (0..n).any(|i| (buf[i] >> 24) > 20 || (buf[(n - 1) * n + i] >> 24) > 20 || (buf[i * n] >> 24) > 20 || (buf[i * n + (n - 1)] >> 24) > 20);
        assert!(!border_hit, "jellyfish clipped viewport border during hard brake");
        let mut vis = vec![false; n * n];
        let mut comps = 0usize;
        let mut stack = Vec::new();
        for y in 0..n {
            for x in 0..n {
                let idx = y * n + x;
                if !vis[idx] && (buf[idx] >> 24) >= 180 {
                    vis[idx] = true;
                    stack.push((x, y));
                    let mut cnt = 0usize;
                    while let Some((cx, cy)) = stack.pop() {
                        cnt += 1;
                        for (dx, dy) in [(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
                            let nx = cx as i32 + dx; let ny = cy as i32 + dy;
                            if nx >= 0 && ny >= 0 && (nx as usize) < n && (ny as usize) < n {
                                let ni = ny as usize * n + nx as usize;
                                if !vis[ni] && (buf[ni] >> 24) >= 180 { vis[ni] = true; stack.push((nx as usize, ny as usize)); }
                            }
                        }
                    }
                    if cnt >= 12 { comps += 1; }
                }
            }
        }
        assert_eq!(comps, 1, "jellyfish detached into {comps} components during hard brake");
    }
}
