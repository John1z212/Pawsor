//! Dedicated 3D SDF shaders for built-in meme species 22..=28:
//! 22 = OIIA Cat, 23 = Banana Cat, 24 = Bongo Cat, 25 = Pop Cat,
//! 26 = Nyan Cat, 27 = Among Us (Sus), 28 = Untitled Goose.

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
float sdBox(vec3 p, vec3 b){ vec3 q = abs(p) - b; return length(max(q, 0.)) + min(max(q.x, max(q.y, q.z)), 0.); }
vec3 toHead(vec3 p){ return (p-uH)*uHR; }
float seg(vec2 p, vec2 a, vec2 b){ vec2 q=p-a,c=b-a; return length(q-c*clamp(dot(q,c)/max(dot(c,c),1e-5),0.,1.)); }
float tri(vec2 p, vec2 a, vec2 b, vec2 c){
  vec2 e0=b-a,e1=c-b,e2=a-c, v0=p-a,v1=p-b,v2=p-c;
  vec2 q0=v0-e0*clamp(dot(v0,e0)/dot(e0,e0),0.,1.), q1=v1-e1*clamp(dot(v1,e1)/dot(e1,e1),0.,1.), q2=v2-e2*clamp(dot(v2,e2)/dot(e2,e2),0.,1.);
  float s=sign(e0.x*e2.y-e0.y*e2.x);
  vec2 d=min(min(vec2(dot(q0,q0),s*(v0.x*e0.y-v0.y*e0.x)),vec2(dot(q1,q1),s*(v1.x*e1.y-v1.y*e1.x))),vec2(dot(q2,q2),s*(v2.x*e2.y-v2.y*e2.x)));
  return -sqrt(d.x)*sign(d.y);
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
    float dPx = near * uRes.y / (2.0 * HALF);
    fragColor=vec4(0., clamp(dPx / 24.0, 0., 1.), 0., 0.);
    return;
  }
  vec3 p=ro+uRd*t;
  vec3 col=shade(p, t);
  fragColor=vec4(col, clamp(.1+.9*(t-2.2)/3.4,.1,1.));
}
"#;

