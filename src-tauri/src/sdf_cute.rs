//! Dedicated 3D SDF shaders for built-in fan-favorite & aquatic species 29..=31:
//! 29 = Wesley (warm slate-blue shark hugging a kind puppy with guitar-headstock shark tail),
//! 30 = Chiikawa (faithful Nagano balloon-head daifuku with //// blush hatches & spiky pink Sasumata),
//! 31 = Jellyfish (deep-sea bioluminescent crystal dome + 5-layer hydrodynamic physics).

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
  vec2 q0=v0-e0*clamp(dot(v0,e0)/max(dot(e0,e0),1e-5),0.,1.),
       q1=v1-e1*clamp(dot(v1,e1)/max(dot(e1,e1),1e-5),0.,1.),
       q2=v2-e2*clamp(dot(v2,e2)/max(dot(e2,e2),1e-5),0.,1.);
  float s=sign(e0.x*e2.y-e0.y*e2.x);
  vec2 d=min(min(vec2(dot(q0,q0),s*(v0.x*e0.y-v0.y*e0.x)),vec2(dot(q1,q1),s*(v1.x*e1.y-v1.y*e1.x))),vec2(dot(q2,q2),s*(v2.x*e2.y-v2.y*e2.x)));
  return -sqrt(max(d.x, 0.))*sign(d.y);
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
  float z = sqrt(max(-p, 1e-6));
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
  return vec2(sqrt(max(bestD, 0.)), bestT);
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
  fragColor=vec4(shade(p,t), clamp((t-1.8)/4.2, 0.06, 1.0));
}
"#;

