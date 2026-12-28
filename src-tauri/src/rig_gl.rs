//! Trình dựng 3D SDF thời gian thực trên GPU (OpenGL 3.3 via glow) + hiệu ứng 2D comic AA.
use crate::rig::{self, Placement, Pose3D, AY, F, PX, TILT};
use glow::HasContext;
use std::{f32::consts::TAU, ffi::CString, sync::Arc};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Gdi::*, OpenGL::*}, System::LibraryLoader::*, UI::WindowsAndMessaging::*}};

const VS_FULL: &str = r#"#version 330 core
void main() {
    vec2 p = vec2(-1.0 + float((gl_VertexID & 1) << 2), -1.0 + float((gl_VertexID & 2) << 1));
    gl_Position = vec4(p, 0.0, 1.0);
}"#;

const FS_SDF: &str = r#"#version 330 core
#define HALF 1.48
uniform vec2 uRes; uniform vec3 uRo, uRx, uUp, uRd;
uniform float uGrump, uBlink, uEar, uEye, uOpen, uBlush, uSkin;
uniform vec3 uP, uMid, uC, uH, uLeg[8]; uniform vec2 uR; uniform vec4 uRL; uniform mat3 uHR;
uniform vec3 uTail[19], uScarf;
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
  vec3 pa=p-a, ba=b-a; float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.);
  return length(pa-ba*h)-mix(r1,r2,h);
}
float ell(vec3 p, vec3 r){ float k0=length(p/r), k1=length(p/(r*r)); return k0*(k0-1.)/k1; }
vec3 toHead(vec3 p){ return (p-uH)*uHR; }
float tri(vec2 p, vec2 a, vec2 b, vec2 c){
  vec2 e0=b-a,e1=c-b,e2=a-c, v0=p-a,v1=p-b,v2=p-c;
  vec2 q0=v0-e0*clamp(dot(v0,e0)/dot(e0,e0),0.,1.), q1=v1-e1*clamp(dot(v1,e1)/dot(e1,e1),0.,1.), q2=v2-e2*clamp(dot(v2,e2)/dot(e2,e2),0.,1.);
  float s=sign(e0.x*e2.y-e0.y*e2.x);
  vec2 d=min(min(vec2(dot(q0,q0),s*(v0.x*e0.y-v0.y*e0.x)),vec2(dot(q1,q1),s*(v1.x*e1.y-v1.y*e1.x))),vec2(dot(q2,q2),s*(v2.x*e2.y-v2.y*e2.x)));
  return -sqrt(d.x)*sign(d.y);
}
float ear(vec3 m){
  vec2 tip=vec2(.345+uEar*.07,.445-uEar*.07);
  float th=.085*clamp(1.-(m.y-.18)/.32,0.,1.);
  vec2 w=vec2(tri(m.xy,vec2(.015,.235),vec2(.375,.05),tip), abs(m.z+.02)-th);
  return (length(max(w,0.))+min(max(w.x,w.y),0.)-.056)*.9;
}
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
float roundEar(vec3 m){
  // Tai tròn lớn kiểu chồn sương / chuột chinchilla (hoàn toàn không nhọn như mèo)
  vec3 q=m-vec3(.235,.245+uEar*.03,-.03);
  float ca=.86, sa=.51;
  vec3 r=vec3(q.x*ca+q.y*sa, -q.x*sa+q.y*ca, q.z);
  return ell(r, vec3(.165,.195,.052));
}
float fWhiskD(vec3 h){
  vec3 m=vec3(abs(h.x),h.yz);
  float w1=cone(m, vec3(.19,-.065,.14), vec3(.34,-.045,.12), .0075, .003);
  float w2=cone(m, vec3(.19,-.095,.12), vec3(.33,-.112,.10), .0075, .003);
  return min(w1, w2);
}
float scarfD(vec3 p){
  // Khăn len Slytherin sọc xanh lá-cốm dày rõ nét quấn quanh cổ dài + dải khăn bay 3 tua rua theo vật lý lò xo uScarf
  vec3 nc=mix(uC, uH, .50) + vec3(0.,-.02,.03);
  vec3 q=p-nc;
  vec2 tr=vec2(length(q.xz)-.195, q.y);
  float ring=length(tr*vec2(1.,1.05))-.098;
  vec3 t0=nc+vec3(-.17,-.01,-.10);
  vec3 t1=nc+vec3(-.46+uScarf.x*.65, -.08+uScarf.y*.65, -.38+uScarf.z*.65);
  vec3 t2=nc+vec3(-.72+uScarf.x*1.35, .02+uScarf.y*1.35, -.58+uScarf.z*1.25);
  float tail=min(cone(p, t0, t1, .082, .072), cone(p, t1, t2, .072, .056));
  // 3 tua rua len ở đuôi khăn bay theo uScarf
  vec3 td=normalize(t2-t1);
  float f1=cone(p, t2+vec3(0.,.035,0.), t2+td*.13+vec3(0.,.055,0.), .022, .012);
  float f2=cone(p, t2, t2+td*.15, .022, .012);
  float f3=cone(p, t2+vec3(0.,-.035,0.), t2+td*.13+vec3(0.,-.055,0.), .022, .012);
  return smin(ring, min(tail, min(f1, min(f2, f3))), .035);
}
float headD(vec3 h){
  vec3 m=vec3(abs(h.x),h.yz);
  if(uSkin>2.5){
    // Đầu chồn sương tròn bầu phúng phính, mõm ngắn bo tròn dễ thương (không nhọn như chuột)
    float d=ell(h,vec3(.285,.245,.275));
    d=smin(d, ell(m-vec3(.125,-.072,.075), vec3(.138,.112,.125)), .075);
    d=smin(d, ell(h-vec3(0.,-.048,.215), vec3(.118,.085,.098)), .065);
    d=smin(d, roundEar(m), .035);
    return min(d, fWhiskD(h));
  }
  if(uSkin>1.5){
    float d=ell(h,vec3(.35,.32,.32));
    d=smin(d, cone(m, vec3(.21,-.10,.03), vec3(.44,-.15,.01), .13, .030), .055);
    d=smin(d, ell(m-vec3(.078,-.115,.22), vec3(.092,.074,.090)), .032);
    d=smin(d, ell(h-vec3(0.,-.16,.21), vec3(.070,.050,.075)), .030);
    d=smin(d, cone(m, vec3(.23,.10,-.02), vec3(.43,.30,-.04), .115, .020), .035);
    d=min(d, hatD(h));
    return min(d, whiskD(h));
  }
  float d=ell(h,vec3(.43,.34,.35));
  d=smin(d, ell(m-vec3(.19,-.12,.08),vec3(.22,.17,.21)), .12);
  return smin(d, ear(m), .06);
}
float leg(vec3 p, vec3 hip, vec3 foot, float r, float isFront){
  float ext = smoothstep(.18, .36, length(foot - hip));
  vec3 bend = vec3(0., .028, isFront > .5 ? -.046 : .058) * ext;
  vec3 mid = mix(hip, foot, .48) + bend;
  float rEnd = uSkin > 2.5 ? .062 : .082;
  float rMid = mix(r, rEnd, .50);
  float d = smin(cone(p, hip, mid, r, rMid), cone(p, mid, foot, rMid, rEnd), .040);
  if(uSkin>2.5){
    return smin(d, ell(p-foot-vec3(0.,-.006,.028),vec3(.072,.054,.088)), .04);
  }
  return smin(d, ell(p-foot-vec3(0.,-.008,.035),vec3(.092,.072,.115)), .05);
}
float map(vec3 p){
  float rm = mix(uR.x, uR.y, .50) * .97;
  float d = smin(cone(p, uP, uMid, uR.x, rm), cone(p, uMid, uC, rm, uR.y), .085);
  if(uSkin>2.5){
    // Cổ chồn sương dài uốn cong mềm nối ngực tới đầu
    d=smin(d, cone(p, uC, uH-vec3(0.,.04,.03), .150, .122), .07);
  }
  float a=min(leg(p,uLeg[0],uLeg[1],uRL.x,1.),leg(p,uLeg[2],uLeg[3],uRL.y,1.));
  float b=min(leg(p,uLeg[4],uLeg[5],uRL.z,0.),leg(p,uLeg[6],uLeg[7],uRL.w,0.));
  d=smin(d,b,.07); d=smin(d,a,.055);
  float tl=9.;
  if(uSkin>2.5){
    // đuôi chồn sương bông xù dài uốn chữ S (xù to như chổi cọ chai khi uEar>0.4 lúc War Dance/Rage/Zoomie!)
    float puff=1.0 + max(0.0, uEar) * 0.65;
    for(int i=0;i<18;i++){
      float f0=float(i)/18., f1=float(i+1)/18.;
      float r0=(mix(.128, .052, f0) + .046*sin(f0*3.14159)) * puff;
      float r1=(mix(.128, .052, f1) + .046*sin(f1*3.14159)) * puff;
      if(i==17) r1=.030*puff;
      tl=min(tl, cone(p,uTail[i],uTail[i+1],r0,r1));
    }
    vec3 td=normalize(uTail[18]-uTail[17]);
    tl=min(tl, cone(p, uTail[18], uTail[18]+td*.15, .058*puff, .014));
  } else if(uSkin>1.5){
    for(int i=0;i<18;i++){
      float f0=float(i)/18., f1=float(i+1)/18.;
      float r0=mix(.078,.046,f0) + .026*exp(-pow((f0-.84)/.10,2.));
      float r1=mix(.078,.046,f1) + .026*exp(-pow((f1-.84)/.10,2.));
      if(i==17) r1=.014;
      tl=min(tl, cone(p,uTail[i],uTail[i+1],r0,r1));
    }
    vec3 td=normalize(uTail[18]-uTail[17]);
    tl=min(tl, cone(p, uTail[18], uTail[18]+td*.13, .052, .006));
  } else {
    for(int i=0;i<18;i++) tl=min(tl, cone(p,uTail[i],uTail[i+1],.082-float(i)*.0017,.0803-float(i)*.0017));
  }
  d=smin(d,tl,.05);
  d=smin(d, headD(toHead(p)), .06);
  if(uSkin>2.5) d=min(d, scarfD(p));
  return d;
}
float seg(vec2 p, vec2 a, vec2 b){ vec2 q=p-a,c=b-a; return length(q-c*clamp(dot(q,c)/dot(c,c),0.,1.)); }