// ============================================================================
// SKIN 22: OIIA CAT (Spinning Gray-White Tabby Loaf Cat — Ethel/Maxwell OIIA meme!)
// ============================================================================
const BODY_OIIA: &str = r#"
float oiiaEarD(vec3 m){
  vec2 tip = vec2(.28 + uEar * .04, .44 - uEar * .04);
  float th = .056 * clamp(1. - (m.y - .15) / .30, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.08, .20), vec2(.32, .08), tip), abs(m.z + .01) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .040) * .90;
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  vec3 jg = uKOff[0];
  float d = ell(h, vec3(.34 + jg.x * .04, .295 - jg.y * .04, .325));
  d = smin(d, ell(m - vec3(.145, -.075, .13), vec3(.155, .115, .135)), .075);
  return smin(d, oiiaEarD(m), .036);
}
float map(vec3 p){
  vec3 jg = uKOff[0];
  // Classic slightly stiff chubby gray-white tabby loaf body!
  float rm = mix(uR.x, uR.y, .50) * 1.06;
  float d = smin(cone(p, uP, uMid, uR.x * 1.04, rm), cone(p, uMid, uC, rm, uR.y * 1.04), .09);
  d = smin(d, ell(p - (uMid + vec3(jg.x * .05, -.02, 0.)), vec3(.33, .26, .42)), .095);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .068), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .068));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .072), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .072));
    d = smin(d, min(a, b), .05);
  }
  // Short tabby tail tucked behind
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .10){
    float dt = 9.0;
    for(int i = 0; i < 18; i += 2){
      float f = float(i) / 18.0;
      dt = min(dt, cone(p, uTail[i], uTail[i + 2], mix(.085, .048, f), mix(.085, .048, f + .111)));
    }
    d = smin(d, dt, .045);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .06);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Classic Ethel/OIIA gray mackerel tabby with creamy white bib, paws & belly!
  vec3 gray = mix(vec3(.44, .43, .42), vec3(.66, .64, .61), lit);
  vec3 stripe = mix(vec3(.20, .19, .20), vec3(.32, .30, .31), lit);
  vec3 white = mix(vec3(.90, .90, .89), vec3(.99, .99, .98), lit);
  float bands = smoothstep(.55, .82, sin((p.z - uMid.z) * 26.0 + abs(p.x) * 8.0)) * smoothstep(-.02, .14, p.y - uMid.y);
  vec3 tabby = mix(gray, stripe, bands * .78);
  // White chest bib + white lower face + white socks
  float bib = smoothstep(.08, -.06, p.y - uC.y) * smoothstep(.0, .18, p.z - uC.z + .08);
  float socks = smoothstep(.10, .065, min(min(length(p - uLeg[1]), length(p - uLeg[3])), min(length(p - uLeg[5]), length(p - uLeg[7]))));
  float muzzleW = smoothstep(.02, -.06, h.y + .01) * smoothstep(.24, .10, abs(h.x)) * step(.06, h.z) * step(hd, .03);
  vec3 col = mix(tabby, white, max(bib, max(socks, muzzleW)));
  // Subtle rainbow rave rim glow during turbo OIIA spin (uMorph > 0.2)!
  if(uMorph > .15){
    float rim = pow(clamp(1.0 - dot(nrm, -uRd), 0.0, 1.0), 2.2);
    vec3 rave = .55 + .45 * cos(uTime * 14.0 + vec3(0., 2.1, 4.2) + p.y * 4.0);
    col = mix(col, rave, rim * clamp(uMorph, 0., 1.) * .72);
  }
  if(h.z > .05 && hd < .02){
    vec2 f = vec2(abs(h.x), h.y);
    // Tabby forehead 'M' stripes
    float m1 = abs(h.x) - .016;
    float m2 = abs(abs(h.x) - .065) - .014;
    float mMask = step(.11, h.y) * step(h.y, .24) * step(.16, h.z);
    col = mix(col, stripe, smoothstep(.006, -.004, min(m1, m2)) * mMask * .85);
    // Iconic OIIA wide blank staring saucer eyes!
    vec2 pe = vec2(f.x - .132, h.y + .005);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 iris = customEye.x >= 0. ? customEye : vec3(.58, .72, .38);
    float w = .007;
    if(uEye < .5){
      float lid = mix(.074, -.070, uBlink) - max(0., uGrump) * (.018 + .022 * step(pe.x, 0.));
      float outE = max(length(pe) - .066, pe.y - lid);
      float pup = max(length(pe) - .044, pe.y - lid);
      float hi = length(pe - vec2(-.018, .022)) - .016;
      col = mix(col, iris, smoothstep(w, -w, outE));
      col = mix(col, mix(vec3(.05, .05, .07), vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, pup));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.013, abs(pe.x)-.058)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.014, abs(pe.x)-.058)
              : min(seg(pe,vec2(-.044,-.044),vec2(.044,.044)),seg(pe,vec2(-.044,.044),vec2(.044,-.044)))-.014);
      col = mix(col, vec3(.08, .08, .10), smoothstep(w, -w, s));
    }
    if(uBlush > .05){
      float bl = length((f - vec2(.21, -.065)) * vec2(1., 1.45)) - .062;
      col = mix(col, vec3(.98, .66, .74), smoothstep(.03, -.02, bl) * clamp(uBlush, 0., 1.) * .55);
    }
    // Tiny pink nose & deadpan cat mouth (opens for "O-I-I-A!")
    float nose = length(vec2(h.x * 1.2, h.y + .055)) - .024;
    col = mix(col, vec3(.92, .60, .64), smoothstep(.006, -.004, nose) * step(.20, h.z));
    float wx = abs(f.x - .036);
    float wline = max(abs(h.y + .102 - 10.0 * wx * wx) - .0085, f.x - .072);
    float mopen = length(vec2(h.x, h.y + .112) / vec2(.054, .016 + .056 * uOpen)) - 1.;
    col = mix(col, vec3(.14, .12, .12), smoothstep(.006, -.005, wline) * step(uOpen, .15));
    col = mix(col, vec3(.88, .36, .46), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 23: BANANA CAT (Tiny white kitten in peeled 3D banana suit + 3D waterfall tears!)
// ============================================================================
const BODY_BANANACAT: &str = r#"
float peelPetalD(vec3 p, float ang, vec3 bend){
  float c = cos(ang), s = sin(ang);
  vec3 root = uMid + vec3(c * .25, -.06, s * .25);
  vec3 tip = root + vec3(c * (.28 + uFan * .10) + bend.x * .16, -.16 + uFan * .12 + bend.y * .16, s * (.28 + uFan * .10) + bend.z * .14);
  return cone(p, root, tip, .095, .042);
}
float tearsD(vec3 h){
  // Iconic Banana Cat twin 3D gushing cyan tear waterfalls when crying (uMorph > 0.1)!
  if(uMorph < .10) return 9.0;
  float k = clamp(uMorph, 0., 1.);
  vec3 m = vec3(abs(h.x), h.yz);
  float wave = sin(uTime * 18.0 - h.y * 20.0) * .014;
  float stream = cone(m, vec3(.105, -.02, .27), vec3(.125 + wave, -.52 * k - .04, .30), .036 * k, .052 * k);
  return stream;
}
float bananaSuitD(vec3 p, out float dStem){
  vec3 jg = uKOff[0];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  // Plump slightly curved yellow banana capsule wrapping the torso + hooded top!
  vec3 top = uH + vec3(0., .28, -.06);
  vec3 bot = uP + vec3(0., -.06, -.02);
  float body = smin(cone(p, bot, uMid, .28 * sq, .34 * sq), cone(p, uMid, top, .34 * sq, .15), .12);
  // Dark brown banana stem tip on top!
  dStem = cone(p, top + vec3(0., -.02, -.01), top + vec3(jg.x * .12, .16, -.08), .058, .044);
  // 3 floppy peeled banana petals around the waist (side-left, side-right, back)
  float p1 = peelPetalD(p, 0.35, uKOff[1]);
  float p2 = peelPetalD(p, 2.79, uKOff[2]);
  float p3 = peelPetalD(p, -1.57, uKOff[3]);
  float d = smin(body, min(p1, min(p2, p3)), .045);
  return smin(d, dStem, .025);
}
float headD(vec3 h){
  return ell(h - vec3(0., -.01, .08), vec3(.255, .235, .255));
}
float map(vec3 p){
  float dStem;
  float d = bananaSuitD(p, dStem);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], .076, .062), stubLeg(p, uLeg[2], uLeg[3], .076, .062));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], .084, .068), stubLeg(p, uLeg[6], uLeg[7], .084, .068));
    d = smin(d, min(a, b), .045);
  }
  vec3 h = toHead(p);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09){
    d = smin(d, headD(h), .035);
    if(uMorph >= .10) d = min(d, tearsD(h));
  }
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  if(uMorph >= .10 && tearsD(h) < .016){
    float sh = .5 + .5 * sin(uTime * 20.0 - h.y * 28.0);
    return mix(vec3(.38, .82, 1.0), vec3(.86, .97, 1.0), sh * .7 + lit * .3);
  }
  float dStem;
  bananaSuitD(p, dStem);
  if(dStem < .018) return mix(vec3(.30, .20, .10), vec3(.48, .34, .18), lit);
  // White kitten face oval peeking out of the front of the banana suit + tiny white paws!
  vec3 bananaY = mix(vec3(.94, .76, .14), vec3(1.0, .91, .34), lit);
  vec3 white = mix(vec3(.91, .92, .95), vec3(1.0, 1.0, 1.0), lit);
  float inFace = smoothstep(.018, -.014, length((h.xy - vec2(0., -.02)) / vec2(.215, .190)) - 1.0) * step(.14, h.z);
  float isPaw = smoothstep(.098, .062, min(min(length(p - uLeg[1]), length(p - uLeg[3])), min(length(p - uLeg[5]), length(p - uLeg[7]))));
  vec3 col = mix(bananaY, white, max(inFace, isPaw));
  // Subtle cream inner banana peel underside
  if(p.y < uMid.y - .06 && inFace < .2 && isPaw < .2 && nrm.y < -.15){
    col = mix(col, vec3(1.0, .96, .76), .65);
  }
  if(inFace > .5){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .095, h.y + .015);
    vec3 dark = vec3(.12, .10, .12);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .007;
    if(uMorph > .35){
      // Iconic Banana Cat giant teary shimmering watery eyes!
      float eye = length(pe) - .052;
      float hi1 = length(pe - vec2(-.016, .018)) - .020;
      float hi2 = length(pe - vec2(.014, -.014)) - .013;
      vec3 wet = mix(ec, vec3(.62, .90, 1.0), smoothstep(-.01, -.045, pe.y) * .55);
      col = mix(col, mix(wet, vec3(1.), smoothstep(.005, -.004, min(hi1, hi2))), smoothstep(w, -w, eye));
    } else if(uEye < .5){
      float lid = mix(.056, -.054, uBlink);
      float eye = max(length(pe) - .046, pe.y - lid);
      float hi = length(pe - vec2(-.014, .016)) - .016;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.006-2.8*pe.x*pe.x)-.011, abs(pe.x)-.048)
              : (uEye < 2.5 ? max(abs(pe.y-.010+3.6*pe.x*pe.x)-.012, abs(pe.x)-.048)
              : min(seg(pe,vec2(-.036,-.036),vec2(.036,.036)),seg(pe,vec2(-.036,.036),vec2(.036,-.036)))-.012);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .64, .72), max(.55, uBlush) * smoothstep(.014, -.014, length((f - vec2(.155, -.052)) / vec2(1.3, .95)) - .032));
    // Tiny pink nose + crying WAAAAH open mouth or cute :3 smile!
    float nose = length(vec2(h.x * 1.2, h.y + .046)) - .018;
    col = mix(col, vec3(.98, .58, .66), smoothstep(.005, -.004, nose));
    float wx = abs(f.x - .030);
    float wline = max(abs(h.y + .082 - 12.0 * wx * wx) - .008, f.x - .060);
    float openK = max(uOpen, uMorph * .92);
    float mopen = length(vec2(h.x, h.y + .095) / vec2(.055, .016 + .058 * openK)) - 1.;
    col = mix(col, dark, smoothstep(.005, -.004, wline) * step(openK, .15));
    col = mix(col, vec3(.92, .34, .44), smoothstep(.05, -.05, mopen) * step(.15, openK));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 24: BONGO CAT (Snow-white blob cat + slapping paws + 3D twin wooden bongo drums!)
