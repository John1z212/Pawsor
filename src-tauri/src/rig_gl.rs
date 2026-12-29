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
uniform float uGrump, uBlink, uEar, uEye, uOpen, uBlush, uSkin, uMorph, uFan, uTime;
uniform vec3 uP, uMid, uC, uH, uLeg[8]; uniform vec2 uR; uniform vec4 uRL; uniform mat3 uHR;
uniform vec3 uTail[19], uScarf, uEyeL, uEyeR, uKOff[9];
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
float kitsuneHairD(vec3 h){
  // Tóc dài trắng-hồng uốn lượn mềm mại 2 đốt (không cứng thẳng như ống)
  vec3 m=vec3(abs(h.x), h.yz);
  float cap=ell(h-vec3(0.,.06,-.04), vec3(.38,.33,.36));
  float bangs=smin(ell(m-vec3(.13,.19,.24), vec3(.14,.09,.10)), ell(h-vec3(0.,.20,.26), vec3(.13,.08,.09)), .04);
  // Lọn tóc mái dài hai bên uốn cong mềm ôm lấy má rồi xòe nhẹ ra vai
  float s1=cone(m, vec3(.26,.09,.02), vec3(.35,-.18,.04), .125, .110);
  float s2=cone(m, vec3(.35,-.18,.04), vec3(.48,-.44,-.04), .110, .055);
  float sideL=smin(s1, s2, .05);
  float backH=cone(h, vec3(0.,.04,-.18), vec3(0.,-.44,-.28), .32, .27);
  return smin(smin(cap, bangs, .045), smin(sideL, backH, .06), .06);
}
vec2 sdBezier(vec3 pos, vec3 A, vec3 B, vec3 C){
  // Khoảng cách chính xác tới đường cong Bezier bậc 2 trong 3D (mượt C-vô-cực, tuyệt đối không bao giờ bị gập khúc!)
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
    vec2 uv = sign(x) * pow(abs(x), vec2(1.0 / 3.0));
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
float onePlume(vec3 p, vec3 A, vec3 B, vec3 C, float rSc){
  // 1 đuôi cáo cong suôn mượt 100% theo đường Bezier + độ phồng giọt nước liên tục từ gốc -> bụng -> chóp thon mềm
  vec2 res = sdBezier(p, A, B, C);
  float u = res.y;
  float r = rSc * (0.044 + 0.138 * pow(sin(u * 3.14159265), 0.78) * (1.0 - 0.18 * u));
  return (res.x - r) * 0.85;
}
float kitsuneTailsD(vec3 p){
  // 9 ĐUÔI HỒ LY CONG BEZIER SUÔN MƯỢT 100% + 9 LÒ XO VẬT LÝ ĐỘC LẬP (uKOff[0..8])
  float sp = mix(.28, 1.0, uFan);
  vec3 root = uTail[0];
  float tl = 9.;
  for(int k=-4; k<=4; k++){
    int idx = k + 4;
    float kf = float(k) / 4.0;
    float ak = abs(kf);
    float sgn = kf < 0. ? -1. : (kf > 0. ? 1. : 0.);
    vec3 dyn = uKOff[idx];
    float stream = clamp(-dyn.z * 1.4, 0.0, 0.55);
    float effSp = sp * (1.0 - stream * 0.48);

    // Nhịp sóng uốn mềm lệch pha riêng từng đuôi (điểm điều khiển giữa B và điểm chóp C lệch pha 1.35 rad)
    float ph = uTime * 2.6 + float(k) * 0.88;
    float wB = sin(ph) * 0.13 * sp;
    float wC = sin(ph - 1.35) * 0.22 * sp;
    float wyB = cos(ph) * 0.06 * sp;
    float wyC = cos(ph - 1.35) * 0.11 * sp;

    float baseY = mix(0.76, 0.22, ak * ak);
    float zOff = (mod(float(idx), 2.0) < 0.5 ? -0.22 : -0.05) - ak * 0.10;

    // Điểm điều khiển B đẩy rộng sang ngang để cả thân đuôi cong vòng cung suôn mượt, không bao giờ gập góc!
    vec3 ctrlB = root + vec3(
      (kf * 1.08 + sgn * 0.16 * ak) * effSp + wB + dyn.x * 0.72,
      (baseY * 0.52 - ak * 0.14) * sp + wyB + dyn.y * 0.65,
      zOff * 0.75 - 0.24 + dyn.z * 0.65
    );
    // Điểm chóp C uốn ngược mềm vào trong/vểnh nhẹ thành đuôi cáo thanh thoát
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
float mantaKittyD(vec3 p){
  // Bé mèo nâu 3D tròn trịa RƠI TỪ TRÊN XUỐNG / BẬT NHẢY LÊN theo uFan (0 = nằm trên lưng Manta, >0 = đang rơi/nhảy trên không!)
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
float headD(vec3 h){
  vec3 m=vec3(abs(h.x),h.yz);
  if(uSkin>4.5){
    // Cá đuối Manta không có đầu tách rời (đầu liền khối thân trong map())
    return 9.0;
  }
  if(uSkin>3.5){
    // Đầu Hồ Ly thanh thoát: biến hóa mượt sang mặt tiểu hồ ly tinh tóc dài khi uMorph -> 1.0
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
  }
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
  float rEnd = (uSkin > 2.5 && uSkin < 3.5) ? .062 : .082;
  float rMid = mix(r, rEnd, .50);
  float d = smin(cone(p, hip, mid, r, rMid), cone(p, mid, foot, rMid, rEnd), .040);
  if(uSkin>2.5 && uSkin<3.5){
    return smin(d, ell(p-foot-vec3(0.,-.006,.028),vec3(.072,.054,.088)), .04);
  }
  return smin(d, ell(p-foot-vec3(0.,-.008,.035),vec3(.092,.072,.115)), .05);
}
float wingSeg(vec3 p, vec3 a, vec3 b, float r1, float r2){
  vec3 pa=p-a, ba=b-a; float h=clamp(dot(pa,ba)/max(dot(ba,ba),1e-4),0.,1.);
  vec3 q=pa-ba*h;
  q.y *= 1.85; // ép dẹt cánh cá đuối mượt mà
  return (length(q)-mix(r1,r2,h))*.58;
}
float map(vec3 p){
  if(uSkin>4.5){
    // Cá Đuối Manta 3D: thân bầu bĩnh tròn mềm + 2 cánh bo tròn vỗ sóng 3D + vây sau + đuôi roi dài + bé mèo nâu 3D trên lưng!
    float d = ell(p - uC, vec3(.52, .24, .45));
    d = smin(d, ell(p - uMid, vec3(.42, .20, .38)), .15);
    d = smin(d, wingSeg(p, uC + vec3(-.14,0.,0.), uLeg[0], .26, .20), .15);
    d = smin(d, wingSeg(p, uLeg[0], uLeg[1], .20, .125), .12);
    d = smin(d, wingSeg(p, uC + vec3(.14,0.,0.), uLeg[2], .26, .20), .15);
    d = smin(d, wingSeg(p, uLeg[2], uLeg[3], .20, .125), .12);
    d = smin(d, wingSeg(p, uP, uLeg[5], .14, .06), .09);
    d = smin(d, wingSeg(p, uP, uLeg[7], .14, .06), .09);
    float tl = 9.;
    for(int i=0;i<18;i++){
      float f0=float(i)/18., f1=float(i+1)/18.;
      tl = min(tl, cone(p, uTail[i], uTail[i+1], mix(.058,.018,f0), mix(.058,.018,f1)));
    }
    d = smin(d, tl, .06);
    if(uMorph>.05) d = min(d, mantaKittyD(p));
    return d;
  }
  float rm = mix(uR.x, uR.y, .50) * .97;
  float rPelv = (uSkin>3.5 && uSkin<4.5) ? mix(uR.x, .28, uMorph) : uR.x;
  float d = smin(cone(p, uP, uMid, rPelv, rm), cone(p, uMid, uC, rm, uR.y), .085);
  if(uSkin>2.5 && uSkin<3.5){
    // Cổ chồn sương dài uốn cong mềm nối ngực tới đầu
    d=smin(d, cone(p, uC, uH-vec3(0.,.04,.03), .150, .122), .07);
  }
  if(uSkin>3.5 && uSkin<4.5 && uMorph>.3){
    // Khi Hồ Ly hóa người: vẽ rõ 2 TAY ÁO RỘNG hanfu + 2 ĐẦU GỐI NGỒI XẾP BẰNG + 2 BÀN CHÂN TẤT TRẮNG GIÀY ĐỎ (tuyệt đối không cụt chân!)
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
  float tl=9.;
  if(uSkin>3.5){
    tl = kitsuneTailsD(p);
  } else if(uSkin>2.5){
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
  if(uSkin>2.5 && uSkin<3.5) d=min(d, scarfD(p));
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
  if(uSkin>4.5){
    // Shading Cá Đuối Manta xanh pastel + bụng trắng + tim trắng giữa trán + chấm sao cánh + bé mèo nâu 3D trên lưng!
    vec2 ne=vec2(.003,0.);
    vec3 nrm=normalize(vec3(map(p+ne.xyy)-map(p-ne.xyy), map(p+ne.yxy)-map(p-ne.yxy), map(p+ne.yyx)-map(p-ne.yyx)));
    float lit=smoothstep(-.45, .65, dot(nrm, normalize(vec3(.2, .9, .5))));
    if(uMorph>.05 && mantaKittyD(p)<.018){
      // Shading bé mèo nâu-kem 3D rơi từ trên xuống / nằm trên lưng Manta!
      float sc=uMorph * 1.18;
      vec3 kc=uC + vec3(0., .26 + uFan * .95, .03);
      vec3 q=(p - kc) / sc;
      col=mix(vec3(.64,.50,.38), vec3(.79,.65,.51), lit);
      float ktBelly=smoothstep(.02,-.03, q.y + .02);
      col=mix(col, vec3(.98,.95,.90), ktBelly*.85);
      // mặt bé mèo nâu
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
    // Dấu trái tim trắng giữa trán + dải đốm sao trắng dọc cánh & chóp cánh (đúng chuẩn bản gốc!)
    vec2 bp=vec2(abs(p.x), p.z - uC.z);
    float heart=min(length(bp - vec2(.022, .11))-.028, length(bp*vec2(1.2,1.0) - vec2(0., .085))-.026);
    float s1=smoothstep(.008,-.006, heart);
    float s2=smoothstep(.026,.012, length(bp - vec2(.15, .02)));
    float s3=smoothstep(.022,.010, length(bp - vec2(.28, -.04)));
    float s4=smoothstep(.020,.009, length(bp - vec2(.09, -.11)));
    float wingTip=smoothstep(.09,.03, min(length(p-uLeg[1]), length(p-uLeg[3])));
    col=mix(col, vec3(1.), max(max(max(s1,s2),max(s3,s4)), wingTip*.9) * step(uC.y - .02, p.y));
    // Mắt, má hồng và miệng ngay mặt trước của cá đuối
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
  } else if(uSkin>3.5){
    // Shading Hồ Ly Cửu Vĩ + HÓA NGƯỜI tiểu hồ ly tinh áo đỏ hanfu tóc trắng-hồng + quạt 9 đuôi hồng phấn!
    vec2 ne=vec2(.003,0.);
    vec3 nrm=normalize(vec3(map(p+ne.xyy)-map(p-ne.xyy), map(p+ne.yxy)-map(p-ne.yxy), map(p+ne.yyx)-map(p-ne.yyx)));
    float softLit=smoothstep(-.45, .55, dot(nrm, normalize(vec3(.2, .85, .55))));
    vec3 foxCol=mix(vec3(.93,.85,.89), vec3(.99,.97,.98), softLit);
    col=foxCol;
    eyeC=vec3(.78,.14,.28); pupC=vec3(.24,.04,.10); mouthC=vec3(.66,.26,.34);
    float dTails=kitsuneTailsD(p);
    if(uMorph>.05 && dTails>.025){
      // Khi hóa người: mặt da hồng đào mềm, tóc trắng-hồng dài mượt, váy hanfu đỏ thắm cổ trắng thắt lưng vàng!
      vec3 skinC=mix(vec3(.95,.82,.76), vec3(1.0,.91,.86), softLit);
      if(hd<.025){
        float isHair=smoothstep(.025, -.005, kitsuneHairD(h)) * (1.0 - step(.22, h.z)*step(h.y, .14));
        vec3 hairGrad=mix(vec3(.99,.97,.98), vec3(.98,.66,.78), smoothstep(.10, -.42, h.y));
        col=mix(col, mix(skinC, hairGrad * mix(.92, 1.03, softLit), isHair), uMorph);
      } else {
        // Thân áo hanfu/kimono đỏ-trắng + đai vàng + tay da hồng đào + tất trắng giày đỏ ở chân ngồi!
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
    // Chóp tai hồng đỏ + lòng tai hồng mềm (chỉ nằm đúng bên trong phần tai nhô lên, không lem xuống trán!)
    vec3 hm=vec3(abs(h.x), h.yz);
    float skullD=ell(h, vec3(.36,.31,.33));
    float earTip=smoothstep(.35, .47, hm.y) * step(.10, hm.x) * smoothstep(-.01, .02, skullD);
    col=mix(col, vec3(.90,.28,.44), earTip * .92);
    float earIn=smoothstep(.008,-.008, length(vec2(hm.x-.22, hm.y-.33)*vec2(1.6,1.))-.065)*step(.01,h.z)*smoothstep(.0, .03, skullD);
    col=mix(col, vec3(.98,.72,.80), earIn * .88);
    // Ấn 3 cánh hồ ly đỏ thắm giữa trán
    float markC=length(vec2(h.x*2.1, h.y-.165))-.032;
    float markS=length(vec2((abs(h.x)-.042)*2.2, h.y-.145))-.022;
    float mark=smoothstep(.006,-.005, min(markC, markS)) * step(.20, h.z);
    col=mix(col, vec3(.86,.18,.34), mark * .95);
    // Tất chân màu hồng đỏ nổi bật (khi dạng cáo)
    if(uMorph<.5){
      float dPaw=min(min(length(p-uLeg[1]),length(p-uLeg[3])),min(length(p-uLeg[5]),length(p-uLeg[7])));
      col=mix(col, vec3(.92,.32,.48), smoothstep(.115,.085, dPaw)*(1.-uMorph*2.));
    }
    // Quạt 9 đuôi trắng kem chuyển hồng phấn mềm mại ra chóp đuôi (có chiều sâu đổ bóng bông xốp!)
    if(dTails<.025){
      float distFromRoot=length(p - uTail[0]);
      float softShade=mix(.88, 1.04, smoothstep(-.5, .65, dot(nrm, normalize(vec3(.15, .85, .55)))));
      vec3 tailGrad=mix(vec3(.99,.97,.98), vec3(.99,.80,.88), smoothstep(.35, .95, distFromRoot));
      tailGrad=mix(tailGrad, vec3(.95,.54,.68), smoothstep(.88, 1.32, distFromRoot)*.72);
      col=tailGrad * softShade;
    }
    // Mũi nhỏ hồng + ria (dạng cáo)
    if(uMorph<.45){
      float nose=smoothstep(.006,-.004, length(vec2(h.x*1.2, h.y+.075))-.022)*step(.24, h.z);
      col=mix(col, vec3(.88,.34,.46), nose*(1.-uMorph*2.));
      if(fWhiskD(h)<.014){ col=vec3(.55,.32,.38); }
    }
  } else if(uSkin>2.5){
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
  if(h.z>.05 && hd<.02 && (uSkin<1.5 || uSkin>2.5 || (hatD(h)>.02 && whiskD(h)>.016)) && (uSkin<2.5 || uSkin>3.5 || (scarfD(p)>.020 && fWhiskD(h)>.014)) && (uSkin<3.5 || fWhiskD(h)>.014)){
    vec2 f=vec2(abs(h.x),h.y), e=vec2(f.x-.185, h.y+.005);
    float g=uGrump, w=.008;
    vec3 customEye = h.x < 0. ? uEyeL : uEyeR;
    if(customEye.x >= 0.){ eyeC = customEye; }
    if(uEye<.5 && uSkin>3.5){
      // Mắt anime to tròn long lanh hồng-ruby cho Hồ Ly
      vec2 ke=vec2(f.x-.145, h.y+.005);
      float lid=mix(.095, -.092, uBlink);
      float eye=max(length(ke*vec2(.95,.90))-.082, ke.y-lid);
      float hi1=length(ke-vec2(-.024,.028))-.024;
      float hi2=length(ke-vec2(.022,-.024))-.012;
      vec3 iris=mix(eyeC, pupC, smoothstep(.055, .024, length(ke)));
      vec3 ec=mix(iris, vec3(1.), smoothstep(.006,-.004,min(hi1,hi2)));
      col=mix(col, ec, smoothstep(w,-w,eye));
    } else if(uEye<.5 && uSkin>2.5){
      vec2 se=vec2(f.x-.120, h.y+.008);
      float lid=mix(.088, -.085, uBlink);
      float eye=max(length(se*vec2(1.06,.92))-.074, se.y-lid);
      float hi1=length(se-vec2(-.022,.025))-.023;
      float hi2=length(se-vec2(.020,-.022))-.011;
      vec3 baseEc = customEye.x >= 0. ? mix(customEye * .88, COCO, smoothstep(.050, .026, length(se))) : COCO;
      vec3 ec=mix(baseEc, vec3(1.), smoothstep(.006,-.004,min(hi1,hi2)));
      col=mix(col, ec, smoothstep(w,-w,eye));
    } else if(uEye<.5 && uSkin>1.5){
      // mắt híp xếch lên kiểu meme Chinese Tom (1 nét cong vút lên phía đuôi mắt, không mí rũ buồn)
      vec2 te=vec2(f.x-.152, h.y-.042);
      float curve=0.52*te.x - 3.6*te.x*te.x + 0.014;
      float thick=mix(.017, .009, clamp(abs(te.x)/.088, 0., 1.));
      float squint=max(abs(te.y - curve) - thick, abs(te.x)-.088);
      col=mix(col, customEye.x >= 0. ? customEye * .75 : pupC, smoothstep(w,-w,squint));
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
      vec3 closedCol = customEye.x >= 0. ? customEye : (uSkin>.5 ? pupC : eyeC);
      col=mix(col, closedCol, smoothstep(w,-w,s));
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
uniform float uS, uR, uRim, uSkin, uRimOn;
uniform vec2 uShPos, uShRad;
uniform vec3 uRimCol;
out vec4 fragColor;

void main(){
  // lật Y để hàng 0 của glReadPixels khớp đỉnh ảnh (top-down), đỡ phải lật bằng CPU
  vec2 px = vec2(gl_FragCoord.x, uS - gl_FragCoord.y);
  vec2 uv = px / uS;
  vec4 c = texture(uImg, uv);
  vec3 edgeCol = uSkin > 4.5 ? vec3(.18,.27,.42) : (uSkin > 3.5 ? vec3(.52,.22,.30) : (uSkin > 2.5 ? vec3(.31,.19,.16) : (uSkin > 1.5 ? vec3(.14,.15,.18) : (uSkin > .5 ? vec3(.55,.25,.10) : vec3(.045,.045,.052)))));
  vec3 lineCol = uSkin > 4.5 ? vec3(.24,.35,.54) : (uSkin > 3.5 ? vec3(.62,.32,.40) : (uSkin > 2.5 ? vec3(.38,.24,.20) : (uSkin > 1.5 ? vec3(.18,.19,.22) : (uSkin > .5 ? vec3(.58,.26,.11) : vec3(.30,.30,.34)))));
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
  // Khoảng cách liên tục theo pixel (analytic SDF distance) -> viền sticker & nét viền ngoài siêu mịn, 0% răng cưa!
  float distPx = c.g * 24.0;
  float rim = uRimOn * smoothstep(uRim + 0.85, uRim - 0.85, distPx);
  // bóng đổ mặt đất dưới viền sticker
  vec2 dsh = (vec2(gl_FragCoord.x, gl_FragCoord.y) - uShPos) / max(uShRad, vec2(1.0));
  float sha = 0.14 * smoothstep(1.06, 0.88, length(dsh));
  vec4 outC = vec4(vec3(0.047, 0.055, 0.071) * sha, sha);
  // dán viền sticker mịn lên bóng (theo màu viền người dùng chọn)
  if(rim > 0.001){
    outC = vec4(uRimCol * rim + outC.rgb * (1.0 - rim), rim + outC.a * (1.0 - rim));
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
    ktail_pos: [[f32; 3]; 9],
    ktail_vel: [[f32; 3]; 9],
    yaw_init: bool,
    yaw_chest: f32,
    yaw_pelvis: f32,
    yaw_tail: f32,
    eye_l: [f32; 3],
    eye_r: [f32; 3],
    rim_col: [f32; 3],
    rim_on: bool,
    last_yaw: f32,
    last_lift: f32,
    last_t: std::time::Instant,
    anim_time: f32,
}

struct SdfLocs {
    res: Option<glow::UniformLocation>, ro: Option<glow::UniformLocation>, rx: Option<glow::UniformLocation>,
    up: Option<glow::UniformLocation>, rd: Option<glow::UniformLocation>, grump: Option<glow::UniformLocation>,
    blink: Option<glow::UniformLocation>, ear: Option<glow::UniformLocation>, eye: Option<glow::UniformLocation>,
    open: Option<glow::UniformLocation>, blush: Option<glow::UniformLocation>, skin: Option<glow::UniformLocation>,
    morph: Option<glow::UniformLocation>, fan: Option<glow::UniformLocation>, time: Option<glow::UniformLocation>,
    p: Option<glow::UniformLocation>, mid: Option<glow::UniformLocation>, c: Option<glow::UniformLocation>, h: Option<glow::UniformLocation>,
    r: Option<glow::UniformLocation>, rl: Option<glow::UniformLocation>, leg: Option<glow::UniformLocation>,
    tail: Option<glow::UniformLocation>, hr: Option<glow::UniformLocation>, scarf: Option<glow::UniformLocation>,
    eye_l: Option<glow::UniformLocation>, eye_r: Option<glow::UniformLocation>, k_off: Option<glow::UniformLocation>,
}
struct PostLocs {
    img: Option<glow::UniformLocation>, s: Option<glow::UniformLocation>, r: Option<glow::UniformLocation>,
    rim: Option<glow::UniformLocation>, skin: Option<glow::UniformLocation>,
    rim_col: Option<glow::UniformLocation>, rim_on: Option<glow::UniformLocation>,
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
                morph: u(prog_sdf, "uMorph"), fan: u(prog_sdf, "uFan"), time: u(prog_sdf, "uTime"),
                p: u(prog_sdf, "uP"), mid: u(prog_sdf, "uMid"), c: u(prog_sdf, "uC"), h: u(prog_sdf, "uH"), r: u(prog_sdf, "uR"),
                rl: u(prog_sdf, "uRL"), leg: u(prog_sdf, "uLeg"), tail: u(prog_sdf, "uTail"), hr: u(prog_sdf, "uHR"),
                scarf: u(prog_sdf, "uScarf"), eye_l: u(prog_sdf, "uEyeL"), eye_r: u(prog_sdf, "uEyeR"), k_off: u(prog_sdf, "uKOff"),
            };
            let u_post = PostLocs {
                img: u(prog_post, "uImg"), s: u(prog_post, "uS"), r: u(prog_post, "uR"),
                rim: u(prog_post, "uRim"), skin: u(prog_post, "uSkin"),
                rim_col: u(prog_post, "uRimCol"), rim_on: u(prog_post, "uRimOn"),
                sh_pos: u(prog_post, "uShPos"), sh_rad: u(prog_post, "uShRad"),
            };
            Some(GpuRig {
                _wgl: None, gl, vao, prog_sdf, prog_post, fbo1, tex1, fbo2, tex2, size: 0, u_sdf, u_post,
                scarf_pos: [0.0; 3], scarf_vel: [0.0; 3],
                speed_norm: 0.0, turn_rate: 0.0,
                bank_pos: 0.0, bank_vel: 0.0, bend_pos: 0.0, bend_vel: 0.0,
                squash_pos: 0.0, squash_vel: 0.0, ear_pos: 0.0, ear_vel: 0.0,
                tail_sway_pos: [0.0; 2], tail_sway_vel: [0.0; 2],
                ktail_pos: [[0.0; 3]; 9], ktail_vel: [[0.0; 3]; 9],
                yaw_init: false, yaw_chest: 0.0, yaw_pelvis: 0.0, yaw_tail: 0.0,
                eye_l: [-1.0; 3], eye_r: [-1.0; 3], rim_col: [1.0; 3], rim_on: true,
                last_yaw: 0.0, last_lift: 0.0, last_t: std::time::Instant::now(), anim_time: 0.0,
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

    /// Cập nhật màu mắt trái/phải ([-1;3] = màu gốc) và màu viền sticker cho shader GPU.
    pub fn set_appearance(&mut self, eye_l: [f32; 3], eye_r: [f32; 3], rim_col: [f32; 3], rim_on: bool) {
        self.eye_l = eye_l;
        self.eye_r = eye_r;
        self.rim_col = rim_col;
        self.rim_on = rim_on;
    }

    /// Cập nhật vận tốc di chuyển (0..1.5) & tốc độ xoay (rad/s) để kích hoạt vật lý lò xo liquid.
    pub fn set_motion(&mut self, speed_norm: f32, turn_rate: f32) {
        self.speed_norm = speed_norm.clamp(0.0, 1.5);
        self.turn_rate = turn_rate.clamp(-12.0, 12.0);
    }

    /// Khóa cứng chuỗi góc thân về 1 hướng duy nhất (dùng khi dựng icon con trỏ phần cứng tĩnh).
    pub fn snap_yaw(&mut self, yaw: f32) {
        self.yaw_init = true;
        self.yaw_chest = yaw;
        self.yaw_pelvis = yaw;
        self.yaw_tail = yaw;
        self.last_yaw = yaw;
        self.speed_norm = 0.0;
        self.turn_rate = 0.0;
    }

    /// Trả về true khi các lò xo thân/đuôi/tai hoặc chuỗi đốt sống trễ pha vẫn đang đuổi theo góc quay.
    pub fn is_settling(&self) -> bool {
        let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        wrap(self.last_yaw - self.yaw_chest).abs() > 0.008
            || wrap(self.yaw_pelvis - self.yaw_chest).abs() > 0.008
            || wrap(self.yaw_tail - self.yaw_pelvis).abs() > 0.010
            || self.bank_vel.abs() > 0.015 || self.bank_pos.abs() > 0.004
            || self.bend_vel.abs() > 0.015 || self.bend_pos.abs() > 0.004
            || self.squash_vel.abs() > 0.015 || self.squash_pos.abs() > 0.004
            || self.ear_vel.abs() > 0.02 || self.ear_pos.abs() > 0.005
            || self.tail_sway_vel[0].abs() > 0.02 || self.tail_sway_pos[0].abs() > 0.005
            || self.tail_sway_vel[1].abs() > 0.02 || self.tail_sway_pos[1].abs() > 0.005
            || self.ktail_vel.iter().any(|v| v[0].abs() > 0.02 || v[1].abs() > 0.02 || v[2].abs() > 0.02)
    }

    /// Dựng 1 khung hình vào bộ đệm `out` (BGRA premultiplied nếu `bgra == true`, ngược lại RGBA).
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, pose: &Pose3D, yaw: f32, skin: f32, fx: &str, t: f32, out: &mut [u32], n: usize, bgra: bool) {
        let mut p = *pose;
        let dt_s = self.last_t.elapsed().as_secs_f32().clamp(0.001, 0.05);
        self.last_t = std::time::Instant::now();
        self.anim_time = (self.anim_time + dt_s) % 1000.0;
        let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        let rot_y_around = |pt: [f32; 3], piv: [f32; 3], ang: f32| -> [f32; 3] {
            let (s, c) = ang.sin_cos();
            let (dx, dz) = (pt[0] - piv[0], pt[2] - piv[2]);
            [piv[0] + dx * c + dz * s, pt[1], piv[2] - dx * s + dz * c]
        };

        let ferret = skin > 2.5 && skin < 3.5;
        if !self.yaw_init {
            self.yaw_chest = yaw;
            self.yaw_pelvis = yaw;
            self.yaw_tail = yaw;
            self.yaw_init = true;
        }
        // Chuỗi góc xoay trễ pha (Overlapping Action): đầu (yaw) quay trước -> ngực -> hông -> đuôi nối đuôi uốn thành vòng cung thật!
        let (tau_c, tau_p, tau_t) = if ferret { (0.028f32, 0.115f32, 0.185f32) } else { (0.026f32, 0.082f32, 0.145f32) };
        self.yaw_chest += wrap(yaw - self.yaw_chest) * (1.0 - (-dt_s / tau_c).exp());
        self.yaw_pelvis += wrap(self.yaw_chest - self.yaw_pelvis) * (1.0 - (-dt_s / tau_p).exp());
        self.yaw_tail += wrap(self.yaw_pelvis - self.yaw_tail) * (1.0 - (-dt_s / tau_t).exp());

        let dyaw = wrap(yaw - self.last_yaw);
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

        // 2. Co giãn thân giữ thể tích theo vận tốc & lực nảy (squash & stretch)
        let sq_t = (spd * 0.085 + dlift_rate * 0.024).clamp(-0.10, 0.145);
        step_spring(&mut self.squash_pos, &mut self.squash_vel, sq_t, 145.0, 12.8, 0.16);
        p.c[2] += self.squash_pos * 0.64;
        p.p[2] -= self.squash_pos * 0.52;
        p.h[2] += self.squash_pos * 0.52;
        let r_mul = (1.0 - self.squash_pos * 0.36).clamp(0.89, 1.09);
        p.r[0] *= r_mul;
        p.r[1] *= r_mul;

        // 3. Uốn sống lưng theo chuỗi góc xoay trễ pha thực sự (bảo toàn 100% chiều dài xương sống & khớp hông/đuôi!)
        let max_pelv = if ferret { 1.15f32 } else { 0.78f32 };
        let d_head = wrap(yaw - self.yaw_chest).clamp(-0.65, 0.65);
        let d_pelv = wrap(self.yaw_pelvis - self.yaw_chest).clamp(-max_pelv, max_pelv);
        let d_tail = wrap(self.yaw_tail - self.yaw_pelvis).clamp(-1.25, 1.25);
        let bend_t = (omega * 0.022 * if ferret { 1.45 } else { 0.95 }).clamp(-0.18, 0.18);
        step_spring(&mut self.bend_pos, &mut self.bend_vel, bend_t, 125.0, 11.5, 0.22);

        let chest_piv = p.c;
        let p_mid_orig = [(p.p[0] + p.c[0]) * 0.5, (p.p[1] + p.c[1]) * 0.5, (p.p[2] + p.c[2]) * 0.5];
        // Xoay hông, 2 chân sau và gốc đuôi quanh khớp ngực theo góc trễ d_pelv -> tạo vòng chữ U/C thật khi cua 90-180°
        p.p = rot_y_around(p.p, chest_piv, d_pelv);
        for i in [2, 3] {
            p.legs[i][0] = rot_y_around(p.legs[i][0], chest_piv, d_pelv);
            p.legs[i][1] = rot_y_around(p.legs[i][1], chest_piv, d_pelv * 0.85);
        }
        // Xoay đầu dẫn trước quanh khớp ngực theo d_head
        p.h = rot_y_around(p.h, chest_piv, d_head * 0.62);
        p.hy = (p.hy + d_head * 0.58).clamp(-1.05, 1.05);
        // Điểm giữa sống lưng nằm đúng trên cung tròn nối ngực -> hông
        let mut mid = rot_y_around(p_mid_orig, chest_piv, d_pelv * 0.48);
        mid[0] -= self.bend_pos * 0.35;
        mid[1] += (spd * 0.032 + p.lift * 0.095 + d_pelv.abs() * if ferret { 0.055 } else { 0.025 }).clamp(0.0, 0.095);

        // 4. Độ nảy tai lò xo (spring ears)
        let ear_t = (spd * 0.21 - dlift_rate * 0.058).clamp(-0.31, 0.36);
        step_spring(&mut self.ear_pos, &mut self.ear_vel, ear_t, 160.0, 10.6, 0.40);
        p.ear = (p.ear + self.ear_pos).clamp(-0.65, 1.25);

        // 5. Đuôi bám gốc hông + uốn trễ chuỗi d_tail + quất lò xo quán tính
        for pt in &mut p.tail {
            *pt = rot_y_around(*pt, chest_piv, d_pelv);
        }
        let tail_root = p.tail[0];
        let tx_t = (-omega * (0.048 + 0.026 * spd)).clamp(-0.34, 0.34);
        let ty_t = (-dlift_rate * 0.036 - spd * 0.055).clamp(-0.26, 0.26);
        step_spring(&mut self.tail_sway_pos[0], &mut self.tail_sway_vel[0], tx_t, 78.0, 7.8, 0.38);
        step_spring(&mut self.tail_sway_pos[1], &mut self.tail_sway_vel[1], ty_t, 85.0, 8.5, 0.30);
        for (i, pt) in p.tail.iter_mut().enumerate().skip(1) {
            let w = (i as f32 / 6.0).powf(1.25);
            *pt = rot_y_around(*pt, tail_root, d_tail * w);
            pt[0] += self.tail_sway_pos[0] * w;
            pt[1] += self.tail_sway_pos[1] * w;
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
        let tail = rig::tail_pts(&p.tail);
        let hr_m = rig::trans3(rig::mul3(rig::ry_m(p.hy), rig::mul3(rig::rx_m(p.hp), rig::rz_m(p.hr))));
        let hr: [f32; 9] = [hr_m[0][0], hr_m[0][1], hr_m[0][2], hr_m[1][0], hr_m[1][1], hr_m[1][2], hr_m[2][0], hr_m[2][1], hr_m[2][2]];

        // 6. Vật lý lò xo thực cho dải khăn len Slytherin của Draco Ferret (phản ứng theo tốc độ, góc quay, độ bật nhảy & gió nhẹ)
        if skin > 2.5 && skin < 3.5 {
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
        // 7. Vật lý 9 lò xo độc lập cho 9 đuôi Hồ Ly: mỗi đuôi có độ cứng & độ trễ riêng để quất lệch pha, vuốt theo gió khi chạy và bung mềm khi dừng!
        if skin > 3.5 && skin < 4.5 {
            for idx in 0..9 {
                let kf = (idx as f32 - 4.0) / 4.0;
                let ak = kf.abs();
                // Đuôi giữa phản ứng nhanh hơn, đuôi ngoài mềm và trễ hơn -> tạo làn sóng quất nối đuôi siêu dẻo!
                let stiff = 64.0 - ak * 24.0;
                let damp = 6.8 - ak * 1.6;
                let lag_bias = 1.0 + ak * 0.45;
                let target = [
                    (-omega * (0.068 + 0.032 * spd) * lag_bias + self.tail_sway_pos[0] * 0.55).clamp(-0.52, 0.52),
                    (-dlift_rate * 0.055 * lag_bias - spd * 0.06 * ak + p.lift * 0.08).clamp(-0.34, 0.36),
                    (-spd * (0.28 + 0.14 * ak) - omega.abs() * 0.035 - p.lift * 0.18).clamp(-0.55, 0.10),
                ];
                for j in 0..3 {
                    let acc = (target[j] - self.ktail_pos[idx][j]) * stiff - self.ktail_vel[idx][j] * damp;
                    self.ktail_vel[idx][j] += acc * dt_s;
                    self.ktail_pos[idx][j] = (self.ktail_pos[idx][j] + self.ktail_vel[idx][j] * dt_s).clamp(-0.58, 0.58);
                }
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
            gl.uniform_1_f32(self.u_sdf.morph.as_ref(), p.morph);
            gl.uniform_1_f32(self.u_sdf.fan.as_ref(), p.fan);
            gl.uniform_1_f32(self.u_sdf.time.as_ref(), self.anim_time);
            gl.uniform_3_f32_slice(self.u_sdf.p.as_ref(), &p.p);
            gl.uniform_3_f32_slice(self.u_sdf.mid.as_ref(), &mid);
            gl.uniform_3_f32_slice(self.u_sdf.c.as_ref(), &p.c);
            gl.uniform_3_f32_slice(self.u_sdf.h.as_ref(), &p.h);
            gl.uniform_2_f32_slice(self.u_sdf.r.as_ref(), &p.r);
            gl.uniform_4_f32_slice(self.u_sdf.rl.as_ref(), &p.rl);
            gl.uniform_3_f32_slice(self.u_sdf.leg.as_ref(), &legs);
            gl.uniform_3_f32_slice(self.u_sdf.tail.as_ref(), &tail);
            gl.uniform_3_f32_slice(self.u_sdf.scarf.as_ref(), &self.scarf_pos);
            gl.uniform_3_f32_slice(self.u_sdf.eye_l.as_ref(), &self.eye_l);
            gl.uniform_3_f32_slice(self.u_sdf.eye_r.as_ref(), &self.eye_r);
            let mut k_off = [0.0f32; 27];
            for idx in 0..9 { k_off[idx * 3..idx * 3 + 3].copy_from_slice(&self.ktail_pos[idx]); }
            gl.uniform_3_f32_slice(self.u_sdf.k_off.as_ref(), &k_off);
            gl.uniform_matrix_3_f32_slice(self.u_sdf.hr.as_ref(), false, &hr);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            // Pass 2: nét độ sâu + viền sticker + bóng đổ
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo2));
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
            match ch.to_ascii_uppercase() {
                'A' => { self.line(l, b, x, t, lw, ink); self.line(x, t, r, b, lw, ink); self.line(l + ch_hw * 0.45, m + 1.2 * s, r - ch_hw * 0.45, m + 1.2 * s, lw, ink); }
                'B' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r - s, t, lw, ink); self.line(r - s, t, r - s, m, lw, ink); self.line(l, m, r, m, lw, ink); self.line(r, m, r, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                'C' => { self.line(r, t, l, t, lw, ink); self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); }
                'D' => { self.line(l, t, l, b, lw, ink); self.line(l, t, r - s, t, lw, ink); self.line(r - s, t, r, m, lw, ink); self.line(r, m, r - s, b, lw, ink); self.line(r - s, b, l, b, lw, ink); }
                'E' | 'È' => {
                    self.line(l, t, l, b, lw, ink); self.line(l, t, r, t, lw, ink); self.line(l, m, r - s, m, lw, ink); self.line(l, b, r, b, lw, ink);
                    if ch == 'È' { self.line(x - 2.0 * s, t - 4.0 * s, x + 2.0 * s, t - 1.5 * s, lw * 0.85, ink); }
                }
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
                'U' | 'Ứ' => {
                    self.line(l, t, l, b, lw, ink); self.line(l, b, r, b, lw, ink); self.line(r, b, r, t, lw, ink);
                    if ch == 'Ứ' {
                        self.line(r, t, r + 2.0 * s, t - 1.5 * s, lw * 0.8, ink);
                        self.line(x - 1.5 * s, t - 1.5 * s, x + 2.0 * s, t - 4.0 * s, lw * 0.85, ink);
                    }
                }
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
    let draco = skin > 2.5 && skin < 3.5;
    let kitsune = skin > 3.5 && skin < 4.5;
    let manta = skin > 4.5;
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
            if manta {
                // Quả bóng hồng buộc dây kéo bên mép cánh Manta (đúng bản gốc!)
                let [wx, wy] = pl.px([-0.55, 0.34, 0.25], s);
                let [bx, by] = pl.px([-0.82, 0.14 + 0.06 * (t * TAU).sin(), 0.44], s);
                p.line(wx, wy, bx, by, (2.2 * s).max(1.0), [255, 255, 255]);
                p.line(wx, wy, bx, by, (1.3 * s).max(0.8), [62, 86, 128]);
                p.circle(bx, by, 9.5 * s, [255, 255, 255], 1.0);
                p.circle(bx, by, 7.2 * s, [246, 134, 166], 1.0);
                return;
            }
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
            if manta {
                // Bong bóng nước đại dương bay lơ lửng quanh cá đuối Manta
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
                    // Đám mây khói trắng bùng lên lúc Hồ Ly biến hình hóa người (0.04..0.18 và 0.84..0.96)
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
                    // Tiểu Hồ Ly hóa người cầm SÁO NGANG thổi + nốt nhạc bay lên (khi đã hóa người xong!)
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
                // Đốm lửa hồ ly hồng-vàng nhỏ lượn nhẹ quanh Hồ Ly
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
            if kitsune {
                // 6 ngọn lửa hồ ly đỏ-cam & xanh lam xoay vòng quanh Hồ Ly khi nhảy bay (đúng bản gốc!)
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
                // Giọt nước xanh pastel bắn tung tóe dưới bụng Manta khi nhảy lên khỏi mặt nước!
                for (dx, dy) in [(-0.36f32, 0.16f32), (0.0, 0.08), (0.36, 0.16)] {
                    let [wx, wy] = pl.px([dx, dy, 0.24], s);
                    p.sleep_bubble(wx, wy + t * 14.0 * s, 5.5 * (1.0 - t * 0.5) * s);
                }
                return;
            }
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
            if kitsune {
                // Quả cầu lửa hồ ly xoay vòng quanh Hồ Ly khi cuộn lăn!
                for i in 0..4 {
                    let a = t * TAU * 2.0 + i as f32 * std::f32::consts::FRAC_PI_2;
                    let [fx, fy] = pl.px([0.50 * a.cos(), 0.56 + 0.36 * a.sin(), 0.30], s);
                    p.circle(fx, fy, 8.0 * s, [255, 255, 255], 0.95);
                    p.circle(fx, fy, 5.8 * s, [244, 88, 62], 0.95);
                    p.circle(fx, fy - 1.2 * s, 3.0 * s, [255, 228, 128], 1.0);
                }
                return;
            }
            // Vệt xoáy tròn bọc quanh thân khi lăn barrel-roll
            let [x, y] = pl.px([0.0, 0.42, 0.0], s);
            let a = t * TAU * 2.0;
            let col = if manta { [112, 182, 248] } else if draco { [112, 196, 78] } else { [243, 198, 75] };
            p.arc(x, y, 44.0 * s, 32.0 * s, a, a + 1.45, (2.8 * s).max(1.1), col);
            p.arc(x, y, 44.0 * s, 32.0 * s, a + std::f32::consts::PI, a + std::f32::consts::PI + 1.45, (2.8 * s).max(1.1), [255, 212, 76]);
        }
        "hold" => {
            if kitsune {
                // Chiếc bát lửa hồ ly đỏ-vàng rực rỡ nâng trên 2 chân trước (đúng bản gốc!)
                let [bx, by] = pl.px([0.0, 0.48, 0.50], s);
                p.circle(bx, by, 13.0 * s, [255, 255, 255], 1.0);
                p.circle(bx, by, 10.5 * s, [215, 42, 54], 1.0);
                p.circle(bx, by - 2.5 * s, (6.5 + 1.5 * (t * TAU * 3.0).sin()) * s, [255, 214, 72], 1.0);
                return;
            }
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
            if manta {
                // Đàn cá nhỏ màu cam & xanh dương bơi vòng quanh Manta + bé mèo cưỡi lưng (đúng bản gốc!)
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
            // Vệt xoáy đuôi tròn + sao/cỏ 3 lá bay theo vòng xoay
            let [x, y] = pl.px([0.0, 0.46, 0.0], s);
            let a = t * TAU * 2.0;
            let col = if kitsune { [242, 92, 134] } else if draco { [130, 206, 86] } else { [243, 198, 75] };
            p.arc(x, y, 52.0 * s, 26.0 * s, a, a + 1.8, (3.0 * s).max(1.2), col);
            let (sx, sy) = (x + (a + 1.9).cos() * 52.0 * s, y + (a + 1.9).sin() * 26.0 * s);
            if draco { p.clover(sx, sy, 7.5 * s, a, col); } else { p.spark4(sx, sy, 8.5 * s, a, col); }
        }
        "hand" => {
            // Ngôi sao phép thuật lấp lánh ngay bên bàn tay / chóp cánh đang giơ lên
            let [x, y] = pl.px(if manta { [0.82, 0.88, 0.12] } else { [0.38, 1.05, 0.46] }, s);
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
            // Bong bóng ngủ phập phồng ngay mũi (bé mèo ngủ trên đầu Manta giờ đã là 3D SDF thật trong shader!)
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
            if !draco && !kitsune && !manta {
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
        "play" => {
            // Đồ chơi rảnh tay hoàn toàn riêng biệt: Snitch bay hình số 8 trên đầu Draco, cầu tú nảy tung hứng cho Tom, bóng chuông nảy parabol cho mèo!
            if manta {
                // Đàn cá nhỏ + bong bóng nước lấp lánh bơi quanh Manta & bé mèo cưỡi lưng!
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
                // Hồ Ly tung hứng 3 ngọn lửa hồ ly đỏ-cam & xanh lam xoay vòng quanh đầu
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
                // Vệt sao phép thuật lấp lánh bay theo đuôi cánh Snitch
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
                    // Quả bóng đồ chơi màu hồng-vàng nảy parabol + tia lấp lánh khi vả trúng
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

/// Vẽ thẻ tên nhỏ gọn phía trên đầu thú cưng khi đứng yên / ngồi.
pub fn draw_name_tag(px: &mut [u32], n: usize, name: &str, bgra: bool) {
    let clean = name.trim();
    if clean.is_empty() || n < 48 { return; }
    let scale = n as f32 / F;
    let mut paint = Painter { px, n, scale: scale * 0.72, bgra, behind: false };
    let cx = n as f32 * 0.5;
    let cy = (n as f32 * 0.16).max(20.0 * scale);
    paint.bubble_col(cx, cy, clean, 0.85, [28, 30, 36]);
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
        "laser" => {
            // Chấm sáng laser đỏ có quầng sáng mềm + tâm sáng rực tại đúng điểm bấm (cx, cy)
            p.circle(cx, cy, (10.5 * k).max(6.0), [255, 36, 48], 0.18);
            p.circle(cx, cy, (6.8 * k).max(4.0), [255, 42, 54], 0.42);
            p.circle(cx, cy, (4.0 * k).max(2.6), [245, 24, 38], 0.96);
            p.circle(cx, cy, (2.0 * k).max(1.3), [255, 224, 224], 1.0);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_shaders_compile_and_render_all_6_skins() {
        let Some(mut gpu) = GpuRig::new_wgl() else { return }; // headless CI without OpenGL
        let n = 192usize;
        let mut buf = vec![0u32; n * n];
        for (skin, pose) in [
            (0.0, rig::eval_clip("idle", 0.25)),
            (1.0, rig::eval_clip("idle", 0.25)),
            (2.0, rig::eval_clip("idle", 0.25)),
            (3.0, rig::eval_ferret_clip("idle", 0.25)),
            (4.0, rig::eval_kitsune_clip("sit", 0.5)),
            (5.0, rig::eval_manta_clip("sleep", 0.5)),
        ] {
            gpu.snap_yaw(0.25);
            gpu.render(&pose, 0.25, skin, "", 0.5, &mut buf, n, false);
            assert!(buf.iter().any(|&px| (px >> 24) > 200), "skin {skin} rendered empty");
        }
        if let Ok(out_dir) = std::env::var("PAWSOR_DUMP_DIR") {
            type RenderCase<'a> = (&'a str, f32, &'a [(&'a str, f32, f32)]);
            let cases: [RenderCase<'_>; 2] = [
                ("kitsune_3d_check.png", 4.0, &[
                    ("idle", 0.5, 0.0), ("sit", 0.10, 0.0), ("sit", 0.5, 0.0),
                    ("purr", 0.5, 0.0), ("run", 0.35, 0.5), ("hop", 0.5, 0.0),
                    ("double", 0.5, 0.0), ("sleep", 0.5, 0.0),
                ]),
                ("manta_3d_check.png", 5.0, &[
                    ("sit", 0.08, 0.0), ("sit", 0.18, 0.0), ("sit", 0.50, 0.0),
                    ("wake", 0.58, 0.0), ("sleep", 0.5, 0.0), ("purr", 0.5, 0.0),
                    ("chase", 0.3, 0.2), ("hand", 0.5, 0.0),
                ]),
            ];
            for (fname, skin, clips) in cases {
                let mut sheet = image::RgbaImage::from_pixel((n * 4) as u32, (n * 2) as u32, image::Rgba([34, 38, 46, 255]));
                for (idx, &(cname, t, yaw)) in clips.iter().enumerate() {
                    let pose = if skin > 4.5 { rig::eval_manta_clip(cname, t) } else { rig::eval_kitsune_clip(cname, t) };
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
        }
    }
}
