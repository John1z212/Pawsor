//! Dedicated 3D SDF shaders for built-in species 13..=21:
//! 13 = Pompompurin, 14 = Kuromi, 15 = Mochi Hamster, 16 = Derpy Frog,
//! 17 = Reversible Plush Octopus, 18 = Harp Seal, 19 = Baby Night Fury,
//! 20 = Shiba Bonk, 21 = Chubby Duck.
//!
//! Each species compiles only its own compact GLSL body (~150 lines) so shader compilation
//! stays under a few milliseconds and renders at 1,000-2,000+ FPS.

const COMMON_HEADER: &str = r#"#version 330 core
#define HALF 1.48
uniform vec2 uRes; uniform vec3 uRo, uRx, uUp, uRd;
uniform float uGrump, uBlink, uEar, uEye, uOpen, uBlush, uMorph, uFan, uTime;
uniform vec3 uP, uMid, uC, uH, uLeg[8]; uniform vec2 uR; uniform vec4 uRL; uniform mat3 uHR;
uniform vec3 uTail[19], uScarf, uEyeL, uEyeR, uKOff[9];
uniform vec4 uPetBound, uHeadBound, uLegBound, uTailBound;
out vec4 fragColor;

float smin(float a, float b, float k){ float h=max(k-abs(a-b),0.)/k; return min(a,b)-h*h*k*.25; }
float cone(vec3 p, vec3 a, vec3 b, float r1, float r2){
  vec3 pa=p-a, ba=b-a; float h=clamp(dot(pa,ba)/max(dot(ba,ba),1e-5),0.,1.);
  return length(pa-ba*h)-mix(r1,r2,h);
}
float ell(vec3 p, vec3 r){ float k0=length(p/r), k1=length(p/(r*r)); return k0*(k0-1.)/max(k1,1e-5); }
vec3 toHead(vec3 p){ return (p-uH)*uHR; }
float seg(vec2 p, vec2 a, vec2 b){ vec2 q=p-a,c=b-a; return length(q-c*clamp(dot(q,c)/max(dot(c,c),1e-5),0.,1.)); }
float tri(vec2 p, vec2 a, vec2 b, vec2 c){
  vec2 e0=b-a,e1=c-b,e2=a-c, v0=p-a,v1=p-b,v2=p-c;
  vec2 q0=v0-e0*clamp(dot(v0,e0)/dot(e0,e0),0.,1.), q1=v1-e1*clamp(dot(v1,e1)/dot(e1,e1),0.,1.), q2=v2-e2*clamp(dot(v2,e2)/dot(e2,e2),0.,1.);
  float s=sign(e0.x*e2.y-e0.y*e2.x);
  vec2 d=min(min(vec2(dot(q0,q0),s*(v0.x*e0.y-v0.y*e0.x)),vec2(dot(q1,q1),s*(v1.x*e1.y-v1.y*e1.x))),vec2(dot(q2,q2),s*(v2.x*e2.y-v2.y*e2.x)));
  return -sqrt(d.x)*sign(d.y);
}
vec2 sdBezier(vec3 pos, vec3 A, vec3 B, vec3 C){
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
float stubLeg(vec3 p, vec3 hip, vec3 foot, float r, float rEnd){
  vec3 mid = mix(hip, foot, .5);
  float d = smin(cone(p, hip, mid, r, mix(r, rEnd, .5)), cone(p, mid, foot, mix(r, rEnd, .5), rEnd), .035);
  return smin(d, ell(p - foot - vec3(0., -.006, .025), vec3(rEnd * 1.15, rEnd * .86, rEnd * 1.28)), .04);
}
vec3 calcNormal(vec3 p);
"#;

const COMMON_RAYMARCH_TAIL: &str = r#"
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
  vec3 p=ro+uRd*t;
  vec3 col = shade(p, t);
  fragColor = vec4(col, clamp(.1+.9*(t-2.2)/3.4,.1,1.));
}
"#;