// ============================================================================
const BODY_BONGOCAT: &str = r#"
float bongoEarD(vec3 m){
  vec2 tip = vec2(.28, .45);
  float th = .052 * clamp(1. - (m.y - .16) / .28, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.09, .22), vec2(.34, .11), tip), abs(m.z + .01) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .040) * .90;
}
float bongoDrumsD(vec3 p){
  // Twin 3D wooden bongo drums appearing right under Bongo Cat's slapping paws on clicks/play/rage/roll!
  if(uMorph < .05) return 9.0;
  float sc = clamp(uMorph, .05, 1.0);
  vec3 cL = uMid + vec3(-.20, -.14, .40);
  vec3 cR = uMid + vec3( .20, -.14, .40);
  float dL = cone(p, cL + vec3(0., -.12 * sc, 0.), cL + vec3(0., .08 * sc, 0.), .125 * sc, .155 * sc);
  float dR = cone(p, cR + vec3(0., -.12 * sc, 0.), cR + vec3(0., .08 * sc, 0.), .115 * sc, .142 * sc);
  float bridge = cone(p, cL, cR, .042 * sc, .042 * sc);
  return min(min(dL, dR), bridge);
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  vec3 jg = uKOff[0];
  float d = ell(h, vec3(.385 + jg.x * .06, .315 - jg.y * .06, .345));
  d = smin(d, ell(m - vec3(.16, -.08, .12), vec3(.175, .125, .145)), .08);
  return smin(d, bongoEarD(m), .038);
}
float map(vec3 p){
  vec3 jg = uKOff[0];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  // Plump marshmallow blob torso
  float d = ell(p - (uMid + vec3(jg.x * .06, 0., 0.)), vec3(.39 * sq, .31 / sq, .36 * sq));
  // Expressive independent left/right slapping front paws! (uGrump = left paw raise/slap, uEar = right paw raise/slap)
  vec3 pL = uLeg[1] + vec3(0., uGrump * .26, .08);
  vec3 pR = uLeg[3] + vec3(0., uEar * .26, .08);
  float fL = stubLeg(p, uLeg[0], pL, .105, .092);
  float fR = stubLeg(p, uLeg[2], pR, .105, .092);
  float bL = stubLeg(p, uLeg[4], uLeg[5], .098, .082);
  float bR = stubLeg(p, uLeg[6], uLeg[7], .098, .082);
  d = smin(d, min(min(fL, fR), min(bL, bR)), .055);
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .095);
  if(uMorph >= .05) d = min(d, bongoDrumsD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  if(uMorph >= .05 && bongoDrumsD(p) < .018){
    // Cream parchment drumhead on top, warm mahogany wood & golden rim around the sides!
    float topHead = smoothstep(.55, .82, nrm.y);
    vec3 wood = mix(vec3(.54, .26, .12), vec3(.78, .44, .22), lit);
    vec3 headC = mix(vec3(.93, .87, .74), vec3(1.0, .97, .88), lit);
    float rim = smoothstep(.022, .004, abs(p.y - (uMid.y - .07)));
    return mix(mix(wood, headC, topHead), vec3(.95, .78, .28), rim * .75);
  }
  vec3 col = mix(vec3(.91, .92, .95), vec3(1.0, 1.0, 1.0), lit);
  // Cute pink paw pads visible when paws lift up to slap!
  vec3 pL = uLeg[1] + vec3(0., uGrump * .26, .08);
  vec3 pR = uLeg[3] + vec3(0., uEar * .26, .08);
  float pad = smoothstep(.062, .040, min(length(p - (pL + vec3(0., -.03, .06))), length(p - (pR + vec3(0., -.03, .06)))));
  col = mix(col, vec3(1.0, .64, .74), pad * .92);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  if(h.z > .05 && hd < .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .135, h.y + .010);
    vec3 dark = vec3(.10, .10, .12);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .007;
    if(uEye < .5){
      float lid = mix(.052, -.050, uBlink);
      float eye = max(length(pe) - .044, pe.y - lid);
      float hi = length(pe - vec2(-.013, .015)) - .014;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.006-2.8*pe.x*pe.x)-.012, abs(pe.x)-.048)
              : (uEye < 2.5 ? max(abs(pe.y-.010+3.6*pe.x*pe.x)-.013, abs(pe.x)-.048)
              : min(seg(pe,vec2(-.038,-.038),vec2(.038,.038)),seg(pe,vec2(-.038,.038),vec2(.038,-.038)))-.013);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .64, .74), max(.62, uBlush) * smoothstep(.015, -.015, length((f - vec2(.215, -.048)) / vec2(1.4, .95)) - .040));
    // Classic iconic Bongo Cat :3 mouth!
    float wx = abs(f.x - .038);
    float wline = max(abs(h.y + .062 - 11.0 * wx * wx) - .0095, f.x - .078);
    float mopen = length(vec2(h.x, h.y + .074) / vec2(.056, .018 + .056 * uOpen)) - 1.;
    col = mix(col, dark, smoothstep(.006, -.005, wline) * step(uOpen, .15));
    col = mix(col, vec3(.96, .48, .58), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 25: POP CAT (Oatmeal-cream tabby whose mouth snaps MASSIVELY WIDE OPEN 'O' on every click!)
// ============================================================================
const BODY_POPCAT: &str = r#"
float popEarD(vec3 m){
  vec2 tip = vec2(.28 + uEar * .04, .44 - uEar * .04);
  float th = .056 * clamp(1. - (m.y - .16) / .28, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.08, .20), vec2(.33, .08), tip), abs(m.z + .01) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .042) * .90;
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  vec3 jg = uKOff[0];
  // Jaw stretches vertically when POP-ing open! (uOpen = 0..1)
  float jaw = clamp(uOpen, 0., 1.);
  float d = ell(h - vec3(0., -.03 * jaw, 0.), vec3(.365 + jg.x * .05, .325 + .075 * jaw - jg.y * .05, .345));
  d = smin(d, ell(m - vec3(.16, -.085 - .03 * jaw, .12), vec3(.165, .120, .145)), .075);
  d = smin(d, popEarD(m), .038);
  // Real 3D carved wide-open 'O' mouth cavity cleanly below the eyes when POP-ing!
  if(jaw > .12){
    float cav = ell(h - vec3(0., -.148, .335), vec3(.125 * jaw, .142 * jaw, .145));
    d = max(d, -cav);
  }
  return d;
}
float map(vec3 p){
  vec3 jg = uKOff[0];
  float rm = mix(uR.x, uR.y, .50) * 1.05;
  float d = smin(cone(p, uP, uMid, uR.x, rm), cone(p, uMid, uC, rm, uR.y), .09);
  d = smin(d, ell(p - (uMid + vec3(jg.x * .05, 0., 0.)), vec3(.34, .28, .38)), .095);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], uRL.x, .072), stubLeg(p, uLeg[2], uLeg[3], uRL.y, .072));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], uRL.z, .076), stubLeg(p, uLeg[6], uLeg[7], uRL.w, .076));
    d = smin(d, min(a, b), .05);
  }
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .10){
    float dt = 9.0;
    for(int i = 0; i < 18; i += 2){
      float f = float(i) / 18.0;
      dt = min(dt, cone(p, uTail[i], uTail[i + 2], mix(.082, .048, f), mix(.082, .048, f + .111)));
    }
    d = smin(d, dt, .045);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .06);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Oatmeal-latte beige domestic cat (Oatmeal / Pop Cat) with creamy chest & subtle taupe ear tips!
  vec3 oat = mix(vec3(.78, .70, .59), vec3(.93, .87, .77), lit);
  vec3 cream = mix(vec3(.92, .89, .84), vec3(.99, .98, .95), lit);
  float chest = smoothstep(.08, -.08, p.y - uC.y) * smoothstep(-.02, .16, p.z - uC.z + .08);
  vec3 col = mix(oat, cream, chest * .85);
  float jaw = clamp(uOpen, 0., 1.);
  if(jaw > .12 && hd < .03){
    // Deep crimson-pink interior of the giant 'O' POP mouth + tiny pink tongue at the bottom!
    float inCav = ell(h - vec3(0., -.148, .335), vec3(.135 * jaw, .152 * jaw, .160));
    if(inCav < .020){
      float tongue = smoothstep(.080, .042, length(h - vec3(0., -.230 * jaw - .02, .29)));
      return mix(vec3(.44, .10, .16), vec3(.96, .48, .58), tongue);
    }
  }
  if(h.z > .05 && hd < .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .138, h.y - .055);
    vec3 dark = vec3(.10, .09, .09);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .007;
    if(uEye < .5){
      float lid = mix(.062, -.058, uBlink) - max(0., uGrump) * (.016 + .020 * step(pe.x, 0.));
      float eye = max(length(pe) - .054, pe.y - lid);
      float hi = length(pe - vec2(-.016, .018)) - .017;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.008-2.6*pe.x*pe.x)-.013, abs(pe.x)-.056)
              : (uEye < 2.5 ? max(abs(pe.y-.012+3.4*pe.x*pe.x)-.014, abs(pe.x)-.056)
              : min(seg(pe,vec2(-.044,-.044),vec2(.044,.044)),seg(pe,vec2(-.044,.044),vec2(.044,-.044)))-.014);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    if(uBlush > .05){
      float bl = length((f - vec2(.21, -.048)) * vec2(1., 1.45)) - .060;
      col = mix(col, vec3(.98, .66, .74), smoothstep(.03, -.02, bl) * clamp(uBlush, 0., 1.) * .55);
    }
    // Pink nose + iconic tight smug closed mouth when jaw < 0.12
    float nose = length(vec2(h.x * 1.2, h.y + .022)) - .024;
    col = mix(col, vec3(.94, .60, .66), smoothstep(.006, -.004, nose) * step(.20, h.z));
    if(jaw <= .12){
      float smug = max(abs(h.y + .090 - 1.6 * f.x * f.x) - .009, f.x - .088);
      col = mix(col, dark, smoothstep(.006, -.005, smug));
    }
  }
  return col;
}
"#;