// ============================================================================
// SKIN 29: WESLEY (Official WilliamEst Mascot: Warm Shark Hugging a Kind Puppy!
// Smooth Egg Silhouette, Shark Eyes/Gills/Toothed Mouth at Top Crown, Sleek Floppy Ears,
// Hugging Blue Flippers, Big Puppy Face w/ Blep & W-Whiskers, WE Logo, Pocket & Guitar-Shark Tail!)
// ============================================================================
const BODY_SHARKPUP: &str = r#"
float wesleyEggD(vec3 h){
  // Iconic smooth plump egg silhouette (width:height ~ 0.80:1.0, gentle taper toward shark crown, NO pointy cone!)
  vec3 jg = uKOff[5];
  float sq = 1.0 + clamp(jg.y, -.11, .11);
  vec3 q = h - vec3(jg.x * .03, .0, 0.);
  // Smooth egg taper: slightly fuller at lower belly, gracefully tapering to rounded shark crown at top!
  float uY = clamp(q.y / .47, -1.0, 1.0);
  float taper = mix(.96, 1.24, smoothstep(-.15, 1.0, uY));
  vec3 qe = vec3(q.x * taper, q.y, q.z * mix(.98, 1.18, smoothstep(-.10, 1.0, uY)));
  float egg = ell(qe, vec3(.435 * sq, .475 / sq, .355 * sq));
  // Subtle forward plushie cheek softness on the puppy face zone
  float facePlump = ell(q - vec3(0., .10, .14), vec3(.315, .245, .245));
  return smin(egg, facePlump, .065);
}
float oneWesleyEarD(vec3 h, float side, vec3 midOff, vec3 tipOff){
  // Sleek long curved floppy biscuit-tan puppy ear with 3 delicate fur notches on upper outer shoulder!
  float flap = clamp(uFan * .70 + max(0., midOff.y) * .50, 0., 1.10);
  float slap = (side > 0. ? max(0., uEar) : max(0., -uEar));
  float sway = sin(uTime * 2.6 + side * 1.1) * .018;
  // Emerges cleanly from upper puppy temple, arching smoothly outward and downward along the cheeks!
  vec3 A = vec3(side * .255, .235, .04);
  vec3 B = vec3(side * (.430 + flap * .08 - slap * .05) + midOff.x * .22, .195 + flap * .12 - slap * .06 + midOff.y * .14 + sway, .05 + slap * .18 + midOff.z * .20);
  vec3 C = vec3(side * (.470 + flap * .16 - slap * .10) + tipOff.x * .36, -.035 + flap * .22 - slap * .14 + tipOff.y * .20 + sway * 1.2, .08 + slap * .36 + tipOff.z * .28);
  vec2 res = sdBezier(h, A, B, C);
  float u = res.y;
  // Sleek flat-plush ear cross-section (slightly thinner in Z, graceful oval tip — NOT a chunky boxing glove!)
  float r = mix(.064, .096, smoothstep(0.0, .75, u)) * (1.0 - .18 * smoothstep(.82, 1.0, u));
  // Flatten Z slightly for authentic soft floppy plush ear feel
  vec3 pt = A * (1.0 - u) * (1.0 - u) + 2.0 * B * (1.0 - u) * u + C * u * u;
  vec3 dvec = h - pt;
  float earBody = length(vec3(dvec.x, dvec.y, dvec.z * 1.28)) - r;
  // Subtle soft fur-tuft curve along upper-outer shoulder (no protruding thumb nub!)
  float t1 = length(h - (B + vec3(side * .014, .034, -.005))) - .024;
  float t2 = length(h - (B + vec3(side * .036, .020, -.005))) - .022;
  return smin(earBody * .85, min(t1, t2), .028);
}
float wesleyEarsD(vec3 h){
  if(h.x > .18) return oneWesleyEarD(h, 1.0, uKOff[2], uKOff[3]);
  if(h.x < -.18) return oneWesleyEarD(h, -1.0, uKOff[0], uKOff[1]);
  return min(oneWesleyEarD(h, -1.0, uKOff[0], uKOff[1]), oneWesleyEarD(h, 1.0, uKOff[2], uKOff[3]));
}
float wesleyFlippersD(vec3 h){
  // Warm shark's slate-blue hugging flippers wrapping inward around Wesley's white belly!
  vec3 fh = vec3(abs(h.x), h.y, h.z);
  vec3 fA = vec3(.365, -.02, .06);
  vec3 fB = vec3(.355, -.16, .20);
  vec3 fC = vec3(.255, -.25, .28);
  vec2 res = sdBezier(fh, fA, fB, fC);
  float r = mix(.056, .034, res.y);
  return (res.x - r) * .88;
}
float wesleyBackFinsD(vec3 p){
  // Official Wesley back view: rounded shark dorsal fin + signature WilliamEst guitar-headstock shark tail!
  float dorsal = cone(p, uMid + vec3(0., .12, -.30), uMid + vec3(0., .30, -.48), .092, .024);
  vec3 to = uKOff[4];
  vec3 tRoot = uP + vec3(0., .00, -.26);
  vec3 tMid = tRoot + vec3(to.x * .20 + sin(uTime * 3.2) * .038, .02 + to.y * .12, -.22 + to.z * .12);
  float stalk = cone(p, tRoot, tMid, .082, .042);
  // Musical guitar-headstock inspired shark tail fin (angled upper fin w/ tiny tuning-peg nubs + lower fluke!)
  vec3 tipU = tMid + vec3(to.x * .14, .18, -.14);
  vec3 tipD = tMid + vec3(to.x * .12, -.11, -.10);
  float lobeU = cone(p, tMid, tipU, .052, .024);
  float lobeD = cone(p, tMid, tipD, .042, .016);
  vec3 peg1 = mix(tMid, tipU, .45) + vec3(0., .048, .01);
  vec3 peg2 = mix(tMid, tipU, .75) + vec3(0., .042, .01);
  float pegs = min(length(p - peg1) - .020, length(p - peg2) - .020);
  float tailFin = smin(stalk, min(smin(lobeU, pegs, .012), lobeD), .024);
  return min(dorsal, tailFin);
}
float wesleyPawsD(vec3 p){
  // Two dainty tilted biscuit-tan oval paws resting cleanly on lower-mid white belly (reach out on clicks!)
  float pL = stubLeg(p, uLeg[0], uLeg[1], .052, .046);
  float pR = stubLeg(p, uLeg[2], uLeg[3], .052, .046);
  return min(pL, pR);
}
float wesleyBootsD(vec3 p){
  // Two cute stubby maroon-red booties peeking neatly under the bottom of the white egg!
  float fL = stubLeg(p, uLeg[4], uLeg[5], .076, .068);
  float fR = stubLeg(p, uLeg[6], uLeg[7], .076, .068);
  return min(fL, fR);
}
float headD(vec3 h){
  float d = smin(wesleyEggD(h), wesleyFlippersD(h), .024);
  return min(d, wesleyEarsD(h));
}
float map(vec3 p){
  vec3 h = toHead(p);
  float d = headD(h);
  d = smin(d, wesleyBackFinsD(p), .038);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    d = smin(d, wesleyPawsD(p), .022);
    d = smin(d, wesleyBootsD(p), .028);
  }
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.48, .70, dot(nrm, normalize(vec3(.20, .92, .54))));
  vec3 h = toHead(p);
  float dEgg = wesleyEggD(h);
  float dEar = wesleyEarsD(h);
  float dFlip = wesleyFlippersD(h);
  float dBack = wesleyBackFinsD(p);
  float dPaw = wesleyPawsD(p);
  float dBoot = wesleyBootsD(p);

  vec3 sharkBlue  = mix(vec3(.27, .43, .57), vec3(.37, .55, .70), lit);
  vec3 bellyWhite = mix(vec3(.92, .94, .96), vec3(1.0, 1.0, 1.0), lit);
  vec3 pupTan     = mix(vec3(.78, .63, .49), vec3(.89, .75, .61), lit);
  vec3 earInner   = mix(vec3(.90, .82, .72), vec3(.97, .91, .84), lit);
  vec3 pupCream   = mix(vec3(.93, .89, .84), vec3(.99, .97, .94), lit);
  vec3 bootRed    = mix(vec3(.50, .13, .17), vec3(.68, .21, .26), lit);
  vec3 sharkRed   = mix(vec3(.58, .12, .16), vec3(.74, .18, .22), lit);
  vec3 darkInk    = vec3(.22, .15, .13);

  // 1. Sleek floppy biscuit-tan puppy ears (with pale inner-ear cream fold near temple!)
  if(dEar < .018 && dEar <= dEgg + .006){
    float innerFold = smoothstep(.35, .25, abs(h.x)) * smoothstep(.08, .22, h.y) * step(0.0, h.z);
    return mix(pupTan, earInner, innerFold * .82);
  }
  // 2. Maroon-red booties at the very bottom!
  if(dBoot < .018 && dBoot <= dEgg + .008){
    return bootRed;
  }
  // 3. Dainty biscuit-tan paws on the front belly!
  if(dPaw < .018 && dPaw <= dEgg + .008){
    return pupTan;
  }
  // 4. Slate-blue hugging flippers & back dorsal/guitar-shark tail!
  if((dFlip < .015 && dFlip < dEgg + .006) || (dBack < .016 && dBack < dEgg + .006)){
    return sharkBlue;
  }

  // ---- UNIFIED EGG SURFACE MAPPING (100% ALIGNED TO OFFICIAL WESLEY REFERENCE!) ----
  // Normalized vertical coordinate uY in [-1.0 (bottom) .. +1.0 (top crown)]!
  vec3 col = sharkBlue;
  float uY = h.y / .475;
  vec2 f = vec2(abs(h.x), h.y);

  // Only paint front zones on the front hemisphere of the egg
  if(h.z > -.02){
    // A. White shark belly + upper white shark mouth arch rising all the way to uY = +0.79!
    float bellyW = .375 - .08 * max(0.0, -uY - .45);
    float inBelly = smoothstep(bellyW + .02, bellyW - .015, f.x) * smoothstep(.02, .10, h.z);
    // White arch curves cleanly right beneath the shark's top eyes & gills!
    float archTop = .375 - 1.35 * h.x * h.x;
    float inWhiteArch = smoothstep(archTop + .018, archTop - .012, h.y) * inBelly;
    col = mix(col, bellyWhite, inWhiteArch);

    // B. TOP CROWN OF THE SHARK HOOD (uY = +0.62 .. +0.96, right at the VERY TOP of the egg!):
    if(h.y > .25 && h.z > .02){
      // 1) Compact dark-red shark mouth with 5 CRISP WHITE DOWNWARD-POINTING TEETH at top of white arch!
      //    Exact match to Wesley reference: flat bottom, arched top, white teeth hanging down from top edge!
      vec2 mp = vec2(h.x, h.y - .322);
      float mouthOval = length(vec2(mp.x / .096, mp.y / .034)) - 1.0;
      float mouthFlatBot = -(mp.y + .022);
      float inMouth = smoothstep(.08, -.08, max(mouthOval, mouthFlatBot * 12.0));
      // 5 crisp triangular white teeth pointing DOWN into the red mouth from the top edge!
      float toothX = abs(fract((h.x + .095) * 26.3) - .5) * 2.0; // 5 teeth across [-0.095, +0.095]
      float toothCut = .330 + .020 * (1.0 - toothX);
      float isTooth = smoothstep(toothCut - .004, toothCut + .004, h.y) * step(abs(h.x), .092);
      col = mix(col, mix(sharkRed, bellyWhite, isTooth), inMouth);

      // 2) Two dark-navy tilted oval shark eyes right near the very apex of the blue hood!
      float sEye = length(vec2((f.x - .052) / .028, (h.y - .410 + f.x * .22) / .012)) - 1.0;
      col = mix(col, vec3(.14, .19, .26), smoothstep(.16, -.16, sEye));

      // 3) 3 crisp tiny dark gill slits on each side right beside the shark eyes!
      float g1 = seg(f, vec2(.136, .392), vec2(.124, .354));
      float g2 = seg(f, vec2(.160, .382), vec2(.148, .344));
      float g3 = seg(f, vec2(.184, .370), vec2(.172, .332));
      float gills = min(g1, min(g2, g3)) - .0052;
      col = mix(col, vec3(.14, .21, .29), smoothstep(.005, -.004, gills));
    }

    // C. BIG ADORABLE ROUND PUPPY HEAD (centered at h.y = +0.105, filling the upper-middle egg!):
    //    Top edge at h.y ~ +0.295 (right below the red shark mouth!), chin curve at h.y ~ -0.095!
    vec2 pf = vec2(h.x, h.y - .102);
    float tuft = .018 * exp(-pow((h.x - .015) / .038, 2.0)) * step(0.0, pf.y);
    float pupCircle = length(vec2(pf.x / .345, (pf.y - tuft) / .208)) - 1.0;
    float inPup = smoothstep(.022, -.018, pupCircle) * smoothstep(.06, .14, h.z);
    if(inPup > .01){
      // Warm biscuit-tan upper head mask + wide soft cream-white forehead blaze + bright cream lower cheeks!
      float blazeW = .044 + .065 * smoothstep(.10, .27, h.y) + .045 * smoothstep(.12, .02, h.y);
      float isBlaze = smoothstep(blazeW + .022, blazeW - .016, f.x);
      float isLowerCream = smoothstep(.095, .048, h.y);
      vec3 pCol = mix(pupTan, pupCream, max(isBlaze, isLowerCream));

      // Round warm-peach muzzle circle centered directly between lower eyes!
      float muz = length(vec2(h.x / .096, (h.y - .022) / .068)) - 1.0;
      pCol = mix(pCol, mix(vec3(.93, .81, .73), vec3(.99, .89, .82), lit), smoothstep(.08, -.08, muz));

      // Two cute warm-brown tilted oval eyebrows directly above the eyes!
      float brow = length(vec2((f.x - .126) / .036, (h.y - .198) / .018)) - 1.0;
      pCol = mix(pCol, vec3(.48, .34, .25), smoothstep(.14, -.14, brow));

      // GIANT GLOSSY DARK-CHOCOLATE PUPPY EYES w/ soft brown rim & centered inner-lower white catchlight!
      vec2 pe = vec2(f.x - .145, h.y - .118);
      vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
      vec3 ec = customEye.x >= 0. ? customEye : vec3(.17, .11, .09);
      float w = .0075;
      if(uEye < .5){
        float lid = mix(.084, -.074, uBlink) - max(0., uGrump) * (.022 + .020 * step(pe.x, 0.));
        float eye = max(length(pe * vec2(.90, 1.04)) - .070, pe.y - lid);
        float rimE = length(pe * vec2(.90, 1.04)) - .079;
        // Single iconic bright white circular catchlight near the inner-center of each eye (matching Wesley!)
        float hi1 = length(pe - vec2(-.014, .002)) - .024;
        pCol = mix(pCol, vec3(.38, .28, .23), smoothstep(w, -w, max(rimE, pe.y - lid)) * .55);
        vec3 eCol = mix(ec, vec3(1.), smoothstep(.005, -.004, hi1));
        pCol = mix(pCol, eCol, smoothstep(w, -w, eye));
      } else {
        float s = uEye < 1.5 ? max(abs(pe.y + .008 - 2.5 * pe.x * pe.x) - .014, abs(pe.x) - .064)
                : (uEye < 2.5 ? max(abs(pe.y - .012 + 3.2 * pe.x * pe.x) - .015, abs(pe.x) - .064)
                : min(seg(pe, vec2(-.046, -.046), vec2(.046, .046)), seg(pe, vec2(-.046, .046), vec2(.046, -.046))) - .015);
        pCol = mix(pCol, darkInk, smoothstep(w, -w, s));
      }

      // Rosy happy blush when purring/playing
      if(uBlush > .05){
        float bl = length((f - vec2(.225, .048)) * vec2(.92, 1.45)) - .056;
        pCol = mix(pCol, vec3(.98, .66, .74), smoothstep(.028, -.018, bl) * clamp(uBlush, 0., 1.) * .55);
      }

      // Two crisp dark-brown W-zigzag cheek whiskers angled nicely on the lower cream cheeks!
      if(f.x > .080 && f.x < .235 && h.y < .010 && h.y > -.085){
        float z1 = seg(f, vec2(.095, -.025), vec2(.118, -.062));
        float z2 = seg(f, vec2(.118, -.062), vec2(.142, -.022));
        float z3 = seg(f, vec2(.142, -.022), vec2(.166, -.058));
        float z4 = seg(f, vec2(.166, -.058), vec2(.190, -.018));
        float zz = min(min(z1, z2), min(z3, z4)) - .0065;
        pCol = mix(pCol, vec3(.40, .28, .22), smoothstep(.005, -.004, zz));
      }

      // Chocolate-brown rounded-triangle puppy nose + :3 smile + adorable pink blep tongue w/ vertical cleft!
      float nose = length(vec2(h.x * 1.12, (h.y - .052) * 1.32)) - .025;
      pCol = mix(pCol, vec3(.38, .27, .22), smoothstep(.005, -.004, nose));
      // Vertical philtrum stem from nose down into smile
      float stem = seg(vec2(h.x, h.y), vec2(0., .044), vec2(0., .022)) - .0055;
      pCol = mix(pCol, darkInk, smoothstep(.004, -.003, stem));
      // Pink blep tongue right under the :3 smile with crisp center dark cleft line
      float tLen = .034 + .028 * clamp(uOpen, 0., 1.);
      float tongue = length(vec2(h.x / .042, (h.y - .004 + .010 * uOpen) / tLen)) - 1.0;
      float tCleft = seg(vec2(h.x, h.y), vec2(0., .022), vec2(0., -.012 - .012 * uOpen)) - .005;
      vec3 tCol = mix(vec3(.88, .44, .54), vec3(.52, .18, .26), smoothstep(.004, -.003, tCleft));
      pCol = mix(pCol, tCol, smoothstep(.08, -.08, tongue));
      // Crisp dark :3 smile curving directly over the top of the pink blep tongue
      float wx = abs(f.x - .030);
      float smile = max(abs(h.y - .024 - 11.0 * wx * wx) - .0068, f.x - .064);
      pCol = mix(pCol, darkInk, smoothstep(.005, -.004, smile));

      col = mix(col, pCol, inPup);
    }

    // D. CLEAN WHITE LOWER BELLY DETAILS: Official Red WilliamEst Shark-Guitar Logo + Kangaroo Pocket!
    if(inWhiteArch > .5 && inPup < .1 && h.y < -.08 && h.z > .18){
      // 1) Crisp dark-red WilliamEst (WE) Guitar-Shark chest emblem centered well below the chin!
      vec2 ep = vec2(h.x, h.y + .185);
      // Right half: sleek red outlined shark-head triangle pointing right
      float shTop = seg(ep, vec2(-.010, .028), vec2(.072, .004));
      float shBot = seg(ep, vec2(-.010, -.026), vec2(.072, .004));
      float shMid = seg(ep, vec2(.006, .002), vec2(.048, .002));
      // Left half: tiny 3-peg guitar headstock lines joining the shark
      float gt1 = seg(ep, vec2(-.066, .024), vec2(-.010, .016));
      float gt2 = seg(ep, vec2(-.068, .002), vec2(-.010, .002));
      float gt3 = seg(ep, vec2(-.064, -.020), vec2(-.010, -.012));
      float gtBar = seg(ep, vec2(-.056, -.024), vec2(-.052, .028));
      float emblem = min(min(min(shTop, shBot), shMid), min(min(gt1, gt2), min(gt3, gtBar))) - .0062;
      col = mix(col, sharkRed, smoothstep(.0045, -.0035, emblem));

      // 2) Crisp semicircular grey-outlined kangaroo pocket near the bottom of the white belly!
      vec2 pp = vec2(h.x, h.y + .335);
      float pkArc = max(abs(length(pp * vec2(.88, 1.12)) - .108) - .0055, pp.y);
      float pkTop = max(abs(pp.y) - .0055, abs(pp.x) - .123);
      float pocket = min(pkArc, pkTop);
      col = mix(col, vec3(.66, .70, .74), smoothstep(.005, -.004, pocket));
    }
  }
  return col;
}
"#;