// ============================================================================
// SKIN 13: POMPOMPURIN (Golden pudding pup + bouncy brown beret + caramel flan morph!)
// ============================================================================
const BODY_POMPOMPURIN: &str = r#"
float purinOneEarD(vec3 h, float side, vec3 off){
  float solo = side < 0. ? uGrump : uEar;
  float flap = clamp(uFan * .55 + solo, -.9, 1.0);
  float slap = smoothstep(-.18, -.88, solo);
  float lift = clamp((flap + .12) / 1.0, 0., 1.);
  vec3 mo = clamp(off, vec3(-.14), vec3(.14));
  float sway = sin(uTime * 3.0 + side * .8) * .022;
  vec3 A = vec3(side * .28, .12, -.02);
  vec3 B = vec3(side * mix(.45, .56, lift) + mo.x * .30, mix(-.06, .14, lift) - .06 * slap + mo.y * .22 + sway * .4, -.02 + .18 * slap + mo.z * .26);
  vec3 C = vec3(side * mix(.49, .68, lift) + mo.x * .44, mix(-.30, .18, lift) - .08 * slap + mo.y * .28 + sway, -.02 + .36 * slap + mo.z * .38);
  vec2 res = sdBezier(h, A, B, C);
  float r = mix(.066, .105, smoothstep(.0, .85, res.y));
  return (res.x - r) * .86;
}
float purinEarsD(vec3 h){
  if(h.x > .22) return purinOneEarD(h, 1.0, uKOff[3]);
  if(h.x < -.22) return purinOneEarD(h, -1.0, uKOff[2]);
  return min(purinOneEarD(h, -1.0, uKOff[2]), purinOneEarD(h, 1.0, uKOff[3]));
}
vec3 purinBeretLocal(vec3 h){
  // Beret tilts & bounces gently on top of head (kept seated so silhouette stays cleanly connected)
  vec3 pos = vec3(uKOff[0].x * .16, .275 + clamp(uFan, 0., 1.) * .045 + clamp(uKOff[0].y, -.04, .06) * .45, -.01 + uKOff[0].z * .12);
  vec3 q = h - pos;
  float rz = clamp(uKOff[1].x, -.35, .35), rx = clamp(uKOff[1].y, -.30, .30);
  float cz = cos(rz), sz = sin(rz); q = vec3(q.x * cz - q.y * sz, q.x * sz + q.y * cz, q.z);
  float cx = cos(rx), sx = sin(rx); q = vec3(q.x, q.y * cx - q.z * sx, q.y * sx + q.z * cx);
  return q;
}
float purinBeretD(vec3 h){
  vec3 q = purinBeretLocal(h);
  float cap = ell(q, vec3(.255, .078, .245));
  float stem = cone(q, vec3(0., .060, 0.), vec3(.018, .148, -.01), .024, .016);
  return smin(cap, stem, .022);
}
float headD(vec3 h){
  vec3 jg = uKOff[4];
  float d = ell(h, vec3(.385 + jg.x*.07, .315 - jg.y*.07, .345));
  d = smin(d, ell(vec3(abs(h.x), h.yz) - vec3(.19, -.10, .08), vec3(.20, .148, .17)), .095);
  d = smin(d, purinEarsD(h), .040);
  return smin(d, purinBeretD(h), .020);
}
float purinPlateD(vec3 p){
  vec3 qp = p - vec3(uP.x, uP.y - .15, uP.z + .04);
  return ell(qp, vec3(.48 * uMorph + .16, .062, .48 * uMorph + .16));
}
float map(vec3 p){
  vec3 jg = uKOff[4];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  float rm = mix(uR.x, uR.y, .50) * 1.08;
  float d = smin(cone(p, uP, uMid, uR.x * 1.08, rm), cone(p, uMid, uC, rm, uR.y), .10);
  // Chubby pear-shaped golden pudding belly
  d = smin(d, ell(p - (uP + vec3(jg.x*.08, .08, .05)), vec3(.35 * sq, .31 / sq, .35 * sq)), .11);
  // Optional glossy caramel pudding plate base during roll/play/sleep (uMorph > 0.05)
  if(uMorph > .05){
    d = smin(d, purinPlateD(p), .04);
  }
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .085), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .085));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .092), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .092));
    d = smin(d, min(a, b), .06);
  }
  float tl = ell(p - (uP + vec3(jg.x*.08, .02, -.30)), vec3(.115, .105, .115));
  d = smin(d, tl, .05);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .065);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.50, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Warm golden-butter custard fur
  vec3 col = mix(vec3(.95, .79, .34), vec3(1.0, .91, .50), lit);
  // Porcelain pudding plate only (tested against plate SDF so golden feet stay golden!)
  if(uMorph > .05 && purinPlateD(p) < .018){
    col = mix(vec3(.96, .95, .92), vec3(1.0, .99, .97), lit);
  }
  float dBeret = purinBeretD(h);
  if(dBeret < .018){
    float gloss = pow(max(0., dot(nrm, normalize(vec3(.35, .85, .55)))), 14.0);
    col = mix(vec3(.26, .13, .08), vec3(.42, .23, .14), lit) + vec3(.16, .10, .06) * gloss * (.4 + .6 * uMorph);
  }
  if(h.z > .05 && hd < .02 && dBeret > .02 && purinEarsD(h) > .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .150, h.y - .010);
    vec3 dark = vec3(.24, .14, .09);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float lid = mix(.055, -.052, uBlink);
      float eye = max(length(pe * vec2(1.08, .92)) - .040, pe.y - lid);
      float hi = length(pe - vec2(-.012, .014)) - .013;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi) * .9), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.006-2.8*pe.x*pe.x)-.012, abs(pe.x)-.048)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.6*pe.x*pe.x)-.013, abs(pe.x)-.048)
              : min(seg(pe,vec2(-.036,-.036),vec2(.036,.036)),seg(pe,vec2(-.036,.036),vec2(.036,-.036)))-.013);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    // Rosy peach cheeks + tiny dark-brown nose & cute :3 mouth
    col = mix(col, vec3(.99, .66, .62), max(.65, uBlush) * smoothstep(.014, -.014, length((f - vec2(.225, -.068)) / vec2(1.45, .95)) - .042));
    float nose = length(vec2(h.x * 1.15, h.y + .022)) - .022;
    col = mix(col, dark, smoothstep(.005, -.004, nose) * step(.22, h.z));
    float wx = abs(f.x - .038);
    float wline = max(abs(h.y + .064 - 11.0 * wx * wx) - .009, f.x - .076);
    float mopen = length(vec2(h.x, h.y + .074) / vec2(.048, .014 + .048 * uOpen)) - 1.;
    col = mix(col, dark, smoothstep(.006, -.005, wline) * step(uOpen, .15));
    col = mix(col, vec3(.94, .50, .54), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 14: KUROMI (Black jester hood + 2 Bezier pom-pom ears + mood-changing pink skull + devil tail!)
// ============================================================================
const BODY_KUROMI: &str = r#"
float kuromiOneEarD(vec3 h, float side, vec3 midOff, vec3 tipOff, out float dPom){
  float solo = side < 0. ? uGrump : uEar;
  float flare = clamp(uFan * .85 + solo * .55, -.4, 1.1);
  float slap = smoothstep(-.18, -.88, solo);
  vec3 mo = clamp(midOff, vec3(-.14), vec3(.14));
  vec3 to = clamp(tipOff, vec3(-.20), vec3(.20));
  float sway = sin(uTime * 3.4 + side * .8) * .025;
  vec3 A = vec3(side * .18, .22, -.02);
  vec3 B = vec3(side * mix(.34, .52, flare) + mo.x * .30, mix(.42, .32, flare) - .10 * slap + mo.y * .22 + sway * .4, -.04 + .18 * slap + mo.z * .26);
  vec3 C = vec3(side * mix(.44, .74, flare) + to.x * .40, mix(.54, .18, flare) - .20 * slap + to.y * .28 + sway, -.06 + .38 * slap + to.z * .38);
  vec2 res = sdBezier(h, A, B, C);
  float r = mix(.112, .036, smoothstep(.0, .92, res.y));
  float ear = (res.x - r) * .86;
  dPom = ell(h - C, vec3(.086, .086, .086));
  return min(ear, dPom);
}
float kuromiEarsD(vec3 h, out float dPom){
  float pL = 9.0, pR = 9.0;
  if(h.x > .22){ float d = kuromiOneEarD(h, 1.0, uKOff[2], uKOff[3], pR); dPom = pR; return d; }
  if(h.x < -.22){ float d = kuromiOneEarD(h, -1.0, uKOff[0], uKOff[1], pL); dPom = pL; return d; }
  float dL = kuromiOneEarD(h, -1.0, uKOff[0], uKOff[1], pL);
  float dR = kuromiOneEarD(h, 1.0, uKOff[2], uKOff[3], pR);
  dPom = min(pL, pR);
  return min(dL, dR);
}
float kuromiCollarD(vec3 p){
  vec3 nc = mix(uC, uH, .48) + vec3(0., -.03, .02);
  vec3 q = p - nc;
  float ang = atan(q.z, q.x);
  float wave = .032 * abs(sin(ang * 3.0));
  vec2 tr = vec2(length(q.xz) - (.22 + wave), q.y + .02);
  return length(tr * vec2(1., 1.35)) - .062;
}
float kuromiTailD(vec3 p){
  vec3 root = uP + vec3(0., .01, -.12);
  vec3 bj = clamp(uKOff[4], vec3(-.16), vec3(.16));
  float sw = sin(uTime * 4.2) * .06;
  vec3 B = root + vec3(sw * .6 + bj.x * .55, .10 + bj.y * .45, -.24 + bj.z * .40);
  vec3 C = root + vec3(sw * 1.4 + bj.x * 1.05, .24 + bj.y * .85, -.42 + bj.z * .75);
  vec2 res = sdBezier(p, root, B, C);
  float stalk = (res.x - mix(.042, .026, res.y)) * .86;
  // Cute devil arrow-spade tip
  vec3 q = p - C;
  float tip = smin(ell(q, vec3(.085, .062, .095)), cone(p, C, C + normalize(C - B) * .12, .068, .012), .02);
  return min(stalk, tip);
}
float headD(vec3 h){
  vec3 jg = uKOff[5];
  float d = ell(h, vec3(.38 + jg.x*.05, .31 - jg.y*.05, .33));
  float dPom;
  d = smin(d, kuromiEarsD(h, dPom), .045);
  return d;
}
float map(vec3 p){
  float rm = mix(uR.x, uR.y, .50) * .96;
  float d = smin(cone(p, uP, uMid, uR.x, rm), cone(p, uMid, uC, rm, uR.y), .085);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .076), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .076));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .084), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .084));
    d = smin(d, min(a, b), .055);
  }
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .12) d = smin(d, kuromiTailD(p), .045);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .055);
  d = min(d, kuromiCollarD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  vec3 white = mix(vec3(.93, .92, .96), vec3(1.0, .995, 1.0), lit);
  vec3 hoodCol = mix(vec3(.11, .10, .15), vec3(.21, .19, .26), lit);
  vec3 pink = mix(vec3(.92, .42, .68), vec3(1.0, .60, .82), lit);
  vec3 col = white;

  if(kuromiTailD(p) < .018 && hd > .04){
    return hoodCol;
  }
  if(kuromiCollarD(p) < .018){
    return mix(vec3(.82, .66, .95), vec3(.96, .84, 1.0), lit);
  }
  if(hd < .024){
    float dPom;
    float dEar = kuromiEarsD(h, dPom);
    if(dPom < .018){
      return pink;
    }
    // White face cutout in front of black jester hood
    vec2 f = vec2(abs(h.x), h.y);
    float faceCut = length(vec2(h.x / .30, (h.y + .055) / .205)) - 1.0;
    bool inFace = h.z > .08 && faceCut < 0.0 && dEar > .02;
    if(!inFace){
      col = hoodCol;
      // Iconic pink forehead skull emblem that reacts to Kuromi's mood!
      if(h.z > .12 && h.y > .10){
        vec2 sk = vec2(h.x, h.y - .205);
        float cranium = length(vec2(sk.x * .95, sk.y * 1.15)) - .072;
        float jaw = length(vec2(sk.x * 1.45, (sk.y + .050) * 1.5)) - .042;
        float skull = min(cranium, jaw);
        vec3 skCol = uMorph > .5 ? vec3(.98, .30, .78) : pink;
        col = mix(col, skCol, smoothstep(.008, -.006, skull));
        vec2 se = vec2(abs(sk.x) - .028, sk.y + .005);
        float seye = length(se) - .017;
        vec3 seCol = uMorph > .5 ? vec3(.98, .92, .35) : vec3(.08, .06, .12);
        col = mix(col, seCol, smoothstep(.005, -.004, seye) * step(skull, 0.0));
      }
      return col;
    }
    // Cheeky Kuromi face: crisp black oval eyes + tiny wing eyelash + pink nose + mischievous smirk
    vec2 pe = vec2(f.x - .135, h.y + .035);
    vec3 dark = vec3(.11, .10, .14);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .007;
    if(uEye < .5){
      float lid = mix(.056, -.054, uBlink);
      float eye = max(length(pe * vec2(1.22, .86)) - .046, pe.y - lid);
      float lash = seg(pe, vec2(.032, .022), vec2(.062, .042)) - .009;
      float hi = length(pe - vec2(-.010, .016)) - .013;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi) * .9), smoothstep(w, -w, min(eye, lash)));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.006-2.8*pe.x*pe.x)-.012, abs(pe.x)-.050)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.6*pe.x*pe.x)-.013, abs(pe.x)-.050)
              : min(seg(pe,vec2(-.038,-.038),vec2(.038,.038)),seg(pe,vec2(-.038,.038),vec2(.038,-.038)))-.013);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .62, .78), max(.55, uBlush) * smoothstep(.014, -.014, length((f - vec2(.205, -.095)) / vec2(1.4, .9)) - .036));
    float nose = length(vec2(h.x * 1.25, h.y + .062)) - .020;
    col = mix(col, pink, smoothstep(.005, -.004, nose));
    float smirk = max(abs(h.y + .108 - 2.6 * f.x * f.x) - .0085, f.x - .058);
    float mopen = length(vec2(h.x, h.y + .115) / vec2(.048, .014 + .046 * uOpen)) - 1.;
    col = mix(col, dark, smoothstep(.006, -.005, smirk) * step(uOpen, .15));
    col = mix(col, vec3(.96, .42, .62), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 15: MOCHI HAMSTER (Round golden mochi ball + GIANT squishy stuffed cheeks + 3D sunflower seed!)
// ============================================================================
const BODY_HAMSTER: &str = r#"
float hamSeedD(vec3 p){
  if(uMorph < .05) return 9.0;
  vec3 sc = mix(uLeg[1], uLeg[3], .5) + vec3(0., .06, .08);
  vec3 q = (p - sc) / clamp(uMorph, .05, 1.0);
  return ell(q, vec3(.078, .125, .052)) * clamp(uMorph, .05, 1.0);
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  vec3 jgL = uKOff[0], jgR = uKOff[1];
  float puff = 1.0 + clamp(uFan, 0., 1.) * .26;
  float d = ell(h, vec3(.385, .345, .355));
  // GIANT asymmetric squishy stuffed cheek pouches that jiggle wildly on stops & turns!
  float chL = ell(h - vec3(-.225 + jgL.x * .12, -.090 + jgL.y * .10, .11), vec3(.225 * puff, .180 * puff, .195));
  float chR = ell(h - vec3( .225 + jgR.x * .12, -.090 + jgR.y * .10, .11), vec3(.225 * puff, .180 * puff, .195));
  d = smin(d, min(chL, chR), .095);
  // Tiny cute round hamster ears
  float ear = ell(m - vec3(.245, .265 + uEar * .03, -.04), vec3(.105, .110, .055));
  return smin(d, ear, .035);
}
float map(vec3 p){
  vec3 jg = uKOff[2];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  // Ultra-round mochi ball hamster body
  float d = ell(p - (uMid + vec3(jg.x * .08, .02, 0.)), vec3(.39 * sq, .35 / sq, .42 * sq));
  d = smin(d, ell(p - uP, vec3(.36 * sq, .32 / sq, .34)), .10);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .062), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .062));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .072), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .072));
    d = smin(d, min(a, b), .048);
  }
  // Tiny white cotton tail nub
  d = smin(d, ell(p - (uP + vec3(0., .02, -.34)), vec3(.082, .078, .082)), .035);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .08);
  if(uMorph > .05) d = min(d, hamSeedD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.50, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Striped 3D sunflower seed held in tiny paws
  if(uMorph > .05 && hamSeedD(p) < .018){
    vec3 sc = mix(uLeg[1], uLeg[3], .5) + vec3(0., .06, .08);
    vec3 q = p - sc;
    float stripes = smoothstep(-.15, .15, sin(q.x * 65.0));
    return mix(vec3(.22, .20, .22), vec3(.92, .90, .86), stripes * .78) * mix(.88, 1.04, lit);
  }
  vec3 gold = mix(vec3(.88, .60, .28), vec3(.99, .78, .44), lit);
  vec3 cream = mix(vec3(.95, .92, .88), vec3(1.0, .99, .97), lit);
  vec3 pink = vec3(.99, .72, .76);
  // Golden-apricot hood & back + creamy white belly & giant cheeks!
  float whiteMask = smoothstep(.05, -.08, p.y - (uMid.y + .02)) * smoothstep(-.10, .14, p.z);
  float cheekWhite = smoothstep(.08, -.06, h.y + .02) * step(-.05, h.z) * step(hd, .03);
  vec3 col = mix(gold, cream, max(whiteMask, cheekWhite));
  // Pink paw beans & inner ears
  float dPaw = min(min(length(p - uLeg[1]), length(p - uLeg[3])), min(length(p - uLeg[5]), length(p - uLeg[7])));
  col = mix(col, pink, smoothstep(.082, .052, dPaw) * .85);
  vec3 hm = vec3(abs(h.x), h.yz);
  float earIn = smoothstep(.008, -.006, ell(hm - vec3(.245, .265 + uEar*.03, -.01), vec3(.064, .068, .040))) * step(-.04, h.z);
  col = mix(col, pink, earIn * .88);

  if(h.z > .05 && hd < .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .145, h.y - .018);
    vec3 dark = vec3(.12, .09, .08);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float lid = mix(.074, -.072, uBlink);
      float eye = max(length(pe) - .064, pe.y - lid);
      float hi1 = length(pe - vec2(-.020, .022)) - .022;
      float hi2 = length(pe - vec2(.018, -.018)) - .010;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.006, -.004, min(hi1, hi2))), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.8*pe.x*pe.x)-.013, abs(pe.x)-.058)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.6*pe.x*pe.x)-.014, abs(pe.x)-.058)
              : min(seg(pe,vec2(-.044,-.044),vec2(.044,.044)),seg(pe,vec2(-.044,.044),vec2(.044,-.044)))-.014);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .60, .66), max(.72, uBlush) * smoothstep(.016, -.016, length((f - vec2(.245, -.078)) / vec2(1.4, 1.0)) - .050));
    float nose = length(vec2(h.x * 1.25, h.y + .055)) - .024;
    col = mix(col, vec3(.96, .52, .60), smoothstep(.006, -.004, nose) * step(.22, h.z));
    float wx = abs(f.x - .036);
    float wline = max(abs(h.y + .102 - 12.0 * wx * wx) - .009, f.x - .072);
    float mopen = length(vec2(h.x, h.y + .112) / vec2(.054, .016 + .052 * uOpen)) - 1.;
    col = mix(col, vec3(.34, .20, .14), smoothstep(.006, -.005, wline) * step(uOpen, .15));
    col = mix(col, vec3(.94, .44, .54), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 16: DERPY FROG (Matcha mochi frog + huge bulging eye domes + lotus leaf hat + 3D SHOOTING PINK TONGUE!)
// ============================================================================
const BODY_FROG: &str = r#"
vec3 frogLeafLocal(vec3 h){
  vec3 lp = vec3(uKOff[0].x * .16, .365 + uKOff[0].y * .12, -.07 + uKOff[0].z * .14);
  vec3 q = h - lp;
  float rz = clamp(uKOff[1].x, -.32, .32), rx = clamp(uKOff[1].y, -.28, .28) - .22;
  float cz = cos(rz), sz = sin(rz); q = vec3(q.x * cz - q.y * sz, q.x * sz + q.y * cz, q.z);
  float cx = cos(rx), sx = sin(rx); q = vec3(q.x, q.y * cx - q.z * sx, q.y * sx + q.z * cx);
  return q;
}
float frogLeafD(vec3 h){
  vec3 q = frogLeafLocal(h);
  float r = length(q.xz);
  float dish = q.y - .04 * r * r;
  vec2 w = vec2(r - .265, abs(dish) - .018);
  float leaf = length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .010;
  float stem = cone(q, vec3(0., -.02, 0.), vec3(.02, .085, -.02), .016, .011);
  // Glistening 3D water dewdrop on the lotus leaf
  float drop = ell(q - vec3(.11, .032, .05), vec3(.040, .030, .040));
  return min(min(leaf, stem), drop);
}
float frogTongueD(vec3 h){
  if(uFan < .08) return 9.0;
  float ext = clamp(uFan, 0., 1.) * .68;
  vec3 tip = vec3(uKOff[2].x * .10, -.05 - ext * .12 + uKOff[2].y * .08, .31 + ext);
  float shaft = cone(h, vec3(0., -.04, .28), tip, .042, .038);
  float pad = ell(h - tip, vec3(.068, .050, .068));
  return smin(shaft, pad, .028);
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  vec3 jg = uKOff[3];
  float puff = 1.0 + clamp(uMorph, 0., 1.) * .18;
  // Wide cheerful mochi frog head + 2 iconic bulging eye domes on top!
  float d = ell(h, vec3(.42 * puff + jg.x * .06, .265 - jg.y * .05, .36));
  float dome = ell(m - vec3(.215, .225, .09), vec3(.145, .148, .135));
  d = smin(d, dome, .055);
  // Vocal throat sac puff on play/meow!
  if(uMorph > .05){
    d = smin(d, ell(h - vec3(0., -.16, .24), vec3(.24 * uMorph + .08, .15 * uMorph + .06, .18 * uMorph + .08)), .06);
  }
  d = smin(d, frogLeafD(h), .018);
  if(uFan >= .08) d = min(d, frogTongueD(h));
  return d;
}
float map(vec3 p){
  vec3 jg = uKOff[3];
  float sq = 1.0 + clamp(jg.y, -.14, .14) + clamp(uMorph, 0., 1.) * .16;
  float d = ell(p - (uMid + vec3(jg.x * .07, 0., 0.)), vec3(.38 * sq, .29 / sq, .40 * sq));
  d = smin(d, ell(p - uP, vec3(.34 * sq, .26 / sq, .34)), .09);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .068), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .068));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .086), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .086));
    d = smin(d, min(a, b), .055);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .075);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  if(uFan >= .08 && frogTongueD(h) < .018){
    float gloss = pow(max(0., dot(nrm, normalize(vec3(.3, .9, .5)))), 12.0);
    return mix(vec3(.92, .42, .56), vec3(1.0, .62, .74), lit) + vec3(.22) * gloss;
  }
  float dLeaf = frogLeafD(h);
  if(dLeaf < .016){
    vec3 q = frogLeafLocal(h);
    if(length(q - vec3(.11, .032, .05)) < .050){
      return mix(vec3(.68, .92, 1.0), vec3(1.0), smoothstep(.1, .8, lit));
    }
    float veins = smoothstep(.85, .98, abs(sin(atan(q.z, q.x) * 8.0)));
    return mix(vec3(.20, .58, .28), vec3(.38, .78, .38), lit) + vec3(.08, .12, .06) * veins;
  }
  vec3 matcha = mix(vec3(.38, .72, .36), vec3(.60, .89, .52), lit);
  vec3 belly = mix(vec3(.95, .94, .76), vec3(1.0, .99, .88), lit);
  float bellyMask = smoothstep(.04, -.08, p.y - (uMid.y + .02)) * smoothstep(-.05, .15, p.z);
  float throatMask = smoothstep(-.05, -.15, h.y) * step(.10, h.z) * step(hd, .03);
  vec3 col = mix(matcha, belly, max(bellyMask, throatMask));

  if(h.z > .02 && hd < .02 && dLeaf > .02){
    vec2 f = vec2(abs(h.x), h.y);
    // Big glossy eyes centered right on the 2 top eye domes!
    vec2 pe = vec2(f.x - .215, h.y - .220);
    vec3 dark = vec3(.10, .12, .11);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float sclera = length(pe) - .098;
      col = mix(col, vec3(.99, .995, .98), smoothstep(w, -w, sclera) * step(.08, h.z));
      float lid = mix(.098, -.092, uBlink);
      float pup = max(length(pe) - .068, pe.y - lid);
      float hi1 = length(pe - vec2(-.024, .026)) - .025;
      float hi2 = length(pe - vec2(.020, -.018)) - .011;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.006, -.004, min(hi1, hi2))), smoothstep(w, -w, pup) * step(.08, h.z));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.014, abs(pe.x)-.068)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.015, abs(pe.x)-.068)
              : min(seg(pe,vec2(-.050,-.050),vec2(.050,.050)),seg(pe,vec2(-.050,.050),vec2(.050,-.050)))-.015);
      col = mix(col, ec, smoothstep(w, -w, s) * step(.10, h.z));
    }
    // Rosy frog cheeks + wide adorable derpy smile
    col = mix(col, vec3(1.0, .62, .68), max(.72, uBlush) * smoothstep(.016, -.016, length((f - vec2(.265, -.025)) / vec2(1.45, .95)) - .046));
    float smile = max(abs(h.y + .048 - 1.1 * f.x * f.x) - .010, f.x - .195);
    float mopen = length(vec2(h.x, h.y + .055) / vec2(.095, .018 + .065 * max(uOpen, uFan))) - 1.;
    col = mix(col, vec3(.16, .34, .18), smoothstep(.007, -.006, smile) * step(max(uOpen, uFan), .12));
    col = mix(col, vec3(.94, .44, .54), smoothstep(.05, -.05, mopen) * step(.12, max(uOpen, uFan)));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 17: REVERSIBLE PLUSH OCTOPUS (8 wavy spring tentacles + Pink Happy <-> Indigo Angry flip!)