// ============================================================================
// SKIN 26: NYAN CAT (3D Pink-Frosted Strawberry Pop-Tart Body + Sprinkles + Gray Cat!)
// ============================================================================
const BODY_NYANCAT: &str = r#"
float nyanEarD(vec3 m){
  vec2 tip = vec2(.24, .36);
  float th = .044 * clamp(1. - (m.y - .12) / .24, 0., 1.);
  vec2 w = vec2(tri(m.xy, vec2(.06, .16), vec2(.27, .06), tip), abs(m.z + .01) - th);
  return (length(max(w, 0.)) + min(max(w.x, w.y), 0.) - .034) * .90;
}
float tartD(vec3 p){
  // Rounded 3D rectangular Pop-Tart biscuit body!
  vec3 q = p - uMid;
  return sdBox(q, vec3(.24, .28, .36)) - .065;
}
float headD(vec3 h){
  vec3 m = vec3(abs(h.x), h.yz);
  float d = ell(h, vec3(.295, .245, .265));
  return smin(d, nyanEarD(m), .030);
}
float map(vec3 p){
  float d = tartD(p);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float a = min(stubLeg(p, uLeg[0], uLeg[1], .072, .058), stubLeg(p, uLeg[2], uLeg[3], .072, .058));
    float b = min(stubLeg(p, uLeg[4], uLeg[5], .072, .058), stubLeg(p, uLeg[6], uLeg[7], .072, .058));
    d = min(d, min(a, b));
  }
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < d + .10){
    float dt = 9.0;
    for(int i = 0; i < 18; i += 2){
      float f = float(i) / 18.0;
      dt = min(dt, cone(p, uTail[i], uTail[i + 2], mix(.074, .048, f), mix(.074, .048, f + .111)));
    }
    d = min(d, dt);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = min(d, headD(toHead(p)));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  float td = tartD(p);
  if(td < hd && td < .018){
    // Golden toasted Pop-Tart biscuit crust + bright strawberry pink icing + hot-pink 3D sprinkles!
    vec3 q = p - uMid;
    vec3 crust = mix(vec3(.86, .66, .38), vec3(.98, .82, .52), lit);
    vec3 icing = mix(vec3(.96, .52, .76), vec3(1.0, .68, .86), lit);
    float onSide = smoothstep(.18, .24, abs(q.x)) * step(abs(q.y), .24) * step(abs(q.z), .32);
    float onTop = smoothstep(.24, .29, q.y) * step(abs(q.x), .20) * step(abs(q.z), .32);
    float frost = max(onSide, onTop);
    vec3 col = mix(crust, icing, frost);
    // Cute colorful sprinkles on the pink frosting!
    vec2 spUV = onSide > .5 ? q.zy : q.xz;
    vec2 cell = floor(spUV * 12.0);
    vec2 fuv = fract(spUV * 12.0) - .5;
    float hsh = fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453);
    if(frost > .5 && hsh > .42 && length(fuv) < .23){
      vec3 spCol = hsh > .80 ? vec3(.98, .22, .58) : (hsh > .62 ? vec3(1.0, .86, .24) : vec3(.28, .78, 1.0));
      col = spCol;
    }
    return col;
  }
  // Cool classic Nyan gray cat head, paws, and tail!
  vec3 col = mix(vec3(.48, .50, .54), vec3(.66, .68, .72), lit);
  if(h.z > .05 && hd < .02){
    vec2 f = vec2(abs(h.x), h.y);
    vec2 pe = vec2(f.x - .118, h.y + .005);
    vec3 dark = vec3(.08, .08, .10);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : dark;
    float w = .007;
    if(uEye < .5){
      float lid = mix(.052, -.050, uBlink);
      float eye = max(length(pe) - .044, pe.y - lid);
      float hi = length(pe - vec2(-.015, .016)) - .015;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.005, -.004, hi)), smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y+.006-2.8*pe.x*pe.x)-.011, abs(pe.x)-.048)
              : (uEye < 2.5 ? max(abs(pe.y-.010+3.6*pe.x*pe.x)-.012, abs(pe.x)-.048)
              : min(seg(pe,vec2(-.036,-.036),vec2(.036,.036)),seg(pe,vec2(-.036,.036),vec2(.036,-.036)))-.012);
      col = mix(col, ec, smoothstep(w, -w, s));
    }
    col = mix(col, vec3(1.0, .56, .66), max(.78, uBlush) * smoothstep(.014, -.014, length((f - vec2(.185, -.050)) / vec2(1.3, .95)) - .036));
    float wx = abs(f.x - .034);
    float wline = max(abs(h.y + .068 - 11.0 * wx * wx) - .0085, f.x - .068);
    float mopen = length(vec2(h.x, h.y + .078) / vec2(.050, .016 + .052 * uOpen)) - 1.;
    col = mix(col, dark, smoothstep(.005, -.004, wline) * step(uOpen, .15));
    col = mix(col, vec3(.96, .42, .56), smoothstep(.05, -.05, mopen) * step(.15, uOpen));
  }
  return col;
}
"#;