void main(){
  vec2 uv=(gl_FragCoord.xy/uRes*2.-1.)*HALF;
  vec3 ro=uRo+uRx*uv.x+uUp*uv.y;
  // cắt sớm theo hình cầu bao quanh mèo: bỏ qua ~65% điểm nền trống không cần lặp raymarch
  vec3 oc=ro-vec3(0.,0.55,0.);
  float b=dot(oc,uRd), c=dot(oc,oc)-1.55*1.55, disc=b*b-c;
  if(disc<0.){ fragColor=vec4(0.,1.,0.,0.); return; }
  float sq=sqrt(disc), t=max(1.8,-b-sq), tMax=min(6.0,-b+sq), d=1., near=1.;
  for(int i=0;i<64;i++){ d=map(ro+uRd*t); near=min(near,d); if(d<.001||t>tMax) break; t+=d*.94; }
  if(d>=.001){
    float nearPx = near * uRes.x / (2. * HALF);
    fragColor = vec4(0., clamp(nearPx / 24., 0., 1.), 0., 0.);
    return;
  }
  vec3 p=ro+uRd*t, h=toHead(p);
  float hd=headD(h);
  vec3 col=CAT, eyeC=EYE, pupC=CAT, mouthC=vec3(.55,.55,.60);
  if(uSkin>2.5){
    vec2 ne=vec2(.003,0.);
    vec3 nrm=normalize(vec3(map(p+ne.xyy)-map(p-ne.xyy), map(p+ne.yxy)-map(p-ne.yxy), map(p+ne.yyx)-map(p-ne.yyx)));
    float softLit=smoothstep(-.45, .55, dot(nrm, normalize(vec3(.2, .85, .55))));
    col=mix(SNSH, SNOW, softLit);
    eyeC=COCO; pupC=COCO; mouthC=vec3(.62,.34,.32);

    vec3 hm=vec3(abs(h.x),h.yz);
    vec3 qe=hm-vec3(.235,.245+uEar*.03,-.03);
    vec3 re=vec3(qe.x*.86+qe.y*.51, -qe.x*.51+qe.y*.86, qe.z);
    float earIn=smoothstep(.008,-.008,ell(re-vec3(0.,-.01,.030), vec3(.108,.138,.055)))*step(-.01,h.z);
    col=mix(col, PINK, earIn*.94);

    float tipP=smoothstep(.28,.06,length(p-uTail[18]));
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
  } else if(uSkin>1.5){
    vec2 ne=vec2(.003,0.);
    vec3 nrm=normalize(vec3(map(p+ne.xyy)-map(p-ne.xyy), map(p+ne.yxy)-map(p-ne.yxy), map(p+ne.yyx)-map(p-ne.yyx)));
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
    float tipD=dTip - (.20 + fur);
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
  } else if(uSkin>.5){
    col=ORG; eyeC=OEYE; pupC=vec3(.12,.09,.07); mouthC=vec3(.45,.20,.10);
    float backStripe=smoothstep(.48,.62,sin(p.z*19.)*step(.36,p.y)*step(.08,hd));
    float headStripe=smoothstep(.58,.72,cos(abs(h.x)*26.)*step(.18,h.y)*step(-.15,h.z));
    float earIn=smoothstep(.008,-.008,length(vec2(abs(h.x)-.24,h.y-.27)*vec2(1.4,1.))-.09)*step(.02,h.z);
    // bụng kem gọn ở giữa thân, giữ trọn 4 chân màu cam (không lem trắng ra 2 chân trước)
    float bellyD=max(length(vec2(p.x/.145, (p.y-(uC.y-.16))/.26))-1., max(.06-hd, -.06-p.z));
    float belly=smoothstep(.010,-.010,bellyD);
    float muzzle=smoothstep(.008,-.008,length(vec2(h.x*.85,h.y+.15))-.18)*step(.12,h.z);
    col=mix(col,STR,max(backStripe,headStripe)*.85);
    col=mix(col,CRM,max(belly,muzzle));
    col=mix(col,vec3(.96,.68,.64),earIn*.7);
  }
  if(h.z>.05 && hd<.02 && (uSkin<1.5 || uSkin>2.5 || (hatD(h)>.02 && whiskD(h)>.016)) && (uSkin<2.5 || (scarfD(p)>.020 && fWhiskD(h)>.014))){
    vec2 f=vec2(abs(h.x),h.y), e=vec2(f.x-.185, h.y+.005);
    float g=uGrump, w=.008;
    if(uEye<.5 && uSkin>2.5){
      vec2 se=vec2(f.x-.120, h.y+.008);
      float lid=mix(.088, -.085, uBlink);
      float eye=max(length(se*vec2(1.06,.92))-.074, se.y-lid);
      float hi1=length(se-vec2(-.022,.025))-.023;
      float hi2=length(se-vec2(.020,-.022))-.011;
      vec3 ec=mix(COCO, vec3(1.), smoothstep(.006,-.004,min(hi1,hi2)));
      col=mix(col, ec, smoothstep(w,-w,eye));
    } else if(uEye<.5 && uSkin>1.5){
      // mắt híp xếch lên kiểu meme Chinese Tom (1 nét cong vút lên phía đuôi mắt, không mí rũ buồn)
      vec2 te=vec2(f.x-.152, h.y-.042);
      float curve=0.52*te.x - 3.6*te.x*te.x + 0.014;
      float thick=mix(.017, .009, clamp(abs(te.x)/.088, 0., 1.));
      float squint=max(abs(te.y - curve) - thick, abs(te.x)-.088);
      col=mix(col,pupC,smoothstep(w,-w,squint));
    } else if(uEye<.5){
      float lid=mix(mix(.10,.012,g)+.50*g*e.x, -.10, uBlink);
      float low=-mix(.10,.058,g)+1.5*g*e.x*e.x;
      float eye=max(length(e*vec2(.88,1.))-.108, max(e.y-lid, low-e.y));
      vec3 iris=mix(eyeC,pupC,smoothstep(1.12,.88,length((e-vec2(-.012,-.018))/vec2(.026,.085))));
      col=mix(col,iris,smoothstep(w,-w,eye));
    } else {
      float s;
      if(uEye<1.5) s=max(abs(e.y+.02-2.6*e.x*e.x)-.014, abs(e.x)-.088);
      else if(uEye<2.5) s=max(abs(e.y+.0+3.4*e.x*e.x)-.016, abs(e.x)-.088);
      else s=min(seg(e,vec2(-.065,-.065),vec2(.065,.065)),seg(e,vec2(-.065,.065),vec2(.065,-.065)))-.017;
      col=mix(col,uSkin>.5?pupC:eyeC,smoothstep(w,-w,s));
    }
    float blushAmt = uSkin > 2.5 ? max(.58, uBlush*.9) : uBlush*.8;
    col=mix(col,vec3(.96,.58,.60),blushAmt*smoothstep(.014,-.014,length((f-vec2(.25,-.095))/vec2(1.5,1.))-.042));
    float my=-.150-mix(-.02,.045,g)*smoothstep(0.,.09,f.x);
    float line=max(abs(h.y-my)-.0085, f.x-.085);
    vec2 m=vec2(h.x,h.y+.185)/vec2(.085,.012+.085*uOpen);
    float open=(length(m)-1.)*.05;
    vec3 maw=mix(vec3(.80,.25,.30),vec3(.96,.55,.58),smoothstep(.1,-.1,length(vec2(m.x,m.y+.75))-.75));
    col=mix(col,mouthC,smoothstep(.006,-.005,line)*step(uOpen,.05));
    col=mix(col,maw,smoothstep(w,-w,open)*step(.05,uOpen));
  }
  fragColor=vec4(col, clamp(.1+.9*(t-2.2)/3.4,.1,1.));
}"#;