// ============================================================================
const BODY_OCTOPUS: &str = r#"
float octoTentaclesD(vec3 p){
  vec3 base = uP + vec3(0., -.04, 0.);
  float d = 9.0;
  float flare = .34 + clamp(uFan, 0., 1.) * .20;
  int z0 = min(0, int(uTime));
  for(int i = z0; i < 8; i++){
    float ang = float(i) * 0.78539816 + .392699;
    vec3 dir = vec3(sin(ang), 0., cos(ang));
    vec3 dyn = clamp(uKOff[i], vec3(-.14), vec3(.14));
    float ph = uTime * 4.0 + float(i) * .95;
    float curl = sin(ph) * .055;
    vec3 A = base + dir * .20;
    vec3 B = base + dir * (.36 + flare * .45) + vec3(dyn.x * .35, -.07 + curl * .5 + dyn.y * .30, dyn.z * .35);
    vec3 C = base + dir * (.44 + flare * .72) + vec3(dyn.x * .62, .05 + curl + clamp(uFan, 0., 1.) * .10 + dyn.y * .48, dyn.z * .62);
    vec2 res = sdBezier(p, A, B, C);
    float r = mix(.115, .062, res.y);
    d = min(d, (res.x - r) * .86);
  }
  return d;
}
float map(vec3 p){
  vec3 jg = uKOff[8];
  float sq = 1.0 + clamp(jg.y, -.16, .16);
  // Plump velvet plush dome
  vec3 h = toHead(p);
  float dome = ell(h - vec3(jg.x * .06, .04, 0.), vec3(.43 * sq, .37 / sq, .43 * sq));
  float base = ell(p - (uP + vec3(0., .04, 0.)), vec3(.40 * sq, .22, .40 * sq));
  float d = smin(dome, base, .09);
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .10){
    d = smin(d, octoTentaclesD(p), .055);
  }
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  // Reversible plush morph: 0.0 = Cotton-Candy Pastel Pink (Happy), 1.0 = Moody Deep Indigo (Grumpy)!
  float mood = smoothstep(.15, .85, uMorph);
  vec3 pinkTop = mix(vec3(.93, .48, .66), vec3(1.0, .68, .82), lit);
  vec3 blueTop = mix(vec3(.18, .26, .56), vec3(.32, .44, .78), lit);
  vec3 pinkSub = mix(vec3(.98, .84, .88), vec3(1.0, .94, .96), lit);
  vec3 blueSub = mix(vec3(.56, .66, .88), vec3(.72, .80, .96), lit);
  vec3 topC = mix(pinkTop, blueTop, mood);
  vec3 subC = mix(pinkSub, blueSub, mood);
  float under = smoothstep(-.02, -.16, p.y - uP.y) * smoothstep(.2, -.4, nrm.y);
  vec3 col = mix(topC, subC, under * .85);

  if(h.z > .08){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .155, h.y + .005);
    vec3 dark = vec3(.10, .09, .14);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float g = max(uGrump, mood * .95);
      float brow = mix(.072, .010, g) + .48 * g * pe.x;
      float lid = min(brow, mix(.072, -.068, uBlink));
      float eye = max(length(pe) - .058, pe.y - lid);
      float hi1 = length(pe - vec2(-.018, .020)) - .019;
      float hi2 = length(pe - vec2(.016, -.016)) - .009;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, min(hi1, hi2))), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.013, abs(pe.x)-.058)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.014, abs(pe.x)-.058)
              : min(seg(pe,vec2(-.044,-.044),vec2(.044,.044)),seg(pe,vec2(-.044,.044),vec2(.044,-.044)))-.014);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    vec3 blushC = mix(vec3(1.0, .52, .68), vec3(.60, .68, 1.0), mood);
    col = mix(col, blushC, max(.55, uBlush) * smoothstep(.016, -.016, length((f - vec2(.240, -.072)) / vec2(1.4, .95)) - .044));
    // Reversible smile (happy ^u^) <-> pouty frown (angry ^n^)
    float curve = mix(1.9, -2.4, mood);
    float mline = max(abs(h.y + mix(.078, .092, mood) - curve * f.x * f.x) - .0095, f.x - .074);
    float mopen = length(vec2(h.x, h.y + .088) / vec2(.055, .016 + .052 * uOpen)) - 1.;
    col = mix(col, dark, smoothstep(.006, -.005, mline) * step(uOpen, .15));
    col = mix(col, vec3(.96, .42, .56), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 18: HARP SEAL (Round Yuki-chan snow-mochi seal + clapping flippers + twin tail fluke!)
// ============================================================================
const BODY_SEAL: &str = r#"
float flipperD(vec3 p, vec3 a, vec3 b, float r1, float r2){
  vec3 pa = p - a, ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-4), 0., 1.);
  vec3 q = pa - ba * h;
  q.y *= 1.85;
  return (length(q) - mix(r1, r2, h)) * .60;
}
float headD(vec3 h){
  vec3 jg = uKOff[0];
  float d = ell(h, vec3(.36 + jg.x * .06, .30 - jg.y * .06, .34));
  d = smin(d, ell(vec3(abs(h.x), h.yz) - vec3(.14, -.07, .14), vec3(.165, .125, .155)), .08);
  return d;
}
float map(vec3 p){
  vec3 jg = uKOff[0];
  float sq = 1.0 + clamp(jg.y, -.16, .16);
  // Impossibly plump marshmallow teardrop seal torso!
  float rm = mix(uR.x, uR.y, .50) * 1.15;
  float d = smin(cone(p, uP, uMid, uR.x * 1.05, rm), cone(p, uMid, uC, rm, uR.y * 1.05), .12);
  d = smin(d, ell(p - (uMid + vec3(jg.x * .10, .02, .02)), vec3(.43 * sq, .35 / sq, .48 * sq)), .13);
  // 2 expressive front flippers (clap onto belly on clicks!) + twin rear tail flukes
  float flL = flipperD(p, uLeg[0], uLeg[1], .135, .078);
  float flR = flipperD(p, uLeg[2], uLeg[3], .135, .078);
  float fkL = flipperD(p, uP + vec3(-.06, -.02, -.16), uLeg[5], .125, .062);
  float fkR = flipperD(p, uP + vec3( .06, -.02, -.16), uLeg[7], .125, .062);
  d = smin(d, min(flL, flR), .055);
  d = smin(d, min(fkL, fkR), .060);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .09);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.50, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Silky snow-white fur with icy-blue soft shadow tint & cute pale-silver harp-seal back spots
  vec3 col = mix(vec3(.86, .91, .97), vec3(.995, .998, 1.0), lit);
  float sp1 = smoothstep(.075, .048, length(p - (uMid + vec3(.22, .16, -.10))));
  float sp2 = smoothstep(.062, .038, length(p - (uMid + vec3(-.20, .14, -.22))));
  col = mix(col, vec3(.78, .84, .92), max(sp1, sp2) * .65);

  if(h.z > .05 && hd < .025){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .145, h.y - .015);
    vec3 dark = vec3(.09, .10, .14);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float lid = mix(.074, -.070, uBlink);
      float eye = max(length(pe) - .064, pe.y - lid);
      float hi1 = length(pe - vec2(-.020, .022)) - .022;
      float hi2 = length(pe - vec2(.018, -.016)) - .010;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.006, -.004, min(hi1, hi2))), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.013, abs(pe.x)-.060)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.014, abs(pe.x)-.060)
              : min(seg(pe,vec2(-.045,-.045),vec2(.045,.045)),seg(pe,vec2(-.045,.045),vec2(.045,-.045)))-.014);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .70, .76), max(.62, uBlush) * smoothstep(.016, -.016, length((f - vec2(.230, -.068)) / vec2(1.45, .95)) - .044));
    // Cute round black seal nose + blissful :3 smile + subtle whisker dots
    float nose = length(vec2(h.x * 1.15, h.y + .035)) - .030;
    col = mix(col, dark, smoothstep(.006, -.004, nose) * step(.24, h.z));
    float wx = abs(f.x - .042);
    float wline = max(abs(h.y + .090 - 11.0 * wx * wx) - .009, f.x - .084);
    float mopen = length(vec2(h.x, h.y + .100) / vec2(.056, .016 + .052 * uOpen)) - 1.;
    col = mix(col, vec3(.22, .24, .30), smoothstep(.006, -.005, wline) * step(uOpen, .15));
    col = mix(col, vec3(.96, .52, .62), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 19: BABY NIGHT FURY (Obsidian dragon + 4 ear-fins + articulated bat wings + twin tail fins w/ red fin!)
// ============================================================================
const BODY_DRAGON: &str = r#"
float wingBlade(vec3 p, vec3 a, vec3 b, float r1, float r2){
  vec3 pa = p - a, ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-4), 0., 1.);
  vec3 q = pa - ba * h;
  q.y *= 2.4;
  return (length(q) - mix(r1, r2, h)) * .52;
}
float dragonWingsD(vec3 p){
  float open = clamp(uFan, 0., 1.);
  float flap = sin(uTime * 11.0) * .12 * open;
  vec3 wL = clamp(uKOff[4], vec3(-.14), vec3(.14));
  vec3 wR = clamp(uKOff[5], vec3(-.14), vec3(.14));
  vec3 shL = uC + vec3(-.16, .12, -.02);
  vec3 shR = uC + vec3( .16, .12, -.02);
  vec3 elL = shL + vec3(-mix(.18, .44, open) + wL.x * .25, mix(.14, .28, open) + flap + wL.y * .22, -mix(.24, .10, open));
  vec3 tpL = elL + vec3(-mix(.14, .44, open) + wL.x * .40, mix(-.10, .14, open) + flap * 1.6 + wL.y * .32, -mix(.28, .22, open));
  vec3 elR = shR + vec3( mix(.18, .44, open) + wR.x * .25, mix(.14, .28, open) + flap + wR.y * .22, -mix(.24, .10, open));
  vec3 tpR = elR + vec3( mix(.14, .44, open) + wR.x * .40, mix(-.10, .14, open) + flap * 1.6 + wR.y * .32, -mix(.28, .22, open));
  float dL = smin(wingBlade(p, shL, elL, .12, .15), wingBlade(p, elL, tpL, .15, .07), .05);
  float dR = smin(wingBlade(p, shR, elR, .12, .15), wingBlade(p, elR, tpR, .15, .07), .05);
  return min(dL, dR);
}
float dragonEarFinsD(vec3 h){
  // 4 independent articulated Night Fury ear-fins (2 big upper + 2 smaller cheek fins!)
  float d = 9.0;
  for(int s = 0; s < 2; s++){
    float side = s == 0 ? -1.0 : 1.0;
    vec3 o1 = clamp(uKOff[s * 2], vec3(-.14), vec3(.14));
    vec3 o2 = clamp(uKOff[s * 2 + 1], vec3(-.12), vec3(.12));
    float perk = uEar * .14;
    vec3 a1 = vec3(side * .18, .18, -.08);
    vec3 b1 = vec3(side * .38 + o1.x * .30, .36 + perk + o1.y * .25, -.32 + o1.z * .25);
    vec3 a2 = vec3(side * .26, .02, -.06);
    vec3 b2 = vec3(side * .46 + o2.x * .24, .06 + perk * .5 + o2.y * .20, -.24 + o2.z * .20);
    d = min(d, min(cone(h, a1, b1, .072, .028), cone(h, a2, b2, .052, .020)));
  }
  return d;
}
float dragonTailFinsD(vec3 p, out float dRedFin){
  vec3 tip = uTail[18];
  vec3 prev = uTail[16];
  vec3 fwd = normalize(tip - prev + vec3(0., 0., -1e-4));
  vec3 rt = normalize(cross(vec3(0., 1., 0.), fwd) + vec3(1e-4, 0., 0.));
  // Left fin (classic black) & Right fin (iconic crimson-red prosthetic fin!)
  float fL = wingBlade(p, tip - fwd * .10, tip + rt * .24 - fwd * .04, .085, .048);
  dRedFin = wingBlade(p, tip - fwd * .10, tip - rt * .24 - fwd * .04, .085, .048);
  return min(fL, dRedFin);
}
float headD(vec3 h){
  float d = ell(h, vec3(.38, .28, .35));
  d = smin(d, ell(h - vec3(0., -.06, .20), vec3(.28, .16, .20)), .08);
  return smin(d, dragonEarFinsD(h), .045);
}
float map(vec3 p){
  float rm = mix(uR.x, uR.y, .50) * .96;
  float d = smin(cone(p, uP, uMid, uR.x, rm), cone(p, uMid, uC, rm, uR.y), .085);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .082), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .082));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .088), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .088));
    d = smin(d, min(a, b), .06);
  }
  d = smin(d, dragonWingsD(p), .055);
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .12){
    float tl = 9.;
    for(int i = min(0, int(uTime)); i < 18; i += 2){
      float f0 = float(i) / 18., f1 = float(i + 2) / 18.;
      tl = min(tl, cone(p, uTail[i], uTail[i + 2], mix(.105, .042, f0), mix(.105, .042, f1)));
    }
    float dummyRed;
    tl = smin(tl, dragonTailFinsD(p, dummyRed), .035);
    d = smin(d, tl, .07);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .06);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.50, .70, dot(nrm, normalize(vec3(.2, .9, .5))));
  float rim = pow(clamp(1.0 - dot(nrm, -uRd), 0.0, 1.0), 2.5);
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Velvety obsidian-black dragon scales with subtle twilight-indigo specular rim!
  vec3 col = mix(vec3(.07, .08, .11), vec3(.16, .18, .24), lit) + vec3(.10, .14, .24) * rim * .65;
  float dRedFin;
  float dFins = dragonTailFinsD(p, dRedFin);
  if(dRedFin < .016 && dRedFin <= dFins + .004){
    col = mix(vec3(.68, .12, .16), vec3(.90, .24, .26), lit);
  }
  if(h.z > .05 && hd < .02 && dragonEarFinsD(h) > .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .170, h.y + .005);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 irisC = customEye.x >= 0. ? customEye : vec3(.34, .92, .44);
    float w = .008;
    if(uEye < .5){
      float g = uGrump;
      float lid = mix(mix(.105, .025, g) + .42 * g * pe.x, -.10, uBlink);
      float eye = max(length(pe * vec2(.88, 1.0)) - .102, pe.y - lid);
      // Giant adorable round boba pupils when happy (blush > 0.3), sleek cat-slit pupils when fierce!
      float slitW = mix(.056, .026, clamp(g, 0., 1.));
      float pup = length((pe - vec2(-.008, -.005)) / vec2(slitW, .078)) - 1.0;
      float hi = length(pe - vec2(-.030, .034)) - .024;
      vec3 ec = mix(irisC, vec3(.05, .06, .07), smoothstep(.12, -.12, pup));
      ec = mix(ec, vec3(1.), smoothstep(.007, -.005, hi) * .95);
      col = mix(col, ec, smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.012-2.6*pe.x*pe.x)-.015, abs(pe.x)-.082)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.016, abs(pe.x)-.082)
              : min(seg(pe,vec2(-.060,-.060),vec2(.060,.060)),seg(pe,vec2(-.060,.060),vec2(.060,-.060)))-.016);
      col = mix(col, irisC, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(.96, .52, .68), uBlush * .55 * smoothstep(.016, -.016, length((f - vec2(.24, -.09)) / vec2(1.4, 1.)) - .042));
    // Glowing violet-magenta plasma charge inside mouth during rage/open!
    float smile = max(abs(h.y + .115 - .9 * f.x * f.x) - .0085, f.x - .115);
    float mopen = length(vec2(h.x, h.y + .125) / vec2(.095, .016 + .075 * uOpen)) - 1.;
    col = mix(col, vec3(.34, .38, .48), smoothstep(.006, -.005, smile) * step(uOpen, .15));
    vec3 plasma = mix(vec3(.76, .24, .98), vec3(.98, .72, 1.0), uMorph);
    col = mix(col, plasma, smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 20: SHIBA BONK (Chubby Doge Shiba + curly donut tail + red bell collar + 3D WOODEN BONK BAT!)
// ============================================================================
const BODY_SHIBA: &str = r#"
float shibaEarD(vec3 m){
  vec2 tip = vec2(.28 + uEar * .05, .47 - uEar * .04);
  float th = .068 * clamp(1. - (m.y - .16) / .34, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.07, .22), vec2(.34, .09), tip), abs(m.z + .01) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .048) * .88;
}
float shibaCollarD(vec3 p, out float dBell){
  vec3 nc = mix(uC, uH, .50) + vec3(0., -.03, .04);
  vec3 q = p - nc;
  vec2 tr = vec2(length(q.xz) - .248, q.y);
  float band = length(tr * vec2(1., 1.15)) - .056;
  dBell = ell(p - (nc + vec3(uScarf.x * .18, -.07 + uScarf.y * .12, .285)), vec3(.072, .072, .072));
  return min(band, dBell);
}
float shibaBatD(vec3 p){
  // Iconic 3D wooden BONK bat held in right paw during double / both / double_right / rage / play!
  if(uMorph < .05) return 9.0;
  vec3 g = uLeg[3] + vec3(.05, .02, .04);
  float ang = uFan * 1.45; // swings smoothly forward & down onto the click point!
  float ca = cos(ang), sa = sin(ang);
  vec3 upD = normalize(vec3(.12, ca, sa));
  float sc = clamp(uMorph, .05, 1.0);
  return cone(p, g - upD * (.07 * sc), g + upD * (.66 * sc), .040 * sc, .098 * sc);
}
float shibaTailD(vec3 p){
  // Plump curled Shiba donut tail bouncing on his back!
  vec3 bj = clamp(uKOff[0], vec3(-.08), vec3(.08));
  vec3 root = uP + vec3(0., .06, -.12);
  vec3 tc = uP + vec3(bj.x * .16, .24 + bj.y * .14, -.26);
  float stalk = cone(p, root, tc, .105, .125);
  vec3 q = p - tc;
  vec2 tr = vec2(length(q.yz) - .105, q.x);
  float curl = length(tr) - .095;
  return smin(stalk, curl, .045);
}
float shibaNoseD(vec3 h){
  return ell(h - vec3(0., -.042, .520), vec3(.052, .038, .042));
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  vec3 jg = uKOff[2];
  float d = ell(h, vec3(.365 + jg.x * .06, .315 - jg.y * .05, .345));
  // Famous chubby squishy Shiba cheeks!
  d = smin(d, ell(m - vec3(.200 + jg.x * .05, -.092 + jg.y * .05, .08), vec3(.200, .148, .170)), .09);
  // Distinct longer tapered Shiba Inu / Doge snout protruding cleanly forward!
  float muzzle = cone(h, vec3(0., -.046, .20), vec3(0., -.066, .455), .142, .088);
  float chin = ell(h - vec3(0., -.118, .365), vec3(.102, .062, .125));
  float jowls = ell(m - vec3(.056, -.098, .410), vec3(.074, .058, .086));
  d = smin(d, smin(muzzle, min(chin, jowls), .045), .062);
  d = smin(d, shibaNoseD(h), .012);
  return smin(d, shibaEarD(m), .040);
}
float map(vec3 p){
  float rm = mix(uR.x, uR.y, .50) * 1.04;
  float d = smin(cone(p, uP, uMid, uR.x, rm), cone(p, uMid, uC, rm, uR.y), .09);
  d = smin(d, ell(p - (uC + vec3(0., -.02, .12)), vec3(.24, .21, .18)), .075);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .080), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .080));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .084), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .084));
    d = smin(d, min(a, b), .06);
  }
  d = smin(d, shibaTailD(p), .055);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .06);
  float dBell;
  d = min(d, shibaCollarD(p, dBell));
  if(uMorph > .05) d = min(d, shibaBatD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  if(uMorph > .05 && shibaBatD(p) < .018){
    // Warm varnished wooden baseball BONK bat with grain rings
    float grain = .06 * sin(p.y * 42.0 + p.x * 16.0);
    return mix(vec3(.56, .34, .16), vec3(.84, .58, .30), lit) + vec3(grain);
  }
  float dBell;
  float dCol = shibaCollarD(p, dBell);
  if(dCol < .018){
    if(dBell < .018){
      float gls = pow(max(0., dot(nrm, normalize(vec3(.3, .9, .5)))), 14.0);
      return mix(vec3(.88, .66, .14), vec3(1.0, .88, .34), lit) + vec3(.25) * gls;
    }
    return mix(vec3(.74, .14, .16), vec3(.94, .24, .24), lit);
  }
  // Glossy 3D black Shiba dog nose at the tip of the snout!
  if(shibaNoseD(h) < .014){
    float gls = pow(max(0., dot(nrm, normalize(vec3(.2, .9, .6)))), 16.0);
    return mix(vec3(.08, .06, .06), vec3(.22, .18, .18), lit) + vec3(.32) * gls;
  }
  vec3 gold = mix(vec3(.82, .50, .20), vec3(.96, .70, .34), lit);
  vec3 cream = mix(vec3(.95, .91, .84), vec3(1.0, .98, .94), lit);
  float chestW = smoothstep(.04, -.08, p.y - (uC.y + .06)) * smoothstep(-.02, .16, p.z);
  // Classic Shiba urajiro white mask: golden fur stays on the top bridge of the snout while sides/cheeks/muzzle are cream!
  float bridgeKeep = smoothstep(.115, .065, abs(h.x)) * smoothstep(-.052, .012, h.y) * smoothstep(.47, .34, h.z);
  float cheekW = smoothstep(.05, -.07, h.y + .02) * step(.02, h.z) * step(hd, .03) * (1.0 - bridgeKeep * .85);
  float snoutSidesW = smoothstep(.20, .32, h.z) * smoothstep(.02, -.05, h.y) * step(hd, .03);
  float earIn = smoothstep(.014, -.010, tri(vec2(abs(h.x), h.y), vec2(.12, .22), vec2(.30, .14), vec2(.26, .40))) * step(.0, h.z) * step(hd, .03);
  float pawW = smoothstep(.115, .075, min(min(length(p - uLeg[1]), length(p - uLeg[3])), min(length(p - uLeg[5]), length(p - uLeg[7]))));
  vec3 col = mix(gold, cream, max(chestW, max(max(cheekW, snoutSidesW), max(earIn * .75, pawW))));

  if(h.z > .05 && hd < .02){
    vec2 f = vec2(abs(h.x), h.y);
    // Iconic Shiba cream maro eyebrow dots!
    float maro = length((f - vec2(.110, .135)) / vec2(1.2, .9)) - .034;
    col = mix(col, cream, smoothstep(.010, -.008, maro));
    vec2 pe = vec2(f.x - .152, h.y - .025);
    vec3 dark = vec3(.14, .09, .07);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float g = uGrump;
      float lid = mix(mix(.068, .012, g) + .40 * g * pe.x, -.068, uBlink);
      float eye = max(length(pe * vec2(1.06, .94)) - .056, pe.y - lid);
      float hi = length(pe - vec2(-.018, .020)) - .019;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.013, abs(pe.x)-.056)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.014, abs(pe.x)-.056)
              : min(seg(pe,vec2(-.044,-.044),vec2(.044,.044)),seg(pe,vec2(-.044,.044),vec2(.044,-.044)))-.014);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(.98, .58, .62), max(.48, uBlush) * smoothstep(.015, -.015, length((f - vec2(.240, -.072)) / vec2(1.4, .95)) - .044));
    // Crisp dog smile & vertical philtrum line right beneath the protruding black nose!
    float phil = seg(vec2(h.x, h.y), vec2(0., -.062), vec2(0., -.112)) - .0075;
    float wx = abs(f.x - .048);
    float wline = max(abs(h.y + .118 - 7.5 * wx * wx) - .009, f.x - .095);
    float mopen = length(vec2(h.x, h.y + .132) / vec2(.068, .016 + .062 * uOpen)) - 1.;
    col = mix(col, dark, smoothstep(.006, -.005, min(phil, wline)) * step(uOpen, .15) * step(.32, h.z));
    col = mix(col, vec3(.94, .42, .48), smoothstep(.05, -.05, mopen) * step(.15, uOpen) * step(.32, h.z));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 21: CHUBBY DUCK (Butter-yellow round duckling + orange bill + bouncy tuft + pastel swim floatie!)