// ============================================================================
// SKIN 30: CHIIKAWA (Faithful Nagano Design: Big Balloon Head, Narrower Pear Belly,
// Tiny Stubby Limbs, Eyebrows, Crescent-Shine Eyes, //// Blush Hatches & Spiky Pink Sasumata!)
// ============================================================================
const BODY_CHIIKAWA: &str = r#"
float chiikawaEarsD(vec3 h){
  // Two iconic tiny round protruding ears clearly popping up from the smooth round dome!
  vec3 eL = vec3(-.270, .338, -.020) + uKOff[0] * .09;
  vec3 eR = vec3( .270, .338, -.020) + uKOff[1] * .09;
  float r = .086;
  return min(ell(h - eL, vec3(r, r * .98, r * .88)), ell(h - eR, vec3(r, r * .98, r * .88)));
}
float chiikawaSasumataGripD(vec3 p){
  if(uMorph < .05) return 9.0;
  float sc = clamp(uMorph, 0., 1.);
  vec3 grip = uLeg[3] + vec3(.04, .03, .05);
  vec3 sw = uKOff[2];
  vec3 dir = normalize(vec3(.16 + sw.x * .25, .64 - clamp(uEar, -.5, 1.0) * .38 + sw.y * .22, .48 + clamp(uEar, -.2, 1.0) * .48 + sw.z * .20));
  vec3 bot = grip - dir * (.24 * sc);
  vec3 mid = grip - dir * (.08 * sc);
  return cone(p, bot, mid, .028 * sc, .027 * sc);
}
float chiikawaSasumataD(vec3 p){
  // Signature 3D pastel-pink Chiikawa Sasumata (2-pronged fork with outer barbs & white handle grip)!
  if(uMorph < .05) return 9.0;
  float sc = clamp(uMorph, 0., 1.);
  vec3 grip = uLeg[3] + vec3(.04, .03, .05);
  vec3 sw = uKOff[2];
  vec3 dir = normalize(vec3(.16 + sw.x * .25, .64 - clamp(uEar, -.5, 1.0) * .38 + sw.y * .22, .48 + clamp(uEar, -.2, 1.0) * .48 + sw.z * .20));
  vec3 side = normalize(cross(dir, vec3(0., 1., .05)) + vec3(1e-4, 0., 0.));
  vec3 bot = grip - dir * (.24 * sc);
  vec3 top = grip + dir * (.44 * sc);
  float shaft = cone(p, bot, top, .026 * sc, .024 * sc);
  // Curved U-shaped two-prong fork + signature tiny outer barbs along each prong!
  vec3 fL = top + side * (.125 * sc) + dir * (.11 * sc);
  vec3 fR = top - side * (.125 * sc) + dir * (.11 * sc);
  vec3 tL = fL + dir * (.145 * sc) - side * (.018 * sc);
  vec3 tR = fR + dir * (.145 * sc) + side * (.018 * sc);
  float forkL = min(cone(p, top, fL, .024 * sc, .022 * sc), cone(p, fL, tL, .022 * sc, .020 * sc));
  float forkR = min(cone(p, top, fR, .024 * sc, .022 * sc), cone(p, fR, tR, .022 * sc, .020 * sc));
  float barbs = min(
    min(length(p - (fL + side * (.032 * sc) + dir * (.03 * sc))) - .022 * sc,
        length(p - (fL + side * (.028 * sc) + dir * (.09 * sc))) - .022 * sc),
    min(length(p - (fR - side * (.032 * sc) + dir * (.03 * sc))) - .022 * sc,
        length(p - (fR - side * (.028 * sc) + dir * (.09 * sc))) - .022 * sc)
  );
  float tips = min(length(p - tL) - .026 * sc, length(p - tR) - .026 * sc);
  return smin(shaft, min(min(forkL, forkR), min(barbs, tips)), .015);
}
float headD(vec3 h){
  vec3 jg = uKOff[3];
  float sq = 1.0 + clamp(jg.y, -.12, .12);
  // Iconic big smooth balloon head (wider than tall, rounded dome top + soft puffy cheeks)!
  float mainH = ell(h + vec3(jg.x * .03, 0., 0.), vec3(.470 * sq, .365 / sq, .405 * sq));
  float cheeks = ell(h - vec3(0., -.062, .018), vec3(.486 * sq, .268 / sq, .392));
  float d = smin(mainH, cheeks, .085);
  return smin(d, chiikawaEarsD(h), .030);
}
float map(vec3 p){
  vec3 jg = uKOff[3];
  float sq = 1.0 + clamp(jg.y, -.14, .14);
  // Narrower rounded pear tummy (~71% of head width) creating Chiikawa's iconic cheek-to-tummy tuck!
  float body = smin(
    ell(p - (uP + vec3(jg.x * .04, .01, 0.)), vec3(.336 * sq, .236 / sq, .312 * sq)),
    ell(p - (uC + vec3(jg.x * .03, .00, 0.)), vec3(.322 * sq, .165 / sq, .305 * sq)),
    .10
  );
  // Distinct tiny round spherical cotton-ball tail tucked low on the back!
  float tail = ell(p - (uP + vec3(jg.x * .05, -.03, -.315)), vec3(.082, .080, .082));
  float d = smin(body, tail, .036);
  float lb = length(p - uLegBound.xyz) - uLegBound.w;
  if(lb < d + .10){
    // Tiny slim stubby arms at cheek-tummy tuck & tiny slim stubby legs under the curved belly!
    float aL = stubLeg(p, uLeg[0], uLeg[1], .052, .040);
    float aR = stubLeg(p, uLeg[2], uLeg[3], .052, .040);
    float fL = stubLeg(p, uLeg[4], uLeg[5], .058, .046);
    float fR = stubLeg(p, uLeg[6], uLeg[7], .058, .046);
    d = smin(d, min(min(aL, aR), min(fL, fR)), .034);
  }
  float hb = length(p - uHeadBound.xyz) - uHeadBound.w;
  if(hb < d + .10) d = smin(d, headD(toHead(p)), .068);
  if(uMorph >= .05) d = min(d, chiikawaSasumataD(p));
  return d;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  float lit = smoothstep(-.52, .68, dot(nrm, normalize(vec3(.20, .90, .55))));
  if(uMorph >= .05 && chiikawaSasumataD(p) < .016){
    if(chiikawaSasumataGripD(p) < .018) return mix(vec3(.90, .89, .88), vec3(1.0), lit);
    float gloss = pow(max(0., dot(nrm, normalize(vec3(.3, .9, .5)))), 12.0);
    return mix(vec3(.92, .56, .68), vec3(1.0, .76, .84), lit) + vec3(.16) * gloss;
  }
  vec3 h = toHead(p);
  float hd = (length(p - uHeadBound.xyz) < uHeadBound.w + .06) ? headD(h) : 9.0;
  // Clean bright snow-white Chiikawa body!
  vec3 col = mix(vec3(.94, .935, .93), vec3(1.0, 1.0, 1.0), lit);
  if(h.z > .05 && hd < .02 && chiikawaEarsD(h) > .018){
    vec2 f = vec2(abs(h.x), h.y);
    vec3 ink = vec3(.14, .10, .10);

    // 1. Iconic soft pastel-pink oval cheeks + 4 CRISP DARK DIAGONAL BLUSH HATCHES (////)!
    float blAmt = .65 + .35 * clamp(uBlush, 0., 1.);
    float bl = length((f - vec2(.268, -.086)) * vec2(.82, 1.32)) - .078;
    col = mix(col, vec3(1.0, .71, .78), smoothstep(.026, -.018, bl) * blAmt);
    if(bl < .018){
      // 4 crisp parallel diagonal hatch strokes (////) on each cheek — Nagano's #1 signature!
      float cx = h.x < 0. ? -.268 : .268;
      vec2 cp = vec2(h.x - cx, h.y + .086);
      float h1 = seg(cp, vec2(-.042 - .009, -.022), vec2(-.042 + .009, .022));
      float h2 = seg(cp, vec2(-.014 - .009, -.024), vec2(-.014 + .009, .024));
      float h3 = seg(cp, vec2( .014 - .009, -.024), vec2( .014 + .009, .024));
      float h4 = seg(cp, vec2( .042 - .009, -.022), vec2( .042 + .009, .022));
      float hatches = min(min(h1, h2), min(h3, h4)) - .0068;
      col = mix(col, ink, smoothstep(.005, -.004, hatches));
    }

    // 2. Signature short horizontal eyebrows (—  —) directly above each eye!
    float grTilt = max(0., uGrump) * .022;
    float brow = seg(f, vec2(.108, .106 - grTilt), vec2(.172, .098 + grTilt)) - .0105;
    col = mix(col, ink, smoothstep(.005, -.004, brow));

    // 3. Iconic large glossy Chiikawa eyes with big upper white dot + lower curved white crescent!
    vec2 pe = vec2(f.x - .142, h.y - .004);
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    vec3 ec = customEye.x >= 0. ? customEye : ink;
    float w = .007;
    if(uEye < .5){
      float lid = mix(.085, -.075, uBlink) - max(0., uGrump) * (.022 + .020 * step(pe.x, 0.));
      float eye = max(length(pe * vec2(1.06, .96)) - .064, pe.y - lid);
      // Big bold upper white oval highlight
      float hiTop = length((pe - vec2(-.004, .020)) * vec2(.96, 1.08)) - .025;
      // Curved white inner lower crescent rim (classic Nagano glossy eye shine!)
      float hiArc = max(abs(length(pe - vec2(0., -.006)) - .040) - .0085, pe.y + .018);
      vec3 eCol = mix(ec, vec3(1.), max(smoothstep(.005, -.004, hiTop), smoothstep(.005, -.004, hiArc) * .92));
      // Shimmering cyan watery tears when startled/crying (uFan > 0.2)!
      if(uFan > .20){
        float tear = max(length(pe - vec2(0., -.028)) - .036, -eye - .005);
        eCol = mix(eCol, vec3(.62, .90, 1.0), smoothstep(.008, -.006, tear) * clamp(uFan, 0., 1.) * .85);
      }
      col = mix(col, eCol, smoothstep(w, -w, eye));
    } else {
      float s = uEye < 1.5 ? max(abs(pe.y + .006 - 2.4 * pe.x * pe.x) - .014, abs(pe.x) - .060)
              : (uEye < 2.5 ? max(abs(pe.y - .012 + 3.0 * pe.x * pe.x) - .015, abs(pe.x) - .060)
              : min(seg(pe, vec2(-.046, -.046), vec2(.046, .046)), seg(pe, vec2(-.046, .046), vec2(.046, -.046))) - .015);
      col = mix(col, ink, smoothstep(w, -w, s));
    }

    // 4. Tiny bold black nose dot directly atop crisp 'ω' mouth (+ pink-lined open 'わ!!' mouth)!
    if(h.z > .24){
      float nose = length(vec2(h.x / .018, (h.y + .064) / .014)) - 1.0;
      col = mix(col, ink, smoothstep(.18, -.18, nose));
      float wx = abs(f.x - .032);
      float wline = max(abs(h.y + .094 - 11.5 * wx * wx) - .0085, f.x - .066);
      float chin = max(abs(h.y + .126 - 9.0 * f.x * f.x) - .007, f.x - .026);
      col = mix(col, ink, smoothstep(.005, -.004, wline));
      if(uOpen > .15){
        float mOut = length(vec2(h.x / .046, (h.y + .124) / (.020 + .046 * uOpen))) - 1.0;
        float mIn  = length(vec2(h.x / .034, (h.y + .124) / (.012 + .036 * uOpen))) - 1.0;
        col = mix(col, ink, smoothstep(.10, -.10, mOut));
        col = mix(col, vec3(.96, .52, .62), smoothstep(.10, -.10, mIn));
      } else {
        col = mix(col, ink, smoothstep(.005, -.004, chin) * .85);
      }
    }
  }
  return col;
}
"#;