/// Lượt 2: kẻ nét độ sâu + viền trắng sticker 16 hướng + bóng đổ mặt đất + lật trục Y cho DIB/ColorImage.
const FS_POST: &str = r#"#version 330 core
uniform sampler2D uImg;
uniform float uS, uR, uRim, uSkin;
uniform vec2 uShPos, uShRad;
out vec4 fragColor;

void main(){
  // lật Y để hàng 0 của glReadPixels khớp đỉnh ảnh (top-down), đỡ phải lật bằng CPU
  vec2 px = vec2(gl_FragCoord.x, uS - gl_FragCoord.y);
  vec2 uv = px / uS;
  vec4 c = texture(uImg, uv);
  vec3 edgeCol = uSkin > 2.5 ? vec3(.31,.19,.16) : (uSkin > 1.5 ? vec3(.14,.15,.18) : (uSkin > .5 ? vec3(.55,.25,.10) : vec3(.045,.045,.052)));
  vec3 lineCol = uSkin > 2.5 ? vec3(.38,.24,.20) : (uSkin > 1.5 ? vec3(.18,.19,.22) : (uSkin > .5 ? vec3(.58,.26,.11) : vec3(.30,.30,.34)));
  if(c.a >= .05){
    float e = 0.;
    for(int i=0;i<8;i++){
      float k = float(i) * .3927; vec2 o = vec2(cos(k), sin(k)) * uR;
      float a = texture(uImg, (px + o) / uS).a, b = texture(uImg, (px - o) / uS).a;
      if(a > .05 && b > .05) e = max(e, a + b - 2. * c.a);
    }
    // Khử răng cưa mượt ngay sát mép trong thân model bằng cách kiểm tra 4 hướng lân cận
    float outMin = 24.0;
    for(int i=0;i<4;i++){
      float k = float(i) * 1.5708;
      vec4 nb = texture(uImg, (px + vec2(cos(k), sin(k))) / uS);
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
  // Khoảng cách liên tục theo pixel (analytic SDF distance) -> viền trắng sticker & nét viền ngoài siêu mịn, 0% răng cưa!
  float distPx = c.g * 24.0;
  float rim = smoothstep(uRim + 0.85, uRim - 0.85, distPx);
  // bóng đổ mặt đất dưới viền sticker
  vec2 dsh = (vec2(gl_FragCoord.x, gl_FragCoord.y) - uShPos) / max(uShRad, vec2(1.0));
  float sha = 0.14 * smoothstep(1.06, 0.88, length(dsh));
  vec4 outC = vec4(vec3(0.047, 0.055, 0.071) * sha, sha);
  // dán viền trắng sticker mịn lên bóng
  if(rim > 0.001){
    outC = vec4(vec3(rim) + outC.rgb * (1.0 - rim), rim + outC.a * (1.0 - rim));
  }
  // dán nét viền mảnh AA của thân model lên viền trắng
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

pub struct GpuRig {
    _wgl: Option<WglOwner>,
    gl: Arc<glow::Context>,
    vao: glow::VertexArray,
    prog_sdf: glow::Program,
    prog_post: glow::Program,
    fbo1: glow::Framebuffer,
    tex1: glow::Texture,
    fbo2: glow::Framebuffer,
    tex2: glow::Texture,
    size: i32,
    u_sdf: SdfLocs,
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
    last_yaw: f32,
    last_lift: f32,
    last_t: std::time::Instant,
}

struct SdfLocs {
    res: Option<glow::UniformLocation>, ro: Option<glow::UniformLocation>, rx: Option<glow::UniformLocation>,
    up: Option<glow::UniformLocation>, rd: Option<glow::UniformLocation>, grump: Option<glow::UniformLocation>,
    blink: Option<glow::UniformLocation>, ear: Option<glow::UniformLocation>, eye: Option<glow::UniformLocation>,
    open: Option<glow::UniformLocation>, blush: Option<glow::UniformLocation>, skin: Option<glow::UniformLocation>,
    p: Option<glow::UniformLocation>, mid: Option<glow::UniformLocation>, c: Option<glow::UniformLocation>, h: Option<glow::UniformLocation>,
    r: Option<glow::UniformLocation>, rl: Option<glow::UniformLocation>, leg: Option<glow::UniformLocation>,
    tail: Option<glow::UniformLocation>, hr: Option<glow::UniformLocation>, scarf: Option<glow::UniformLocation>,
}
struct PostLocs {
    img: Option<glow::UniformLocation>, s: Option<glow::UniformLocation>, r: Option<glow::UniformLocation>,
    rim: Option<glow::UniformLocation>, skin: Option<glow::UniformLocation>,
    sh_pos: Option<glow::UniformLocation>, sh_rad: Option<glow::UniformLocation>,
}

unsafe fn compile_prog(gl: &glow::Context, fs: &str) -> Option<glow::Program> {
    let p = gl.create_program().ok()?;
    let vs = gl.create_shader(glow::VERTEX_SHADER).ok()?;
    let f = gl.create_shader(glow::FRAGMENT_SHADER).ok()?;
    gl.shader_source(vs, VS_FULL); gl.compile_shader(vs);
    gl.shader_source(f, fs); gl.compile_shader(f);
    if !gl.get_shader_compile_status(vs) || !gl.get_shader_compile_status(f) {
        gl.delete_shader(vs); gl.delete_shader(f); gl.delete_program(p); return None;
    }
    gl.attach_shader(p, vs); gl.attach_shader(p, f); gl.link_program(p);
    gl.delete_shader(vs); gl.delete_shader(f);
    if !gl.get_program_link_status(p) { gl.delete_program(p); return None; }
    Some(p)
}

impl GpuRig {
    pub fn new_wgl() -> Option<Self> {
        let (wgl, gl) = unsafe { WglOwner::new()? };
        let mut r = Self::from_glow(gl)?;
        r._wgl = Some(wgl);
        Some(r)
    }

    pub fn from_glow(gl: Arc<glow::Context>) -> Option<Self> {
        unsafe {
            let vao = gl.create_vertex_array().ok()?;
            let prog_sdf = compile_prog(&gl, FS_SDF)?;
            let prog_post = compile_prog(&gl, FS_POST)?;
            let (fbo1, tex1) = (gl.create_framebuffer().ok()?, gl.create_texture().ok()?);
            let (fbo2, tex2) = (gl.create_framebuffer().ok()?, gl.create_texture().ok()?);
            let u = |p, n| gl.get_uniform_location(p, n);
            let u_sdf = SdfLocs {
                res: u(prog_sdf, "uRes"), ro: u(prog_sdf, "uRo"), rx: u(prog_sdf, "uRx"), up: u(prog_sdf, "uUp"),
                rd: u(prog_sdf, "uRd"), grump: u(prog_sdf, "uGrump"), blink: u(prog_sdf, "uBlink"), ear: u(prog_sdf, "uEar"),
                eye: u(prog_sdf, "uEye"), open: u(prog_sdf, "uOpen"), blush: u(prog_sdf, "uBlush"), skin: u(prog_sdf, "uSkin"),
                p: u(prog_sdf, "uP"), mid: u(prog_sdf, "uMid"), c: u(prog_sdf, "uC"), h: u(prog_sdf, "uH"), r: u(prog_sdf, "uR"),
                rl: u(prog_sdf, "uRL"), leg: u(prog_sdf, "uLeg"), tail: u(prog_sdf, "uTail"), hr: u(prog_sdf, "uHR"),
                scarf: u(prog_sdf, "uScarf"),
            };
            let u_post = PostLocs {
                img: u(prog_post, "uImg"), s: u(prog_post, "uS"), r: u(prog_post, "uR"),
                rim: u(prog_post, "uRim"), skin: u(prog_post, "uSkin"),
                sh_pos: u(prog_post, "uShPos"), sh_rad: u(prog_post, "uShRad"),
            };
            Some(GpuRig {
                _wgl: None, gl, vao, prog_sdf, prog_post, fbo1, tex1, fbo2, tex2, size: 0, u_sdf, u_post,
                scarf_pos: [0.0; 3], scarf_vel: [0.0; 3],
                speed_norm: 0.0, turn_rate: 0.0,
                bank_pos: 0.0, bank_vel: 0.0, bend_pos: 0.0, bend_vel: 0.0,
                squash_pos: 0.0, squash_vel: 0.0, ear_pos: 0.0, ear_vel: 0.0,
                tail_sway_pos: [0.0; 2], tail_sway_vel: [0.0; 2],
                last_yaw: 0.0, last_lift: 0.0, last_t: std::time::Instant::now(),
            })
        }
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
    }

    /// Kiểm tra ngữ cảnh OpenGL còn sống (không bị mất sau khi máy ngủ hoặc driver GPU khởi động lại).
    pub fn ensure_current(&self) -> bool {
        if let Some(w) = &self._wgl {
            if unsafe { wglMakeCurrent(w.dc, w.rc) }.is_err() { return false; }
        }
        unsafe { self.gl.get_error() != 0x0507 } // GL_CONTEXT_LOST
    }

    /// Cập nhật vận tốc di chuyển (0..1.5) & tốc độ xoay (rad/s) để kích hoạt vật lý lò xo liquid.
    pub fn set_motion(&mut self, speed_norm: f32, turn_rate: f32) {
        self.speed_norm = speed_norm.clamp(0.0, 1.5);
        self.turn_rate = turn_rate.clamp(-12.0, 12.0);
    }

    /// Trả về true khi các lò xo thân/đuôi/tai vẫn đang dao động tắt dần (cần giữ FPS cao cho tới khi êm hẳn).
    pub fn is_settling(&self) -> bool {
        self.bank_vel.abs() > 0.015 || self.bank_pos.abs() > 0.004
            || self.bend_vel.abs() > 0.015 || self.bend_pos.abs() > 0.004
            || self.squash_vel.abs() > 0.015 || self.squash_pos.abs() > 0.004
            || self.ear_vel.abs() > 0.02 || self.ear_pos.abs() > 0.005
            || self.tail_sway_vel[0].abs() > 0.02 || self.tail_sway_pos[0].abs() > 0.005
            || self.tail_sway_vel[1].abs() > 0.02 || self.tail_sway_pos[1].abs() > 0.005
    }

    /// Dựng 1 khung hình vào bộ đệm `out` (BGRA premultiplied nếu `bgra == true`, ngược lại RGBA).
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, pose: &Pose3D, yaw: f32, skin: f32, fx: &str, t: f32, out: &mut [u32], n: usize, bgra: bool) {
        let mut p = *pose;
        let dt_s = self.last_t.elapsed().as_secs_f32().clamp(0.001, 0.05);
        self.last_t = std::time::Instant::now();
        let dyaw = (yaw - self.last_yaw + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        let dlift_rate = ((p.lift - self.last_lift) / dt_s).clamp(-6.0, 6.0);
        let omega = if self.turn_rate.abs() > 0.02 { self.turn_rate } else { (dyaw / dt_s).clamp(-10.0, 10.0) };

        // Hệ vật lý lò xo giảm chấn bậc 2 (liquid secondary motion) dùng chung cho cả 4 model 3D
        let step_spring = |pos: &mut f32, vel: &mut f32, target: f32, stiff: f32, damp: f32, lim: f32| {
            let acc = (target - *pos) * stiff - *vel * damp;
            *vel += acc * dt_s;
            *pos = (*pos + *vel * dt_s).clamp(-lim, lim);
            if (*pos - target).abs() < 0.0008 && vel.abs() < 0.003 { *pos = target; *vel = 0.0; }
        };
        let spd = self.speed_norm;
        // 1. Nghiêng thân vào cua (corner banking)
        step_spring(&mut self.bank_pos, &mut self.bank_vel, (-omega * (0.029 + 0.031 * spd)).clamp(-0.31, 0.31), 118.0, 11.8, 0.36);
        if p.rz.abs() < 0.35 { p.rz += self.bank_pos; }

        // 2. Uốn sống lưng hình chữ C / chữ S mềm dẻo theo chiều quay đầu & cua gấp (3-joint liquid spine)
        // Quy ước trục: omega > 0 là quay sang +X -> đầu (h) & ngực (c) xoay mạnh vào trong cua (+X),
        // giữa lưng (mid) vồng cong mềm ra ngoài (-X), mông (p) đón vòng cung còn đuôi quất trễ ngược lại (-X)!
        let ferret = skin > 2.5;
        let flex = if ferret { 1.80 } else { 1.15 };
        let bend_lim = if ferret { 0.36 } else { 0.24 };
        let bend_t = (omega * (0.040 + 0.026 * spd) * flex).clamp(-bend_lim, bend_lim);
        step_spring(&mut self.bend_pos, &mut self.bend_vel, bend_t, 125.0, 11.5, bend_lim * 1.12);
        // 3. Co giãn thân giữ thể tích theo vận tốc & lực nảy (squash & stretch)
        let sq_t = (spd * 0.085 + dlift_rate * 0.024).clamp(-0.10, 0.145);
        step_spring(&mut self.squash_pos, &mut self.squash_vel, sq_t, 145.0, 12.8, 0.16);
        p.c[2] += self.squash_pos * 0.64;
        p.p[2] -= self.squash_pos * 0.52;
        p.h[2] += self.squash_pos * 0.52;
        let r_mul = (1.0 - self.squash_pos * 0.36).clamp(0.89, 1.09);
        p.r[0] *= r_mul;
        p.r[1] *= r_mul;

        let b = self.bend_pos;
        let dc_x = b * if ferret { 0.62 } else { 0.38 };
        let dp_x = b * if ferret { 0.30 } else { 0.16 };
        let dh_x = b * if ferret { 1.18 } else { 0.62 };
        p.c[0] += dc_x;
        p.c[2] -= b.abs() * if ferret { 0.22 } else { 0.10 };
        p.p[0] += dp_x;
        p.p[2] += b.abs() * if ferret { 0.16 } else { 0.06 };
        p.h[0] += dh_x;
        p.h[2] -= b.abs() * if ferret { 0.34 } else { 0.14 };
        // Gắn khớp hông & gốc đuôi dịch chuyển đồng bộ theo thân cong để chân/đuôi luôn liền mạch 100%
        for i in [0, 1] {
            p.legs[i][0][0] += dc_x;
            p.legs[i][1][0] += dc_x * 0.62;
        }
        for i in [2, 3] {
            p.legs[i][0][0] += dp_x;
            p.legs[i][1][0] += dp_x * 0.62;
        }
        for pt in &mut p.tail {
            pt[0] += dp_x;
        }
        let mid = [
            (p.p[0] + p.c[0]) * 0.5 - b * if ferret { 0.88 } else { 0.62 },
            (p.p[1] + p.c[1]) * 0.5 + (spd * 0.032 + p.lift * 0.095 + b.abs() * if ferret { 0.08 } else { 0.03 }).clamp(0.0, 0.09),
            (p.p[2] + p.c[2]) * 0.5,
        ];

        // 4. Độ nảy tai lò xo (spring ears)
        let ear_t = (spd * 0.21 - dlift_rate * 0.058).clamp(-0.31, 0.36);
        step_spring(&mut self.ear_pos, &mut self.ear_vel, ear_t, 160.0, 10.6, 0.40);
        p.ear = (p.ear + self.ear_pos).clamp(-0.65, 1.25);

        // 5. Đuôi quất trễ quán tính (tail whip & inertial follow-through)
        let tx_t = (-omega * (0.062 + 0.036 * spd)).clamp(-0.44, 0.44);
        let ty_t = (-dlift_rate * 0.036 - spd * 0.055).clamp(-0.26, 0.26);
        step_spring(&mut self.tail_sway_pos[0], &mut self.tail_sway_vel[0], tx_t, 78.0, 7.8, 0.48);
        step_spring(&mut self.tail_sway_pos[1], &mut self.tail_sway_vel[1], ty_t, 85.0, 8.5, 0.30);
        for (i, pt) in p.tail.iter_mut().enumerate().skip(1) {
            let w = (i as f32 / 6.0).powf(1.45);
            pt[0] += self.tail_sway_pos[0] * w;
            pt[1] += self.tail_sway_pos[1] * w;
        }

        if yaw.cos() > -0.1 && p.ry.abs() < 0.001 { p.hy -= 0.42 * yaw.sin(); }
        let pl = Placement::new(&p, yaw);
        let scale = n as f32 / F;
        let (ct, st) = (TILT.cos(), TILT.sin());
        let yc = (AY - F / 2.0) / PX / ct;
        let grump_base = if skin > 1.5 { 0.20 } else if skin > 0.5 { 0.12 } else { 0.35 };

        let sh_pl = Placement::new(&Pose3D { rx: 0.0, rz: 0.0, lift: 0.0, ..p }, yaw);
        let sh_pos = sh_pl.px([0.0, 0.0, (p.p[2] + p.c[2]) * 0.5 + 0.06], scale);
        let sh_rad = [50.0 * p.shadow * scale, 20.0 * p.shadow * scale];

        let mut legs = [0.0f32; 24];
        for i in 0..4 {
            legs[i * 6..i * 6 + 3].copy_from_slice(&p.legs[i][0]);
            legs[i * 6 + 3..i * 6 + 6].copy_from_slice(&p.legs[i][1]);
        }
        let tail = rig::tail_pts(&p.tail);
        let hr_m = rig::trans3(rig::mul3(rig::ry_m(p.hy), rig::mul3(rig::rx_m(p.hp), rig::rz_m(p.hr))));
        let hr: [f32; 9] = [hr_m[0][0], hr_m[0][1], hr_m[0][2], hr_m[1][0], hr_m[1][1], hr_m[1][2], hr_m[2][0], hr_m[2][1], hr_m[2][2]];

        // 6. Vật lý lò xo thực cho dải khăn len Slytherin của Draco Ferret (phản ứng theo tốc độ, góc quay, độ bật nhảy & gió nhẹ)
        if skin > 2.5 {
            let breeze = t * TAU;
            let target = [
                (-omega * 0.072).clamp(-0.44, 0.44) + 0.07 * (breeze * 1.5).sin(),
                (-dlift_rate * 0.058).clamp(-0.31, 0.36) + 0.052 * (breeze * 2.0).cos(),
                (-0.08 - omega.abs() * 0.04 - spd * 0.18 - p.lift * 0.30).clamp(-0.44, 0.06),
            ];
            let (stiff, damp) = (98.0f32, 8.8f32);
            for i in 0..3 {
                let acc = (target[i] - self.scarf_pos[i]) * stiff - self.scarf_vel[i] * damp;
                self.scarf_vel[i] += acc * dt_s;
                self.scarf_pos[i] = (self.scarf_pos[i] + self.scarf_vel[i] * dt_s).clamp(-0.48, 0.48);
            }
        }
        self.last_yaw = yaw;
        self.last_lift = p.lift;

        unsafe {
            self.ensure_size(n as i32);
            let gl = &self.gl;
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.vao));
            gl.viewport(0, 0, n as i32, n as i32);

            // Pass 1: SDF raymarch
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo1));
            gl.use_program(Some(self.prog_sdf));
            gl.uniform_2_f32(self.u_sdf.res.as_ref(), n as f32, n as f32);
            let ro = pl.inv([0.0, yc + st * 4.0, ct * 4.0]);
            let rd = pl.dir([0.0, -st, -ct]);
            let rx = pl.dir([1.0, 0.0, 0.0]);
            let up = pl.dir([0.0, ct, -st]);
            gl.uniform_3_f32_slice(self.u_sdf.ro.as_ref(), &ro);
            gl.uniform_3_f32_slice(self.u_sdf.rd.as_ref(), &rd);
            gl.uniform_3_f32_slice(self.u_sdf.rx.as_ref(), &rx);
            gl.uniform_3_f32_slice(self.u_sdf.up.as_ref(), &up);
            gl.uniform_1_f32(self.u_sdf.grump.as_ref(), p.grump * grump_base / 0.85);
            gl.uniform_1_f32(self.u_sdf.blink.as_ref(), p.blink);
            gl.uniform_1_f32(self.u_sdf.ear.as_ref(), p.ear);
            gl.uniform_1_f32(self.u_sdf.eye.as_ref(), p.eye);
            gl.uniform_1_f32(self.u_sdf.open.as_ref(), p.open);
            gl.uniform_1_f32(self.u_sdf.blush.as_ref(), p.blush);
            gl.uniform_1_f32(self.u_sdf.skin.as_ref(), skin);
            gl.uniform_3_f32_slice(self.u_sdf.p.as_ref(), &p.p);
            gl.uniform_3_f32_slice(self.u_sdf.mid.as_ref(), &mid);
            gl.uniform_3_f32_slice(self.u_sdf.c.as_ref(), &p.c);
            gl.uniform_3_f32_slice(self.u_sdf.h.as_ref(), &p.h);
            gl.uniform_2_f32_slice(self.u_sdf.r.as_ref(), &p.r);
            gl.uniform_4_f32_slice(self.u_sdf.rl.as_ref(), &p.rl);
            gl.uniform_3_f32_slice(self.u_sdf.leg.as_ref(), &legs);
            gl.uniform_3_f32_slice(self.u_sdf.tail.as_ref(), &tail);
            gl.uniform_3_f32_slice(self.u_sdf.scarf.as_ref(), &self.scarf_pos);
            gl.uniform_matrix_3_f32_slice(self.u_sdf.hr.as_ref(), false, &hr);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            // Pass 2: nét độ sâu + viền trắng sticker + bóng đổ
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo2));
            gl.use_program(Some(self.prog_post));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.tex1));
            gl.uniform_1_i32(self.u_post.img.as_ref(), 0);
            gl.uniform_1_f32(self.u_post.s.as_ref(), n as f32);
            gl.uniform_1_f32(self.u_post.r.as_ref(), (n as f32 * 0.0065).max(1.0));
            gl.uniform_1_f32(self.u_post.rim.as_ref(), (6.0 * scale).max(1.8));
            gl.uniform_1_f32(self.u_post.skin.as_ref(), skin);
            gl.uniform_2_f32(self.u_post.sh_pos.as_ref(), sh_pos[0], sh_pos[1]);
            gl.uniform_2_f32(self.u_post.sh_rad.as_ref(), sh_rad[0], sh_rad[1]);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            let fmt = if bgra { glow::BGRA } else { glow::RGBA };
            let bytes = std::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<u8>(), n * n * 4);
            gl.read_pixels(0, 0, n as i32, n as i32, fmt, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(bytes)));
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.use_program(None);
            gl.bind_vertex_array(None);
        }

        if !fx.is_empty() {
            let behind = matches!(fx, "file" | "yarn" | "dust" | "impact" | "tap" | "bump" | "run" | "walk" | "idle" | "sit") && yaw.cos() < -0.1;
            let mut paint = Painter { px: out, n, scale, bgra, behind };
            draw_fx(&mut paint, fx, t, &pl, &p, skin);
        }
    }
}