// ============================================================================
const BODY_DUCK: &str = r#"
float duckBillD(vec3 h){
  float open = clamp(uOpen, 0., 1.);
  float upper = ell(h - vec3(0., -.045 + open * .028, .33), vec3(.145, .052, .135));
  float lower = ell(h - vec3(0., -.095 - open * .045, .31), vec3(.122, .042, .115));
  return smin(upper, lower, .018);
}
float duckFloatieD(vec3 p){
  if(uMorph < .05) return 9.0;
  vec3 q = p - (uMid + vec3(0., -.02, 0.));
  float sc = clamp(uMorph, .05, 1.0);
  vec2 tr = vec2(length(q.xz) - (.38 * sc + .10), q.y);
  return length(tr) - (.125 * sc + .02);
}
float duckWingsD(vec3 p){
  float flap = clamp(uFan, 0., 1.);
  vec3 wL = clamp(uKOff[1], vec3(-.14), vec3(.14));
  vec3 wR = clamp(uKOff[2], vec3(-.14), vec3(.14));
  vec3 aL = uMid + vec3(-.30, .06, .02);
  vec3 bL = aL + vec3(-mix(.16, .34, flap) + wL.x * .25, mix(-.06, .22, flap) + wL.y * .22, -.04);
  vec3 aR = uMid + vec3( .30, .06, .02);
  vec3 bR = aR + vec3( mix(.16, .34, flap) + wR.x * .25, mix(-.06, .22, flap) + wR.y * .22, -.04);
  return min(cone(p, aL, bL, .125, .068), cone(p, aR, bR, .125, .068));
}
float headD(vec3 h){
  vec3 jg = uKOff[3];
  vec3 tf = clamp(uKOff[0], vec3(-.12), vec3(.12));
  float d = ell(h, vec3(.365 + jg.x * .06, .325 - jg.y * .06, .345));
  // Cute 2-feather bouncy duck head tuft!
  float t1 = cone(h, vec3(0., .29, 0.), vec3(-.06 + tf.x * .4, .46 + tf.y * .3, -.04 + tf.z * .3), .052, .016);
  float t2 = cone(h, vec3(.02, .29, 0.), vec3(.08 + tf.x * .35, .43 + tf.y * .25, -.05 + tf.z * .3), .044, .014);
  d = smin(d, min(t1, t2), .032);
  return smin(d, duckBillD(h), .024);
}
float map(vec3 p){
  vec3 jg = uKOff[3];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  float d = ell(p - (uMid + vec3(jg.x * .08, .02, 0.)), vec3(.38 * sq, .33 / sq, .42 * sq));
  // Cute upturned duck tail tuft
  d = smin(d, cone(p, uP + vec3(0., .04, -.20), uP + vec3(0., .20, -.42), .135, .035), .055);
  d = smin(d, duckWingsD(p), .055);
  // 2 flat orange webbed duck feet
  float fL = smin(cone(p, uLeg[4], uLeg[5], .062, .052), ell(p - (uLeg[5] + vec3(0., -.01, .06)), vec3(.115, .038, .135)), .025);
  float fR = smin(cone(p, uLeg[6], uLeg[7], .062, .052), ell(p - (uLeg[7] + vec3(0., -.01, .06)), vec3(.115, .038, .135)), .025);
  d = smin(d, min(fL, fR), .035);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .075);
  if(uMorph > .05) d = min(d, duckFloatieD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  if(uMorph > .05 && duckFloatieD(p) < .018){
    vec3 q = p - uMid;
    float stripe = step(0., sin(atan(q.z, q.x) * 4.0));
    float gloss = pow(max(0., dot(nrm, normalize(vec3(.3, .9, .5)))), 14.0);
    return mix(vec3(.42, .82, .98), vec3(1.0, .98, .96), stripe) * mix(.88, 1.04, lit) + vec3(.22) * gloss;
  }
  vec3 yellow = mix(vec3(.96, .74, .12), vec3(1.0, .91, .34), lit);
  vec3 orange = mix(vec3(.90, .38, .08), vec3(1.0, .56, .18), lit);
  float dBill = duckBillD(h);
  if(dBill < .018) return orange;
  float dFeet = min(length(p - uLeg[5]), length(p - uLeg[7]));
  if(dFeet < .175 && p.y < uP.y - .06) return orange;
  vec3 col = yellow;

  if(h.z > .05 && hd < .02 && dBill > .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .155, h.y - .042);
    vec3 dark = vec3(.10, .09, .10);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .008;
    if(uEye < .5){
      float g = uGrump;
      float lid = mix(mix(.068, .012, g) + .42 * g * pe.x, -.068, uBlink);
      float eye = max(length(pe) - .058, pe.y - lid);
      float hi1 = length(pe - vec2(-.018, .020)) - .020;
      float hi2 = length(pe - vec2(.016, -.016)) - .009;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, min(hi1, hi2))), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.013, abs(pe.x)-.056)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.014, abs(pe.x)-.056)
              : min(seg(pe,vec2(-.042,-.042),vec2(.042,.042)),seg(pe,vec2(-.042,.042),vec2(.042,-.042)))-.014);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .54, .52), max(.68, uBlush) * smoothstep(.016, -.016, length((f - vec2(.238, -.035)) / vec2(1.4, .95)) - .044));
  }
  return col;
}
"#;

/// Returns complete standalone GLSL fragment shader source for extra built-in species 13..=21.
pub fn sdf_source(sk: usize) -> Option<String> {
    let body = match sk {
        13 => BODY_POMPOMPURIN,
        14 => BODY_KUROMI,
        15 => BODY_HAMSTER,
        16 => BODY_FROG,
        17 => BODY_OCTOPUS,
        18 => BODY_SEAL,
        19 => BODY_DRAGON,
        20 => BODY_SHIBA,
        21 => BODY_DUCK,
        _ => return None,
    };
    let mut s = String::with_capacity(COMMON_HEADER.len() + body.len() + COMMON_RAYMARCH_TAIL.len());
    s.push_str(COMMON_HEADER);
    s.push_str(body);
    s.push_str(COMMON_RAYMARCH_TAIL);
    Some(s)
}