// ============================================================================
// SKIN 27: AMONG US — SUS CREWMATE (Red bean suit + glossy cyan visor + backpack + sprout + 3D floor vent!)
// ============================================================================
const BODY_SUS: &str = r#"
float susVisorD(vec3 h){
  return ell(h - vec3(0., .04, .225), vec3(.225, .135, .125));
}
float susSproutD(vec3 h){
  vec3 bj = clamp(uKOff[0], vec3(-.14), vec3(.14));
  vec3 top = vec3(bj.x * .16, .34 + bj.y * .10, -.02);
  float stem = cone(h, vec3(0., .22, -.02), top, .022, .018);
  float l1 = ell(h - (top + vec3(-.085, .04, .01)), vec3(.085, .042, .052));
  float l2 = ell(h - (top + vec3( .085, .03, -.01)), vec3(.080, .040, .048));
  return smin(stem, min(l1, l2), .02);
}
float susPackD(vec3 p){
  vec3 q = p - (uMid + vec3(0., .06, -.28));
  return sdBox(q, vec3(.17, .22, .10)) - .055;
}
float susVentD(vec3 p){
  // 3D metallic floor vent that pops out on sit/sleep/corner!
  if(uMorph < .05) return 9.0;
  float sc = clamp(uMorph, .05, 1.0);
  vec3 q = p - vec3(uP.x, uP.y - .20, uP.z);
  return sdBox(q, vec3(.42 * sc, .042, .34 * sc)) - .015;
}
float susTongueD(vec3 h){
  // Impostor sharp spike tongue on rage / double / both (uFan > 0.2)!
  if(uFan < .20) return 9.0;
  float ext = clamp((uFan - .20) / .80, 0., 1.) * .56;
  return cone(h, vec3(0., -.14, .22), vec3(0., -.12, .26 + ext), .055, .016);
}
float map(vec3 p){
  vec3 jg = uKOff[1];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  // Iconic rounded upright Crewmate bean capsule!
  float d = cone(p, uP + vec3(0., .04, 0.), uH + vec3(0., .02, 0.), .29 * sq, .30 * sq);
  // Stubby Among Us legs (using rear leg slots uLeg[4..7])
  float lL = stubLeg(p, uLeg[4], uLeg[5], .122, .105);
  float lR = stubLeg(p, uLeg[6], uLeg[7], .122, .105);
  d = smin(d, min(lL, lR), .040);
  d = smin(d, susPackD(p), .030);
  vec3 h = toHead(p);
  d = min(d, susVisorD(h));
  d = min(d, susSproutD(h));
  if(uFan >= .20) d = min(d, susTongueD(h));
  if(uMorph >= .05) d = min(d, susVentD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  if(uMorph >= .05 && susVentD(p) < .018){
    // Brushed steel vent frame with 4 dark horizontal louver slots!
    vec3 q = p - vec3(uP.x, uP.y - .20, uP.z);
    float slot = smoothstep(.42, .62, sin(q.z * 48.0)) * step(abs(q.x), .34) * step(abs(q.z), .26);
    vec3 metal = mix(vec3(.38, .44, .50), vec3(.66, .72, .78), lit);
    return mix(metal, vec3(.10, .12, .16), slot * .90);
  }
  if(uFan >= .20 && susTongueD(h) < .016){
    return mix(vec3(.78, .12, .22), vec3(1.0, .34, .44), lit);
  }
  if(susSproutD(h) < .016){
    return mix(vec3(.22, .64, .22), vec3(.44, .88, .36), lit);
  }
  if(susVisorD(h) < .016){
    // Signature glossy cyan-blue glass visor with crisp white top-right specular reflection!
    vec3 customEye = uEyeL.x >= 0. ? uEyeL : vec3(.52, .84, .96);
    vec3 vDeep = customEye * .58;
    vec3 vCol = mix(vDeep, customEye, smoothstep(-.08, .12, h.y - .01));
    float gloss = smoothstep(.014, -.010, length((h.xy - vec2(.075, .095)) / vec2(1.9, .75)) - .042);
    // Angry squint shadow bar on visor when uGrump > 0.35!
    float squint = smoothstep(.06, -.02, h.y - (.155 - uGrump * .065)) * step(.35, uGrump);
    vCol = mix(vCol, vec3(.98, .995, 1.0), gloss * .92);
    vCol = mix(vCol, vDeep * .55, (1.0 - squint) * step(.35, uGrump) * .55);
    return vCol;
  }
  // Classic vibrant Among Us Crimson-Red spacesuit (darker crimson shadow on lower half & backpack!)
  vec3 red = mix(vec3(.62, .06, .10), vec3(.94, .14, .16), lit);
  if(susPackD(p) < .018) red *= .86;
  return red;
}
"#;

// ============================================================================
// SKIN 28: UNTITLED GOOSE (Snow-white goose + S-curve neck + orange beak + 3D KNIFE IN BEAK!)
// ============================================================================
const BODY_GOOSE: &str = r#"
float gooseBeakD(vec3 h){
  float open = clamp(uOpen, 0., 1.) * .065;
  float topB = cone(h, vec3(0., .015 + open * .5, .15), vec3(0., -.005 + open, .42), .078, .048);
  float botB = cone(h, vec3(0., -.035 - open * .5, .15), vec3(0., -.045 - open, .39), .068, .042);
  return min(topB, botB);
}
float gooseKnifeD(vec3 h){
  // Iconic "Peace Was Never An Option" metallic butter knife held sideways right inside the beak!
  if(uMorph < .05) return 9.0;
  float sc = clamp(uMorph, .05, 1.0);
  vec3 grip = vec3(0., -.02, .35);
  float handle = cone(h, grip + vec3(-.22 * sc, 0., 0.), grip + vec3(.04 * sc, 0., 0.), .034 * sc, .030 * sc);
  vec3 bq = h - (grip + vec3(.24 * sc, 0., 0.));
  float blade = sdBox(bq, vec3(.22 * sc, .046 * sc, .016 * sc)) - .010 * sc;
  return min(handle, blade);
}
float gooseWingD(vec3 p, float side){
  float flap = clamp(uFan, 0., 1.);
  vec3 wOff = clamp(side < 0. ? uKOff[1] : uKOff[2], vec3(-.14), vec3(.14));
  vec3 sh = uMid + vec3(side * .24, .04, .02);
  vec3 tip = uMid + vec3(side * (.34 + flap * .36) + wOff.x * .18, -.02 + flap * .30 + wOff.y * .18, -.10 + wOff.z * .16);
  vec3 pa = p - sh, ba = tip - sh;
  float f = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-4), 0., 1.);
  vec3 q = pa - ba * f;
  q.y *= 1.32;
  return (length(q) - mix(.135, .078, f)) * .72;
}
float headD(vec3 h){
  float d = ell(h, vec3(.185, .175, .210));
  d = smin(d, gooseBeakD(h), .018);
  if(uMorph >= .05) d = min(d, gooseKnifeD(h));
  return d;
}
float map(vec3 p){
  vec3 jg = uKOff[0];
  // Sleek plump horizontal goose teardrop body + lifted feathered tail!
  float d = ell(p - (uMid + vec3(jg.x * .05, 0., 0.)), vec3(.31, .26, .42));
  d = smin(d, cone(p, uP + vec3(0., .04, -.10), uP + vec3(0., .24, -.44), .18, .055), .075);
  // Long supple S-curve goose neck connecting chest (uC) smoothly to head (uH)!
  vec3 nMid = mix(uC, uH, .48) + vec3(jg.x * .06, -.02, -.06);
  float neck = smin(cone(p, uC + vec3(0., .02, .12), nMid, .145, .112), cone(p, nMid, uH + vec3(0., -.04, -.02), .112, .108), .05);
  d = smin(d, neck, .065);
  d = smin(d, min(gooseWingD(p, -1.0), gooseWingD(p, 1.0)), .055);
  // Orange webbed goose legs
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    float lL = cone(p, uLeg[4], uLeg[5], .055, .042);
    float lR = cone(p, uLeg[6], uLeg[7], .055, .042);
    float fL = ell(p - (uLeg[5] + vec3(0., -.01, .06)), vec3(.105, .036, .135));
    float fR = ell(p - (uLeg[7] + vec3(0., -.01, .06)), vec3(.105, .036, .135));
    d = smin(d, min(min(lL, fL), min(lR, fR)), .03);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .09) d = smin(d, headD(toHead(p)), .045);
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
  vec3 h = toHead(p);
  if(uMorph >= .05 && gooseKnifeD(h) < .016){
    vec3 grip = vec3(0., -.02, .35);
    if(h.x < grip.x + .03) return mix(vec3(.12, .12, .15), vec3(.28, .28, .32), lit);
    float gls = pow(max(0., dot(nrm, normalize(vec3(.3, .9, .6)))), 14.0);
    return mix(vec3(.68, .74, .80), vec3(.95, .97, 1.0), lit) + vec3(.28) * gls;
  }
  if(gooseBeakD(h) < .016){
    return mix(vec3(.88, .40, .06), vec3(1.0, .60, .14), lit);
  }
  // Orange legs & webbed feet
  float isLeg = smoothstep(.16, .11, min(length(p - uLeg[5]), length(p - uLeg[7]))) * step(p.y, uP.y - .02);
  vec3 white = mix(vec3(.88, .90, .94), vec3(1.0, 1.0, 1.0), lit);
  vec3 orange = mix(vec3(.88, .40, .06), vec3(1.0, .60, .14), lit);
  vec3 col = mix(white, orange, isLeg);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  if(hd < .02 && h.z > -.02){
    // Beady chaotic Untitled Goose eyes on the sides of the head (supports uBlink & uEye states!)
    vec2 pe = vec2(h.z - .085, h.y - .055);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : vec3(.06, .06, .08);
    float sideM = step(.10, abs(h.x));
    float w = .006;
    if(uEye < .5){
      float lid = mix(.045, -.042, uBlink);
      float eye = max(length(pe) - .038, pe.y - lid);
      float hi = length(pe - vec2(.012, .012)) - .011;
      col = mix(col, mix(ec, vec3(1.), smoothstep(.004, -.003, hi)), smoothstep(w, -w, eye) * sideM);
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y + .004 - 3.0 * pe.x * pe.x) - .010, abs(pe.x) - .038)
              : (uEye < 2.5 ? max(abs(pe.y - .008 + 3.6 * pe.x * pe.x) - .011, abs(pe.x) - .038)
              : min(seg(pe, vec2(-.028, -.028), vec2(.028, .028)), seg(pe, vec2(-.028, .028), vec2(.028, -.028))) - .011);
      col = mix(col, ec, smoothstep(w, -w, s) * sideM);
    }
  }
  return col;
}
"#;

pub fn sdf_source(sk: usize) -> Option<String> {
    let body = match sk {
        22 => BODY_OIIA,
        23 => BODY_BANANACAT,
        24 => BODY_BONGOCAT,
        25 => BODY_POPCAT,
        26 => BODY_NYANCAT,
        27 => BODY_SUS,
        28 => BODY_GOOSE,
        _ => return None,
    };
    let mut s = String::with_capacity(COMMON_HEADER.len() + body.len() + COMMON_RAYMARCH_TAIL.len() + 32);
    s.push_str(COMMON_HEADER);
    s.push_str(body);
    s.push_str(COMMON_RAYMARCH_TAIL);
    Some(s)
}