impl Drop for GpuRig {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_framebuffer(self.fbo1);
            self.gl.delete_framebuffer(self.fbo2);
            self.gl.delete_texture(self.tex1);
            self.gl.delete_texture(self.tex2);
            self.gl.delete_program(self.prog_sdf);
            self.gl.delete_program(self.prog_post);
            self.gl.delete_vertex_array(self.vao);
        }
    }
}

// ---- Vẽ hiệu ứng 2D comic AA trực tiếp lên buffer (không cần cấp phát bộ nhớ) ----
struct Painter<'a> { px: &'a mut [u32], n: usize, scale: f32, bgra: bool, behind: bool }

impl<'a> Painter<'a> {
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
        // dải lụa đỏ-vàng phấp phới theo nhịp lăn phía sau cầu tú
        let wave = (rot * 2.0).sin() * 4.5 * s;
        self.line(cx + r * 0.55, cy + r * 0.35, cx + r * 1.65, cy + r * 0.55 + wave, (3.6 * s).max(1.4), red);
        self.line(cx + r * 0.55, cy + r * 0.15, cx + r * 1.50, cy + r * 0.25 - wave * 0.7, (2.2 * s).max(1.0), gld);
        // cầu tú đỏ lăn tròn 360° với 3 dải băng vàng xoay đều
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
        // 2 cánh trắng vẫy nhịp nhanh của trái Golden Snitch
        for side in [-1.0f32, 1.0] {
            let wx = cx + side * r * 1.45;
            let wy = cy - r * 0.25 + flap * side * 0.35;
            self.line(cx + side * r * 0.55, cy, wx, wy, (7.5 * s).max(2.6), ink);
            self.line(cx + side * r * 0.55, cy, wx, wy, (5.2 * s).max(1.8), [255, 254, 248]);
        }
        // quả cầu vàng lấp lánh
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