// ============================================================================
// SKIN 31: JELLYFISH — Full 5-Layer Hydrodynamic Engine:
//   1. Dynamic Bones (`uTail[0..17]`): 9 hierarchical 2-link Root->Mid->Tip viscous chains
//   2. Soft-Body Physics (`uKOff[0..3]`): volume-preserving mesoglea bell, shear & 4-quadrant skirt flex
//   3. Jiggle Physics (`uKOff[5..7]`): inner peach lantern core slosh + dome gel quiver + skirt ring jiggle
//   4. Secondary Motion (`uScarf`): phase-delayed rim/arm overlap + bioluminescent impulse wave
//   5. Vertex Animation: GPU peristaltic bell muscle wave + traveling velvety silk ruffles
// ============================================================================
const BODY_JELLYFISH: &str = r#"
float jellyBellD(vec3 h){
  // Layer 2 (Soft-Body) + Layer 3 (Jiggle) + Layer 5 (Vertex Animation) on translucent mesoglea bell!
  vec3 sbSqz   = uKOff[0]; // volume-preserving axial squash/stretch
  vec3 sbShear = uKOff[1]; // gelatinous horizontal crown shear
  vec3 sbSkirt = uKOff[2]; // 4-quadrant water-pressure skirt compliance
  vec3 sbWave  = uKOff[3]; // peristaltic contraction wave [apex, mid, rim]
  vec3 coreJg  = uKOff[5]; // inner glowing peach lantern core jiggle!
  vec3 domeJg  = uKOff[6]; // high-elasticity mesoglea surface gel jiggle
  vec3 rimJg   = uKOff[7]; // bell skirt ring jiggle

  // Volume-preserving axial stretch: sx * sy * sz = 1.0 (true water-filled jelly conservation!)
  float sy = clamp(1.0 + sbSqz.y * .42 + domeJg.y * .22 + sbWave.x * .14, .78, 1.24);
  float sxz = inversesqrt(sy);

  // Peristaltic vertical coordinate v: 0 at apex (+0.34), 1 at lower skirt (-0.08)
  vec3 q = h - vec3(domeJg.x * .026, .05, domeJg.z * .022);
  float v = clamp((.34 - q.y) / .42, 0.0, 1.0);
  // Gelatinous shear: upper dome crown lags smoothly behind horizontal acceleration & turns!
  float crownW = smoothstep(.0, 1.0, 1.0 - v);
  q.x -= sbShear.x * .14 * crownW;
  q.z -= sbShear.z * .14 * crownW;

  // Peristaltic contraction wave propagating Apex -> Mid -> Rim (overlapping secondary motion!)
  float localSqz = mix(mix(sbWave.x, sbWave.y, smoothstep(.0, .55, v)), sbWave.z, smoothstep(.45, 1.0, v));
  // GPU Vertex Animation: subtle traveling muscle ripple down the bell wall + 16-lobed organic margin!
  float ang = atan(q.z, q.x);
  float rXZ = length(q.xz);
  float periWave = .012 * sin(v * 6.2 - uTime * 2.2 - sbWave.y * 2.0) * smoothstep(.10, .85, v);
  // 4-quadrant soft-body skirt compliance: leading rim compresses softly, trailing rim flares!
  float quadFlex = (q.x * sbSkirt.x + q.z * sbSkirt.y) * .24 * smoothstep(.35, 1.0, v);
  float rimLobe = (.011 + abs(rimJg.y) * .018) * sin(ang * 16.0 + uTime * .95 + rimJg.x * 3.0) * smoothstep(.20, .42, rXZ);

  float rx = (.452 * sxz) - localSqz * .068 + periWave + quadFlex;
  float ry = (.332 * sy);
  // Lower coronal muscle ring pinches cleanly inward during power stroke
  float lowerMask = smoothstep(.18, -.08, q.y);
  float pinch = 1.0 + localSqz * .20 * lowerMask;
  vec3 qs = vec3(q.x * pinch, q.y, q.z * pinch);
  float outerDome = ell(qs, vec3(rx, ry, rx));

  float cutPlane = -(q.y + .068 + sbWave.z * .026 + rimJg.y * .018 + rimLobe);
  float bell = max(outerDome, cutPlane);

  // Flexible crystal bell margin lip curling smoothly inward on contraction & rippling with rimJg!
  float rimR = rx * (.91 - sbWave.z * .10);
  vec2 tr = vec2(rXZ - rimR, q.y + .066 + sbWave.z * .022 + rimJg.y * .020 - rimLobe * .65);
  float rim = length(tr * vec2(1.0, 1.32)) - .044;

  // Inner glowing peach-coral core with its own independent Jiggle Physics (coreJg = uKOff[5])!
  vec3 cPos = vec3(coreJg.x * .16, -.075 + coreJg.y * .14, coreJg.z * .16);
  float cSq = clamp(1.0 + coreJg.y * .28, .86, 1.16);
  float innerCore = ell(q - cPos, vec3(rx * .45 * cSq, .17 / cSq, rx * .45 * cSq));
  return smin(smin(bell, rim, .044), innerCore, .058);
}
float jellyOneRuffleArmD(vec3 p, int idx, float ang){
  // Layer 1 (Hierarchical 2-Link Dynamic Bones): Root -> Mid Bone (uTail[idx]) -> Tip Bone (uTail[5+idx])!
  float c = cos(ang), s = sin(ang);
  float fi = float(idx);
  float armLag = clamp(uScarf.y, 0.0, 1.0);
  float impEnergy = clamp(uScarf.z, 0.0, 1.0);
  vec3 midBone = uTail[idx];
  vec3 tipBone = uTail[5 + idx];

  // Root follows inner bell contraction & inner core jiggle smoothly!
  float radScale = 1.0 - armLag * .16;
  vec3 root = uH + vec3(c * .11 * radScale + uKOff[5].x * .08, -.05 + uKOff[5].y * .05, s * .11 * radScale + uKOff[5].z * .08);
  float len = .74 + .05 * sin(fi * 2.1);

  // Serene calm laminar micro-drift at rest (NEVER wildly flailing!)
  float ph = uTime * 1.10 + fi * 1.18;
  float driftX = sin(ph) * .020;
  float driftZ = cos(ph * .86 + fi * .7) * .018;

  // Front-left (idx 0) & front-right (idx 1) reach gracefully to touch the pointer tip on clicks!
  vec3 reachOff = vec3(0.);
  float reachAmt = 0.;
  if(idx == 0 && uLeg[1].z > .45){
    reachAmt = clamp((uLeg[1].z - .45) * 2.2, 0., 1.);
    reachOff = (uLeg[1] - (root + vec3(c * .09, -.56, s * .09))) * reachAmt;
  } else if(idx == 1 && uLeg[3].z > .45){
    reachAmt = clamp((uLeg[3].z - .45) * 2.2, 0., 1.);
    reachOff = (uLeg[3] - (root + vec3(c * .09, -.56, s * .09))) * reachAmt;
  }

  // Hierarchical 2-link dynamic bone control points (Mid Bone + Child Tip Bone!)
  vec3 B = root + vec3(c * .09 * radScale + driftX * .5 + midBone.x * .62 + reachOff.x * .45,
                       -len * .48 + midBone.y * .45 + reachOff.y * .45,
                       s * .09 * radScale + driftZ * .5 + midBone.z * .68 + reachOff.z * .45);
  vec3 C = root + vec3(c * .04 * radScale + driftX + tipBone.x * .86 + reachOff.x,
                       -len + tipBone.y * .58 + reachOff.y,
                       s * .04 * radScale + driftZ + tipBone.z * .94 + reachOff.z);

  // Layer 5 (GPU Vertex Animation): smooth downward laminar wave traveling from root to tip!
  float uEst = clamp((root.y - p.y) / len, 0.0, 1.0);
  float wEnv = smoothstep(0.05, 0.35, uEst) * (1.0 - reachAmt * .75);
  float waveAmp = .018 + impEnergy * .018;
  vec3 pw = p;
  pw.x -= wEnv * waveAmp * sin(uEst * 4.4 - uTime * 1.45 - armLag * 2.2 + fi * 1.25);
  pw.z -= wEnv * waveAmp * cos(uEst * 4.2 - uTime * 1.35 - armLag * 2.0 + fi * 0.95);

  vec2 res = sdBezier(pw, root, B, C);
  float u = res.y;
  // Velvety GPU-animated traveling silk lace ruffles (billowing smoothly when water rushes past!)
  float env = smoothstep(0.0, .14, u) * (1.0 - smoothstep(.56, 1.0, u));
  float twistAng = atan(pw.z - root.z, pw.x - root.x) + u * 5.2 + fi * 1.3;
  float frill = sin(u * 18.0 - uTime * 1.65 - armLag * 2.4 + fi * 1.9) * (.65 + .35 * cos(twistAng * 2.0 + u * 4.5));
  float baseR = mix(.094, .017, pow(u, .84));
  float r = baseR + env * ((.024 + impEnergy * .010) * frill);
  return (res.x - max(r, .015)) * .70;
}
float jellyOneFilamentD(vec3 p, int idx, float ang){
  // Layer 1 (Hierarchical 2-Link Dynamic Bones): Outer Filament Mid (uTail[10+idx]) -> Tip (uTail[14+idx])!
  float c = cos(ang), s = sin(ang);
  float rimLag = clamp(uScarf.x, 0.0, 1.0);
  float impEnergy = clamp(uScarf.z, 0.0, 1.0);
  vec3 midBone = uTail[10 + idx];
  vec3 tipBone = uTail[14 + idx];

  float rimR = .34 - rimLag * .052;
  vec3 root = uH + vec3(c * rimR, -.02 - rimLag * .020 + uKOff[7].y * .018, s * rimR);
  float fi = float(idx + 5);
  float len = .48 + .06 * sin(fi * 1.7);
  float ph = uTime * 1.25 + fi * 1.4;
  float fx = sin(ph) * .022;
  float fz = cos(ph * .9 + fi) * .020;

  vec3 B = root + vec3(-c * .03 + fx * .5 + midBone.x * .68,
                       -len * .48 + midBone.y * .48,
                       -s * .03 + fz * .5 + midBone.z * .74);
  vec3 C = root + vec3(-c * .07 + fx + tipBone.x * .92,
                       -len + tipBone.y * .62,
                       -s * .07 + fz + tipBone.z * 1.02);

  float uEst = clamp((root.y - p.y) / len, 0.0, 1.0);
  float wEnv = smoothstep(0.06, 0.35, uEst);
  float waveAmp = .015 + impEnergy * .016;
  vec3 pw = p;
  pw.x -= wEnv * waveAmp * sin(uEst * 4.8 - uTime * 1.60 - rimLag * 2.0 + fi * 1.4);
  pw.z -= wEnv * waveAmp * cos(uEst * 4.5 - uTime * 1.48 - rimLag * 1.8 + fi * 1.1);

  vec2 res = sdBezier(pw, root, B, C);
  float r = mix(.022, .012, res.y);
  return (res.x - r) * .76;
}
float jellyTentaclesD(vec3 p){
  // 5 lush hierarchical ruffled silk oral arms + 4 delicate hierarchical S-curved outer filaments!
  float d = 9.0;
  const float ARM_ANG[5] = float[5](0.85, 2.29, 0.0, -1.05, -2.10);
  for(int i = min(0, int(uTime)); i < 5; i++){
    d = smin(d, jellyOneRuffleArmD(p, i, ARM_ANG[i]), .032);
  }
  const float FIL_ANG[4] = float[4](0.32, 2.82, -0.45, -2.69);
  for(int j = min(0, int(uTime)); j < 4; j++){
    d = min(d, jellyOneFilamentD(p, j, FIL_ANG[j]));
  }
  return d;
}
float headD(vec3 h){
  return jellyBellD(h);
}
float map(vec3 p){
  float dBell = jellyBellD(toHead(p));
  float tb = length(p - uTailBound.xyz) - uTailBound.w;
  if(tb < dBell + .14){
    dBell = smin(dBell, jellyTentaclesD(p), .050);
  }
  return dBell;
}
vec3 shade(vec3 p, float t){
  vec3 nrm = calcNormal(p);
  vec3 V = -uRd;
  float ndv = clamp(dot(nrm, V), 0.0, 1.0);
  float fresnel = pow(1.0 - ndv, 2.2);
  float lit = smoothstep(-.45, .75, dot(nrm, normalize(vec3(.22, .94, .48))));
  vec3 h = toHead(p);
  float dBell = jellyBellD(h);
  float charge = clamp(uMorph, 0., 1.);
  float impEnergy = clamp(uScarf.z, 0., 1.);
  float sleepDim = uEye > .5 && uEye < 1.5 ? .72 : 1.0;
  vec3 accentCore = uEyeL.x >= 0. ? mix(vec3(1.0, .68, .58), uEyeL, .55) : vec3(1.0, .68, .58);

  if(dBell > .024){
    // Flowing ruffled oral silk arms & S-curved filaments with traveling bioluminescent wave!
    float u = clamp((uH.y - .03 - p.y) / .78, 0., 1.);
    float rDist = length(p.xz - uH.xz);
    float isFilament = smoothstep(.25, .34, rDist) * (1.0 - smoothstep(.42, .65, u));
    float laceCrest = pow(clamp(1.0 - abs(dot(nrm, V)), 0.0, 1.0), 1.55) * (.55 + .45 * sin(u * 18.0 - uTime * 1.65 - uScarf.y * 2.4));
    // Secondary-motion bioluminescent light pulse gliding smoothly down the silk ribbons!
    float bioPulse = pow(.5 + .5 * sin(u * 6.5 - uTime * 3.2), 3.0) * (.18 + .55 * impEnergy + .45 * charge);
    vec3 peachTop  = mix(vec3(.96, .54, .56), vec3(1.0, .78, .68), lit);
    vec3 roseLilac = mix(vec3(.74, .46, .84), vec3(.96, .78, .96), lit);
    vec3 violetTip = mix(vec3(.18, .28, .86), vec3(.38, .58, 1.0), lit);
    vec3 col = mix(peachTop, roseLilac, smoothstep(.04, .42, u));
    col = mix(col, violetTip, smoothstep(.44, .92, u));
    col += mix(vec3(.96, .86, 1.0), vec3(.54, .82, 1.0), smoothstep(.42, .90, u)) * (laceCrest * .46 + bioPulse * .28);
    vec3 filCol = mix(vec3(.94, .46, .50), vec3(.46, .58, .98), smoothstep(.18, .75, u));
    col = mix(col, filCol, isFilament * .78);
    col += mix(vec3(.30, .72, 1.0), vec3(1.0, .52, .86), charge * .5) * fresnel * (.38 + .55 * charge + .25 * impEnergy);
    return col * sleepDim;
  }

  // ---- OPTICAL TRANSLUCENT DEEP-SAPPHIRE GLASS DOME WITH JIGGLING PEACH-CORAL INNER CORE! ----
  // Notice: inner lantern core position shifts live with `uKOff[5]` (Jiggle Physics!) inside the crystal dome!
  vec3 refr = normalize(mix(uRd, -nrm, .24));
  vec3 coreJg = uKOff[5];
  vec3 hCore = h - vec3(coreJg.x * .16, -.085 + coreJg.y * .14, coreJg.z * .16);
  float tNear = max(0.0, -dot(hCore, refr));
  vec3 closest = hCore + refr * tNear;
  float coreDist = length(closest * vec3(1.38, 1.65, 1.38));
  float innerGlow = exp(-coreDist * coreDist * 11.5);
  float innerHalo = exp(-coreDist * coreDist * 5.2);

  // Subtle translucent radial bell ribs + animated bioluminescent wave traveling from apex to rim!
  float ang = atan(h.z, h.x);
  float rad = length(h.xz);
  float vBell = clamp((.34 - h.y) / .42, 0.0, 1.0);
  float ribs = pow(.5 + .5 * cos(ang * 16.0), 4.0) * smoothstep(.08, .36, rad);
  float ribWave = .65 + .35 * sin(vBell * 6.0 - uTime * 3.0) * (.35 + .65 * impEnergy + .5 * charge);

  vec3 deepGlass   = vec3(.12, .26, .68);
  vec3 midSapphire = vec3(.26, .54, .98);
  vec3 iceCyan     = vec3(.66, .88, 1.0);
  float domeHeight = smoothstep(-.08, .32, h.y);
  vec3 bellCol = mix(deepGlass, midSapphire, .30 + .55 * lit);
  vec3 coreCol = mix(vec3(.96, .56, .78), accentCore, smoothstep(.25, .85, innerGlow));
  float coreMask = clamp(innerHalo * .58 + innerGlow * .62, 0.0, .92) * (1.0 - smoothstep(.16, .34, h.y) * .72);
  bellCol = mix(bellCol, coreCol, coreMask);
  float skirtPink = smoothstep(.02, -.08, h.y) * smoothstep(.20, .40, rad);
  bellCol = mix(bellCol, vec3(.95, .62, .84), skirtPink * .52);
  bellCol += mix(vec3(.42, .72, 1.0), vec3(1.0, .74, .88), skirtPink) * ribs * .24 * ribWave;
  float pulseGlow = .85 + .45 * charge + .22 * impEnergy + .10 * sin(uTime * 3.4);
  bellCol += mix(iceCyan, vec3(1.0, .78, .96), charge * .45) * fresnel * 1.10 * pulseGlow;
  vec3 Hspec = normalize(normalize(vec3(.16, .95, .38)) + V);
  float spec = pow(max(0.0, dot(nrm, Hspec)), 44.0);
  float crownBand = smoothstep(.24, .36, h.y) * smoothstep(.24, .03, rad) * domeHeight;
  bellCol += vec3(.92, .97, 1.0) * (spec * .85 + crownBand * .34);

  return clamp(bellCol * sleepDim, 0.0, 1.0);
}
"#;

pub fn sdf_source(sk: usize) -> Option<String> {
    let body = match sk {
        29 => BODY_SHARKPUP,
        30 => BODY_CHIIKAWA,
        31 => BODY_JELLYFISH,
        _ => return None,
    };
    let mut s = String::with_capacity(COMMON_HEADER.len() + body.len() + COMMON_RAYMARCH_TAIL.len() + 32);
    s.push_str(COMMON_HEADER);
    s.push_str(body);
    s.push_str(COMMON_RAYMARCH_TAIL);
    Some(s)
}