    fn sleep_bubble(&mut self, cx: f32, cy: f32, r: f32) {
        if r < 1.5 { return; }
        let s = self.scale;
        self.circle(cx, cy, r + 1.6 * s, [255, 255, 255], 0.85);
        self.circle(cx, cy, r, [164, 218, 252], 0.55);
        self.circle(cx - r * 0.32, cy - r * 0.30, (r * 0.26).max(1.0), [255, 255, 255], 0.95);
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
        // nền trắng bo tròn + viền mực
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
        // đuôi bong bóng
        self.line(cx - 3.5 * s, by + bh - 1.0, cx - 1.0 * s, by + bh + 8.5 * s, (4.2 * s).max(1.5), [12, 12, 14]);
        self.line(cx + 4.5 * s, by + bh - 1.0, cx - 1.0 * s, by + bh + 8.5 * s, (4.2 * s).max(1.5), [12, 12, 14]);
        // chữ nét đậm vector phóng to rõ nét
        let start_x = cx - (len as f32 - 1.0) * cw * 0.5;
        let lw = (if len > 9 { 3.0 } else { 3.5 } * s).max(1.4);
        for (i, ch) in text.chars().enumerate() {
            let x = start_x + i as f32 * cw;
            let (l, r, t, m, b) = (x - ch_hw, x + ch_hw, by - ch_hh, by, by + ch_hh);
            match ch {
                'A' => { self.line(l, b, x, t, lw, ink); self.line(x, t, r, b, lw, ink); self.line(l + ch_hw * 0.45, m + 1.2 * s, r - ch_hw * 0.45, m + 1.2 * s, lw, ink); }
                'C' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                'D' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r - s, t, lw, ink); self.line(r - s, t, r, m, lw, ink); self.line(r, m, r - s, b, lw, ink); self.line(r - s, b, l, b, lw, ink); }
                'E' | 'È' => {
                    self.line(l, t, l, b, lw, ink); self.line(l, t, r, t, lw, ink); self.line(l, m, r - s, m, lw, ink); self.line(l, b, r, b, lw, ink);
                    if ch == 'È' { self.line(x - 2.0 * s, t - 4.0 * s, x + 2.0 * s, t - 1.5 * s, lw * 0.85, ink); }
                }
                'G' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); self.line(r, b, r, m, lw, ink); self.line(x, m, r, m, lw, ink); }
                'H' => { self.line(l, t, l, b, lw, ink); self.line(r, t, r, b, lw, ink); self.line(l, m, r, m, lw, ink); }
                'I' => { self.line(x, t, x, b, lw, ink); self.line(l + s * 0.8, t, r - s * 0.8, t, lw, ink); self.line(l + s * 0.8, b, r - s * 0.8, b, lw, ink); }
                'K' => { self.line(l, t, l, b, lw, ink); self.line(r, t, l, m, lw, ink); self.line(l, m, r, b, lw, ink); }
                'M' => { self.line(l, b, l, t, lw, ink); self.line(l, t, x, m, lw, ink); self.line(x, m, r, t, lw, ink); self.line(r, t, r, b, lw, ink); }
                'N' => { self.line(l, b, l, t, lw, ink); self.line(l, t, r, b, lw, ink); self.line(r, b, r, t, lw, ink); }
                'O' => { self.line(l, t, r, t, lw, ink); self.line(r, t, r, b, lw, ink); self.line(r, b, l, b, lw, ink); self.line(l, b, l, t, lw, ink); }
                'P' => { self.line(l, b, l, t, lw, ink); self.line(l, t, r, t, lw, ink); self.line(r, t, r, m, lw, ink); self.line(r, m, l, m, lw, ink); }
                'W' => { self.line(l, t, l + s, b, lw, ink); self.line(l + s, b, x, m, lw, ink); self.line(x, m, r - s, b, lw, ink); self.line(r - s, b, r, t, lw, ink); }
                'Ứ' => {
                    self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); self.line(r, b, r, t, lw, ink);
                    self.line(r, t, r + 2.0 * s, t - 1.5 * s, lw * 0.8, ink);
                    self.line(x - 1.5 * s, t - 1.5 * s, x + 2.0 * s, t - 4.0 * s, lw * 0.85, ink);
                }
                '9' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, m, lw, ink); self.line(l, m, r, m, lw, ink); self.line(r, t, r, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                '-' => { self.line(l, m, r, m, lw, ink); }
                '!' => { self.line(x, t, x, b - 4.0 * s, lw, ink); self.circle(x, b, lw * 0.65, ink, 1.0); }
                _ => {}
            }
        }
    }
}

fn sm(a: f32, b: f32, x: f32) -> f32 { let x = ((x - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

fn draw_fx(p: &mut Painter<'_>, fx: &str, t: f32, pl: &Placement, pose: &Pose3D, skin: f32) {
    let s = p.scale;
    let tom = skin > 1.5 && skin < 2.5;
    let draco = skin > 2.5;
    match fx {
        "tap" => {
            let k = sm(0.44, 0.66, t); if k <= 0.0 || t > 0.78 { return; }
            let [x, y] = pl.px([0.0, 0.02, rig::CONTACT_Z], s);
            let w = (3.6 * (1.0 - k) + 1.2) * s;
            let (out_c, in_c) = if draco { ([76, 148, 56], [246, 208, 78]) } else if tom { ([215, 36, 36], [255, 212, 64]) } else { ([255, 255, 255], [12, 12, 14]) };
            for a in [-0.95f32, 0.0, 0.95] {
                let (x0, y0) = (x + a.sin() * (15.0 + 10.0 * k) * s, y + (a.cos() * (7.0 + 6.0 * k) + 4.0) * s);
                let (x1, y1) = (x + a.sin() * (24.0 + 16.0 * k) * s, y + (a.cos() * (12.0 + 10.0 * k) + 8.0) * s);
                p.line(x0, y0, x1, y1, w + 3.0 * s, out_c);
                p.line(x0, y0, x1, y1, w.max(1.2), in_c);
            }
        }
        "impact" => {
            let k = sm(0.52, 0.72, t); if k <= 0.0 || t > 0.82 { return; }
            let [x, y] = pl.px([0.0, 0.02, rig::CONTACT_Z], s);
            let w = (4.0 * (1.0 - k) + 1.2) * s;
            let (out_c, in_c) = if draco { ([76, 148, 56], [246, 208, 78]) } else if tom { ([215, 36, 36], [255, 212, 64]) } else { ([255, 255, 255], [12, 12, 14]) };
            for a in [-1.15f32, -0.55, 0.55, 1.15] {
                let (x0, y0) = (x + a.sin() * (26.0 + 14.0 * k) * s, y - a.cos() * (14.0 + 10.0 * k) * s);
                let (x1, y1) = (x + a.sin() * (36.0 + 24.0 * k) * s, y - a.cos() * (22.0 + 18.0 * k) * s);
                p.line(x0, y0, x1, y1, w + 3.0 * s, out_c);
                p.line(x0, y0, x1, y1, w.max(1.2), in_c);
            }
        }
        "yarn" => {
            let [x, y] = pl.px([0.0, 0.24, if draco { 0.64 } else { 0.56 }], s);
            let r = 17.5 * s;
            let a = t * TAU;
            if draco {
                p.snitch(x, y, 12.5 * s, a);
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
            let [x, y] = pl.px([0.0, 0.28, if draco { 0.64 } else { 0.56 }], s);
            let (hw, hh) = (15.5 * s, 19.5 * s);
            let bw = (3.0 * s).max(1.2);
            let paper = if draco { [252, 245, 228] } else { [255, 255, 255] };
            let ink = if draco { [78, 48, 40] } else { [12, 12, 14] };
            let (x0, x1) = ((x - hw - 3.0 * s) as i32, (x + hw + 3.0 * s) as i32);
            let (y0, y1) = ((y - hh - 3.0 * s) as i32, (y + hh + 3.0 * s) as i32);
            for py in y0..=y1 {
                for px in x0..=x1 {
                    let (rx, ry) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                    if rx.abs() <= hw && ry.abs() <= hh && !(rx > hw - 8.5 * s && ry < -hh + 8.5 * s && (rx - (hw - 8.5 * s)) + (-ry - (hh - 8.5 * s)) > 8.5 * s) {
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
                // Dấu sáp đỏ Hogwarts trên lá thư!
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
            let [x, y] = pl.px([0.0, 1.92, 0.30], s);
            if draco {
                p.clover(x, y, 14.0 * s, t * TAU * 2.0, [130, 200, 80]);
            } else if tom {
                p.yinyang(x, y, 16.0 * s, t * TAU * 2.0);
            } else {
                for i in 0..8 {
                    let k = ((t * 2.0 - i as f32 / 8.0) % 1.0 + 1.0) % 1.0;
                    let a = i as f32 / 8.0 * TAU;
                    let c = (12.0 + 178.0 * k) as u8;
                    p.circle(x + a.sin() * 14.0 * s, y - a.cos() * 14.0 * s, (4.0 * s).max(1.5), [c, c, c.saturating_add(2)], 1.0);
                }
            }
            let [ax, ay] = pl.px([0.46, 1.62, 0.30], s);
            p.anger(ax, ay, 0.5 + 0.5 * sm(0.0, 0.5, ((t * 2.0) % 1.0 - 0.5).abs()));
        }
        "idle" | "sit" => {
            if !draco { return; }
            // Cỏ 3 lá xanh nhẹ nhàng bay quanh Draco Ferret (giống hệt ảnh gốc)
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
            if !draco { return; }
            let k = (t * 1.0) % 1.0;
            let vis = sm(0.05, 0.25, k) * (1.0 - sm(0.72, 0.98, k));
            if vis > 0.08 {
                let [x, y] = pl.px([-0.46, 0.64 + k * 0.24, -0.35], s);
                p.clover(x, y, 6.8 * vis * s, t * TAU * 1.5, [136, 208, 82]);
            }
        }
        "run" => {
            // Vệt gió tốc độ comic phía sau thân + cỏ 3 lá & sao phép thuật bay tung tóe cho Draco!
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
            if draco {
                let [sx, sy] = pl.px([0.36 * (t * TAU).sin(), 0.92, -0.35], s);
                p.clover(sx, sy, 7.2 * s, t * TAU * 2.0, [130, 206, 86]);
                let [gx, gy] = pl.px([-0.34, 0.72, -0.60], s);
                p.spark4(gx, gy, 8.0 * s, t * TAU, [246, 206, 72]);
            }
        }
        "hop" => {
            // Vòng cung bật nhảy + sao phép thuật Malfoy Bounce!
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
            // Vệt xoáy tròn bọc quanh thân khi lăn barrel-roll
            let [x, y] = pl.px([0.0, 0.42, 0.0], s);
            let a = t * TAU * 2.0;
            let col = if draco { [112, 196, 78] } else { [243, 198, 75] };
            p.arc(x, y, 44.0 * s, 32.0 * s, a, a + 1.45, (2.8 * s).max(1.1), col);
            p.arc(x, y, 44.0 * s, 32.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 1.45, (2.8 * s).max(1.1), [255, 212, 76]);
        }
        "hold" => {
            // Giọt mồ hôi + dấu ! tập trung rình mồi
            let [x, y] = pl.px([0.46, 0.98, 0.30], s);
            let bob = (t * TAU * 2.0).sin() * 3.5 * s;
            p.sweat(x, y + bob, 6.2 * s);
            let [ex, ey] = pl.px([-0.42, 1.05, 0.32], s);
            let w = (3.4 * s).max(1.4);
            p.line(ex, ey - 10.0 * s, ex, ey + 1.0 * s, w + 2.2 * s, [255, 255, 255]);
            p.line(ex, ey - 10.0 * s, ex, ey + 1.0 * s, w, [235, 82, 78]);
            p.circle(ex, ey + 6.0 * s, w * 0.8, [255, 255, 255], 1.0);
            p.circle(ex, ey + 6.0 * s, w * 0.55, [235, 82, 78], 1.0);
        }
        "chase" => {
            // Vệt xoáy đuôi tròn + sao/cỏ 3 lá bay theo vòng xoay
            let [x, y] = pl.px([0.0, 0.46, 0.0], s);
            let a = t * TAU * 2.0;
            let col = if draco { [130, 206, 86] } else { [243, 198, 75] };
            p.arc(x, y, 52.0 * s, 26.0 * s, a, a + 1.8, (3.0 * s).max(1.2), col);
            let (sx, sy) = (x + (a + 1.9).cos() * 52.0 * s, y + (a + 1.9).sin() * 26.0 * s);
            if draco { p.clover(sx, sy, 7.5 * s, a, col); } else { p.spark4(sx, sy, 8.5 * s, a, col); }
        }
        "hand" => {
            // Ngôi sao phép thuật lấp lánh ngay bên bàn tay đang giơ lên
            let [x, y] = pl.px([0.38, 1.05, 0.46], s);
            let pulse = 0.80 + 0.25 * (t * TAU * 2.0).sin();
            p.spark4(x, y, 9.5 * pulse * s, t * TAU, if draco { [130, 206, 86] } else { [246, 206, 72] });
        }
        "wake" => {
            // Tia nắng & sao tỉnh giấc khi vươn vai dài
            let k = sm(0.20, 0.40, t) * (1.0 - sm(0.75, 0.96, t));
            if k > 0.05 {
                let [x, y] = pl.px([0.0, 0.96, 0.35], s);
                for (dx, dy) in [(-24.0f32, -10.0f32), (0.0, -20.0), (24.0, -10.0)] {
                    p.spark4(x + dx * s, y + dy * s, 8.0 * k * s, t * TAU, [246, 206, 72]);
                }
            }
        }
        "sleep" => {
            let [x, y] = pl.px([0.10, 0.92, 0.36], s);
            // Bong bóng ngủ phập phồng ngay mũi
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
            if draco {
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
            let [x, y] = pl.px([0.0, if tom || draco { 1.62 } else { 1.42 }, 0.30], s);
            if draco {
                p.bubble_col(x, y, "DOOK!!", k * (1.0 + 0.04 * (t * 90.0).sin()), [195, 42, 42]);
            } else if tom {
                p.bubble_col(x, y, "CAO NI MA!", k * (1.0 + 0.04 * (t * 90.0).sin()), [205, 32, 32]);
            } else {
                p.bubble(x, y, "KHÈÈÈ!", k * (1.0 + 0.04 * (t * 90.0).sin()));
            }
            let [ax, ay] = pl.px([0.52, 1.12, 0.30], s);
            p.anger(ax, ay, k);
        }
        "no" => {
            let k = 0.92 + 0.06 * (t * TAU * 2.0).sin();
            let [x, y] = pl.px([0.0, 1.70, 0.20], s);
            if draco {
                p.bubble_col(x, y, "NOPE!", k, [78, 48, 40]);
            } else if tom {
                p.bubble_col(x, y, "-999!", k, [215, 34, 34]);
            } else {
                p.bubble(x, y, "HỨ!", k);
            }
        }
        "purr" => {
            if !draco {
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
                    else if tom { p.note(x, y - k * 26.0 * s, hr * 1.15, if off < 0.2 { [225, 48, 48] } else { [245, 192, 52] }); }
                    else { p.heart(x, y - k * 24.0 * s, hr, if off < 0.2 { [239, 127, 134] } else { [243, 198, 75] }); }
                }
            }
        }
        "dizzy" => {
            if t > 0.95 { return; }
            // Chiếu vị trí đầu rồi dời thẳng LÊN TRÊN theo trục màn hình để vòng chóng mặt luôn nằm đúng trên đỉnh đầu kể cả khi nằm ngửa/nghiêng!
            let [hx, hy] = pl.px(pose.h, s);
            let x = hx.clamp(56.0 * s, (p.n as f32 - 56.0 * s).max(56.0 * s));
            let y = (hy - 48.0 * s).clamp(32.0 * s, (p.n as f32 - 48.0 * s).max(32.0 * s));
            let spin = t * TAU * 3.0;
            // Vòng quỹ đạo xoáy chóng mặt trên đầu + 2 xoắn ốc comic (@) hai bên thân + 3 ngôi sao/tia phép thuật bay vòng!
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
            // 2 xoắn ốc chóng mặt (@) xoay hai bên người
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
        }
        "bump" => {
            let k = sm(0.18, 0.28, t) * (1.0 - sm(0.68, 0.86, t));
            if k > 0.05 {
                let [x, y] = pl.px([0.06, 0.88, 0.58], s);
                // Tia va chạm comic + sao vàng xoay + xoáy choáng nhỏ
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
        _ => {}
    }
}

/// Vẽ hiệu ứng comic/phép thuật 2D quanh model người dùng tự import (PNG/GIF/ZIP) y chang model tích hợp.
pub fn draw_fx_custom(px: &mut [u32], n: usize, fx: &str, t: f32, yaw: f32, bgra: bool) {
    if fx.is_empty() || matches!(fx, "idle" | "walk" | "sit") { return; }
    let pose = rig::eval_clip(match fx { "dust" => "skid", "tap" => "left", "impact" => "double", "yarn" => "drag", _ => fx }, t);
    let pl = Placement::new(&pose, yaw);
    let scale = n as f32 / F;
    let behind = matches!(fx, "file" | "yarn" | "dust" | "impact" | "tap" | "bump" | "run") && yaw.cos() < -0.1;
    let mut paint = Painter { px, n, scale, bgra, behind };
    draw_fx(&mut paint, fx, t, &pl, &pose, 0.0);
}

/// Vẽ điểm ngắm (mũi tên tai mèo, sao lấp lánh, dấu chân hồng, chữ thập, vòng tâm, chấm tròn, hoặc ảnh tuỳ chỉnh) tại đúng điểm bấm (cx, cy).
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
            // Mũi tên tai mèo cute (#2): mũi nhọn đặt đúng 1px tại (cx, cy)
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
            // Sao 4 cánh lấp lánh ✦ (#3)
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
            // Dấu chân hồng (#4): ngón giữa trên cùng đặt đúng (cx, cy)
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
            // Tâm ngắm + mở (#5)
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
            // Vòng mảnh + kim tâm (#6)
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
        _ => {
            // Chấm tròn ("dot")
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
