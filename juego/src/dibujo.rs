//! Render del mundo: cielo, sombras del sol, bloques, agua, partículas y acabado final.
use crate::{bloques::*, fauna::{VSer, VSER}, malla::*, mundo::*, texturas};
use puelche::grafico::NITIDA;
use puelche::grafico::gl;
use puelche::prelude::*;

const CIELO: &str = "
uniform vec3 sol, c_alto, c_bajo, c_ocaso; uniform float bruma;
vec3 cielo(vec3 d){
  float h=max(d.y,0.); vec3 c=mix(c_bajo,c_alto,1.-exp(-h*3.2));
  float s=max(dot(normalize(d),sol),0.); float baja=exp(-h*5.);
  return c + c_ocaso*(pow(s,5.)*.55*baja + pow(s,28.)*.4 + baja*.16);
}";
const VS: &str = "
layout(location=0) in uvec2 a; uniform mat4 vp, luz; uniform vec3 origen; uniform vec2 mundo; uniform float tiempo, nace;
out vec3 p; out vec3 uv; out vec4 vs; out vec4 dato; flat out vec3 n; flat out vec3 tinte; flat out int tipo;
const vec3 N[8]=vec3[8](vec3(1,0,0),vec3(-1,0,0),vec3(0,1,0),vec3(0,-1,0),vec3(0,0,1),vec3(0,0,-1),vec3(0,1,0),vec3(0,1,0));
const vec2 U[4]=vec2[4](vec2(0,1),vec2(1,1),vec2(1,0),vec2(0,0));
void main(){
  vec3 q=vec3(a.x&31u,(a.x>>5)&255u,(a.x>>13)&31u); if(((a.x>>18)&7u)==7u) q.y+=.04;
  int k=int((a.x>>18)&7u); uint f=(a.x>>25)&3u; n=N[k]; tipo=k;
  uv=vec3(U[(a.x>>23)&3u], float(((a.x>>27)&15u)|((a.y&15u)<<4)));
  dato=vec4(float((a.y>>4)&63u)/60., float((a.y>>10)&63u)/60., float((a.x>>21)&3u)/3., f==3u?1.:0.);
  uint t=a.y>>16; tinte=vec3(float(t>>11)/31.,float((t>>5)&63u)/63.,float(t&31u)/31.);
  vec2 w=q.xz+mundo;
  if(f==1u||f==2u){ float g=f==1u?.09:.0; q.x+=sin(tiempo*1.7+w.x*.9+w.y*.6+q.y*.5)*g; q.z+=cos(tiempo*1.3+w.y*.8+q.y*.4)*g; }
  if(f==3u){ float h=float(t&31u)/32.; tinte=vec3(1.); q.y-=h+(h<.14?.045*(sin(tiempo*1.1+w.x*.55)+sin(tiempo*.9+w.y*.7+w.x*.2)):0.)+.01; }
  p=q+origen; p.y-=nace*nace*14.;
  vs=luz*vec4(p+n*.06,1.); gl_Position=vp*vec4(p,1.);
}";
/// Muebles: posición en dieciseisavos; el resto sale igual que en los bloques.
const VS_M: &str = "
layout(location=0) in uvec3 a; uniform mat4 vp, luz; uniform vec3 origen; uniform vec2 mundo; uniform float tiempo, nace;
out vec3 p; out vec3 uv; out vec4 vs; out vec4 dato; flat out vec3 n; flat out vec3 tinte; flat out int tipo;
const vec3 N[6]=vec3[6](vec3(1,0,0),vec3(-1,0,0),vec3(0,1,0),vec3(0,-1,0),vec3(0,0,1),vec3(0,0,-1));
void main(){
  vec3 q=vec3(a.x&511u,a.x>>18,(a.x>>9)&511u)/16.; int k=int(a.y&7u); n=N[k]; tipo=k;
  uv=vec3(float((a.y>>3)&31u)/16.,float((a.y>>8)&31u)/16.,float((a.y>>13)&511u));
  dato=vec4(float(a.z&63u)/60.,float((a.z>>6)&63u)/60.+float((a.y>>22)&1u)*.35,float((a.z>>12)&3u)/3.,0.); tinte=vec3(1.);
  p=q+origen+n*float((a.z>>14)&7u)*.0022; p.y-=nace*nace*14.; vs=luz*vec4(p+n*.06,1.); gl_Position=vp*vec4(p,1.);
}";
const VS_M_SOMBRA: &str = "
layout(location=0) in uvec3 a; uniform mat4 vp; uniform vec3 origen; out vec3 uv;
void main(){ uv=vec3(float((a.y>>3)&31u)/16.,float((a.y>>8)&31u)/16.,float((a.y>>13)&511u)); gl_Position=vp*vec4(vec3(a.x&511u,a.x>>18,(a.x>>9)&511u)/16.+origen,1.); }";
const FS: &str = "
in vec3 p; in vec3 uv; in vec4 vs; in vec4 dato; flat in vec3 n; flat in vec3 tinte; flat in int tipo; out vec4 o;
uniform sampler2DArray tex; uniform sampler2DShadow mapa; uniform float lejos, tiempo, bajo_agua, dia, c_mano; uniform int con_sombra, es_agua, calado; uniform vec3 c_luz, c_amb, al_luz, niebla_agua; uniform vec2 mundo; uniform vec3 origen;
float sombra(float base){
  if(con_sombra==0) return base;
  vec3 q=vs.xyz*.5+.5; float b=max(abs(q.x-.5),abs(q.y-.5))*2.; if(b>.98) return base;
  vec2 e=1./vec2(textureSize(mapa,0)); float s=0.;
  for(int i=0;i<4;i++) s+=texture(mapa,vec3(q.xy+e*(vec2(i%2,i/2)*1.6-.8),q.z-.0006));
  return mix(s*.25,1.,smoothstep(.8,.98,b))*base;
}
void main(){
  vec3 uvf=uv; bool fuego=false;
#ifdef RECORTE
  // plantas y llamas no se repiten: que de lejos el borde de arriba no se mezcle con el de abajo
  vec2 mg=clamp(fwidth(uv.xy)*.6,vec2(.002),vec2(.45)); if(tipo==6) uvf.xy=clamp(uv.xy,mg,1.-mg);
  fuego=abs(uv.z-LLAMA)<.5; bool fuera=false; if(fuego){ // la llama se mueve a saltos, como dibujo animado: cambia de lado y se estira
    float k=floor(tiempo*9.); vec2 c=clamp(uv.xy,.001,.999); if(mod(k,2.)>.5) c.x=1.-c.x; float h=(1.-c.y)*(1.06+.12*sin(k*2.4)); fuera=h>.95; c.y=1.-h; c.x+=sin(k*1.7+h*5.)*.05*h; uvf.xy=clamp(c,mg,1.-mg); }
#endif
  vec4 t=nitida(tex,uvf); vec3 v=normalize(p);
#ifdef RECORTE
  if(fuera) discard;
#endif
  float d=length(p), cob=1.; vec3 col;
  float dl=pow(dato.x,1.7), cerca=c_mano*clamp(1.-length(p)/12.,0.,1.); float bl=pow(max(dato.y,cerca),1.6); // la luz que se lleva en la mano
  float nl=tipo==6?.75:max(dot(n,al_luz),0.);
  float s=nl>0.?sombra(smoothstep(.45,.95,dato.x)):0.;
  float ao=.42+.58*dato.z;
  vec3 amb=c_amb*(.72+.28*n.y+.06*abs(n.x))*dl;
  vec3 luz=(amb+vec3(1.02,.70,.40)*bl*(1.1-.55*dl*dia)+vec3(.028,.032,.042))*ao+c_luz*nl*s*(.6+.4*dato.z);
  if(es_agua==1){
    vec2 w=p.xz-origen.xz+mundo;
    vec3 m=vec3(0.); if(n.y>.5) m=normalize(vec3(.05*cos(w.x*1.9+tiempo*1.4+sin(w.y*.8))+.035*cos(w.x*.7-w.y*1.6+tiempo),1.,.05*cos(w.y*2.1-tiempo*1.2+sin(w.x*.9))+.03*sin(w.x*1.3+w.y*.9+tiempo*1.3))); else m=n;
    float fr=.04+.96*pow(1.-max(dot(-v,m),0.),5.);
    vec3 r=reflect(v,m); r.y=abs(r.y);
    vec3 fondo=mix(vec3(.05,.27,.33),vec3(.09,.42,.44),t.r)*(luz+.05);
    col=mix(fondo,cielo(r)*(dl*.9+.1),clamp(fr,0.,.9));
    col+=c_luz*pow(max(dot(r,al_luz),0.),180.)*2.2*s;
    o=vec4(col,mix(.74,.97,fr));
    if(bajo_agua>.5) o.a=.55;
  } else {
#ifdef RECORTE
    if(calado==1){ cob=clamp((t.a-.42)/max(fwidth(t.a),1e-3)+.5,0.,1.); if(cob<.02) discard; } else if(t.a<.42) discard;
#endif
    bool lava=abs(uv.z-LAVA)<.5;
    if(lava){ // corre lento y brilla por sí sola
      vec2 w=(n.y>.5||n.y<-.5)?p.xz-origen.xz+mundo:vec2(p.x+p.z-origen.x-origen.z+mundo.x+mundo.y,-(p.y-origen.y)*1.0-tiempo*.35);
      vec3 a=texture(tex,vec3(w*.5+vec2(tiempo*.035,tiempo*.02),uv.z)).rgb, b2=texture(tex,vec3(w*.27-vec2(tiempo*.022,-tiempo*.031),uv.z)).rgb;
      col=mix(a,b2,.5); col=pow(col,vec3(1.25))*(1.12+.12*sin(tiempo*1.3+w.x*.7+w.y*.5));
      o=vec4(col,1.);
    } else {
    if(fuego){ o=vec4(t.rgb*1.12,1.); } else {
    float mk=tipo==6?1.:smoothstep(.55,.95,t.a);
    col=t.rgb*mix(vec3(1.),tinte*1.12,mk);
    // lo que brilla no recibe sombra propia
    col*=luz; col=mix(col,.68+.32*(1.-exp(-(col-.68)/.32)),step(.68,col)); // comprime lo muy brillante sin quemarlo
    o=vec4(col,1.);
    } }
  }
  if(bajo_agua>.5){ float f=1.-exp(-d*.062); o.rgb=mix(o.rgb*vec3(.55,.85,.95),niebla_agua,f); }
  else { float f=smoothstep(lejos*.5,lejos*.97,length(p.xz)); f=max(f,1.-exp(-d*(.0011+.013*bruma))); o.rgb=mix(o.rgb,cielo(vec3(v.x,max(v.y,0.)*.6,v.z)),f); o.a=mix(o.a,1.,f); }
#ifdef RECORTE
  if(es_agua==0) o.a=cob;
#endif
}";
const VS_SOMBRA: &str = "
layout(location=0) in uvec2 a; uniform mat4 vp; uniform vec3 origen; out vec3 uv;
const vec2 U[4]=vec2[4](vec2(0,1),vec2(1,1),vec2(1,0),vec2(0,0));
void main(){ uv=vec3(U[(a.x>>23)&3u], float(((a.x>>27)&15u)|((a.y&15u)<<4))); gl_Position=vp*vec4(vec3(a.x&31u,(a.x>>5)&255u,(a.x>>13)&31u)+origen,1.); }";
const FS_SOMBRA: &str = "in vec3 uv; uniform sampler2DArray tex; void main(){
#ifdef RECORTE
 if(texture(tex,uv).a<.42) discard;
#endif
}";
const VS_PLENO: &str = "out vec2 q; void main(){ q=vec2((gl_VertexID<<1)&2,gl_VertexID&2); gl_Position=vec4(q*2.-1.,.99999,1.); }";
const FS_CIELO: &str = "
in vec2 q; out vec4 o; uniform vec3 der, arr, fre; uniform float tiempo, noche; uniform vec2 desvio; uniform vec3 c_nube; uniform int nubes; uniform float cubre;
float h1(vec2 p){ p=fract(p*vec2(.1031,.1030)); p+=dot(p,p.yx+33.33); return fract((p.x+p.y)*p.x); }
float h3(vec3 p){ p=fract(p*.1031); p+=dot(p,p.zyx+31.32); return fract((p.x+p.y)*p.z); }
float r3(vec3 p){ vec3 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); vec2 o=vec2(0,1); return mix(mix(mix(h3(i),h3(i+o.yxx),f.x),mix(h3(i+o.xyx),h3(i+o.yyx),f.x),f.y),mix(mix(h3(i+o.xxy),h3(i+o.yxy),f.x),mix(h3(i+o.xyy),h3(i+o.yyy),f.x),f.y),f.z); }
float r2(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y); }
float fb(vec2 p){ float s=0.,a=.5; for(int i=0;i<4;i++){ s+=a*r2(p); p=mat2(1.6,1.2,-1.2,1.6)*p; a*=.5; } return s; }
void main(){
  vec3 d=normalize(fre+der*(q.x*2.-1.)+arr*(q.y*2.-1.)); vec3 c=cielo(d);
  float s=dot(d,sol); c+=vec3(1.,.9,.7)*smoothstep(.9992,.9996,s)*1.6*smoothstep(-.12,.0,sol.y);
  float l=dot(d,-sol); float disco=smoothstep(.99925,.9996,l); c=mix(c,vec3(.93,.95,1.)*(.8+.2*fb(d.xy*90.)),disco*noche);
  c+=vec3(.35,.42,.6)*pow(max(l,0.),260.)*.35*noche;
  if(noche>.02&&d.y>0.){ // estrellas y la franja de la Vía Láctea
    // todo se calcula sobre la esfera, no sobre las caras de un cubo: así no quedan costuras ni cuadrados
    vec3 k=floor(d*62.); float e=h3(k); vec3 u=normalize(k+.5+(vec3(h3(k+7.),h3(k+19.),h3(k+31.))-.5)*.4); float r=length(d-u)*62.;
    float via=exp(-pow(dot(d,normalize(vec3(.6,.35,-.7)))*3.4,2.));
    c+=noche*smoothstep(.0,.25,d.y)*(step(.978-via*.03,e)*smoothstep(.30,.0,r)*(.4+.6*fract(e*77.))*(.8+.2*sin(tiempo*2.+e*400.)));
    if(via>.03) c+=noche*smoothstep(.0,.25,d.y)*via*(r3(d*5.)*.5+r3(d*11.)*.3+r3(d*23.)*.2)*vec3(.10,.11,.17);
  }
  if(nubes==1&&d.y>.02){ vec2 u=(d.xz/(d.y+.08)*2.1+desvio); float n=fb(u*.9)+.35*fb(u*3.1)-.18; n+=cubre*.62; float k=smoothstep(.46,.78,n)*smoothstep(.02,.22,d.y); c=mix(c,c_nube*(.82+.3*smoothstep(.5,.95,n)),k*.82); }
  o=vec4(c,1.);
}";
const VS_SER: &str = "layout(location=0) in vec3 a; layout(location=1) in vec3 n; layout(location=2) in vec4 c; layout(location=3) in vec3 t; uniform mat4 vp, luz; uniform vec3 origen; out vec3 p, vn; out vec4 k, vs; out vec2 u; flat out float capa; void main(){ p=a+origen; vn=n; k=c; u=t.xy; capa=t.z; vs=luz*vec4(p+n*.05,1.); gl_Position=vp*vec4(p,1.); }";
const FS_SER: &str = "
in vec3 p, vn; in vec4 k, vs; in vec2 u; flat in float capa; out vec4 o; uniform vec3 c_luz, c_amb, al_luz, niebla_agua; uniform float lejos, bajo_agua, c_mano; uniform int con_sombra, calado; uniform sampler2DShadow mapa; uniform sampler2DArray tex;
float az(vec2 q){ q=fract(q*vec2(.1031,.1130)); q+=dot(q,q.yx+33.33); return fract((q.x+q.y)*q.x); }
float ru(vec2 q){ vec2 i=floor(q),f=fract(q); f=f*f*(3.-2.*f); return mix(mix(az(i),az(i+vec2(1,0)),f.x),mix(az(i+vec2(0,1)),az(i+vec2(1,1)),f.x),f.y); }
// pelaje, plumas, lana y tela dibujados píxel a píxel; de lejos se funden en el color base
vec3 piel(vec3 b){
  int m=int(-capa+.5); vec2 q=floor(u); float a=az(q+3.),e=1.; float w=clamp(1.7-1.3*max(length(dFdx(u)),length(dFdy(u))),0.,1.);
  if(m==1) e=1.+(a-.5)*.12+(az(vec2(q.x,floor((u.y+az(vec2(q.x,5.))*4.)/4.)))-.5)*.30;
  else if(m==2){ float f=mod(q.y,3.); float x=mod(q.x+step(3.,mod(q.y,6.))*2.,4.); e=1.05+(a-.5)*.10-(f<.5?.20:0.)-(x<.5?.10:0.); }
  else if(m==3){ float f=floor(q.y/3.); vec2 r=vec2(mod(q.x+mod(f,2.)*2.,4.),mod(q.y,3.)); e=.90+(az(vec2(floor((q.x+mod(f,2.)*2.)/4.),f))-.5)*.20+(a-.5)*.08-(r.y<.5?.17:0.)-(r.x<.5?.10:0.)+(r.y>1.5&&r.x>1.5&&r.x<2.5?.10:0.); } // rulos de vellón
  else if(m==4) e=1.+(mod(q.x+q.y,2.)-.5)*.07+(a-.5)*.09+(az(vec2(floor(u.x/3.),7.))-.5)*.08;
  else if(m==5) e=1.+(a-.5)*.07+(ru(u/3.)-.5)*.10;
  else if(m==6){ float n=ru(floor(u)/5.5+k.a*3.); vec3 otro=dot(b,vec3(.33))>.38?vec3(.17,.12,.10):vec3(.86,.83,.77); b=mix(b,otro*max(dot(b,vec3(.4)),.45)*1.3,step(.57,n)*step(.05,w)); e=1.+(a-.5)*.16; }
  else if(m==7){ vec2 s=vec2(u.x+step(1.5,mod(u.y,3.))*1.5,u.y); vec2 f=mod(floor(s),vec2(3.,1.5)); e=1.04+(a-.5)*.10-(f.x<.5?.22:0.)+(f.x>1.5?.08:0.); }
  return b*mix(1.,e,w);
}
void main(){
  vec3 bs; float cob=1.; if(capa>-.5){ vec4 t=nitida(tex,vec3(u,capa)); if(calado==1){ cob=clamp((t.a-.42)/max(fwidth(t.a),1e-3)+.5,0.,1.); if(cob<.02) discard; } else if(t.a<.42) discard; bs=t.rgb*k.rgb; } else bs=piel(k.rgb);
  vec3 n=normalize(vn); float s=1.;
  if(con_sombra==1){ vec3 q=vs.xyz*.5+.5; if(max(abs(q.x-.5),abs(q.y-.5))<.49) s=texture(mapa,vec3(q.xy,q.z-.0008)); }
  vec3 c=bs*(c_amb*(.86+.2*n.y+.05*abs(n.x))+c_luz*max(dot(n,al_luz),0.)*s+vec3(1.02,.74,.46)*max(k.a,pow(c_mano*clamp(1.-length(p)/12.,0.,1.),1.6))*(.72+.2*n.y)+vec3(.11,.115,.14));
  if(capa<-8.5) c=k.rgb*(.80+.16*n.y+.09*abs(n.x)); // luz propia: apenas un relieve entre caras
  c=mix(c,.66+.30*(1.-exp(-(c-.66)/.30)),step(.66,c)); // lo claro no se quema al sol
  float d=length(p); vec3 v=p/d;
  if(bajo_agua>.5) c=mix(c*vec3(.55,.85,.95),niebla_agua,1.-exp(-d*.062)); else c=mix(c,cielo(vec3(v.x,max(v.y,0.)*.6,v.z)),max(smoothstep(lejos*.5,lejos*.97,length(p.xz)),1.-exp(-d*.013*bruma)));
  o=vec4(c,cob);
}";
const VS_SER_S: &str = "layout(location=0) in vec3 a; layout(location=3) in vec3 t; uniform mat4 vp; out vec2 u; flat out float capa; void main(){ u=t.xy; capa=t.z; gl_Position=vp*vec4(a,1.); }";
const FS_SER_S: &str = "in vec2 u; flat in float capa; uniform sampler2DArray tex; void main(){ if(capa>-.5&&texture(tex,vec3(u,capa)).a<.42) discard; }";
/// Lluvia y nieve: una malla fija de semillas; la posición de cada gota se calcula aquí, envolviendo una caja alrededor de la cámara.
const VS_CAE: &str = "
layout(location=0) in vec4 s; uniform mat4 vp; uniform vec3 cam, der, arr; uniform vec2 borde, fases, viento; uniform float densidad, tiempo; uniform highp sampler2D alturas; out vec3 k; flat out float nieve;
const vec3 B=vec3(26.,22.,26.);
void main(){
  vec2 h=(fract(s.xz-viento-cam.xz/B.xz)-.5)*B.xz;
  ivec2 c=ivec2(floor(h+borde)); vec4 a=vec4(0.,2.,0.,0.); if(all(greaterThanEqual(c,ivec2(0)))&&all(lessThan(c,ivec2(32)))) a=texelFetch(alturas,c,0);
  nieve=a.g; float y=(fract(s.y+(nieve>.5?fases.y:fases.x)-cam.y/B.y)-.5)*B.y; vec3 p=vec3(h.x,y,h.y);
  int v=gl_VertexID&3; vec2 e=vec2(v==1||v==2?1.:-1.,v>1?1.:-1.);
  if(nieve>1.5||s.w>densidad||p.y+cam.y<a.r){ gl_Position=vec4(2.,2.,2.,1.); k=vec3(0.); return; }
  float lej=1.-smoothstep(9.,13.,length(h));
  if(nieve>.5){ p.xz+=.35*vec2(sin(tiempo*1.3+s.w*40.),cos(tiempo*1.1+s.w*70.)); p+=(der*e.x+arr*e.y)*(.028+.03*fract(s.w*37.)); }
  else { vec3 u=normalize(vec3(.09,1.,.05)); vec3 l=normalize(cross(u,p)+vec3(1e-4)); p+=l*e.x*.011*clamp(length(p)*.22,.25,1.)+u*e.y*.42; }
  k=vec3(e,lej); gl_Position=vp*vec4(p,1.);
}";
const FS_CAE: &str = "in vec3 k; flat in float nieve; out vec4 o; uniform vec3 luz;
void main(){ if(nieve>.5){ float r=dot(k.xy,k.xy); if(r>1.) discard; o=vec4(luz*1.25,(1.-r*.6)*k.z); } else o=vec4(luz*vec3(.86,.95,1.1),.46*(1.-abs(k.x)*.5)*(1.-k.y*k.y*.8)*k.z); }";
const GOTAS: usize = 4200;


#[derive(Clone, Copy, Debug)]
pub struct Calidad { pub escala: f32, pub sombras: bool, pub lado_sombra: i32, /// Bordes: 0 sin suavizar, 1 rápido, 2 con cuatro muestras por píxel.
    pub bordes: u8, pub nubes: bool, pub rayos: bool, pub resplandor: f32, pub brillo: f32, /// Luz de lo que se lleva en la mano, de 0 a 1.
    pub mano: f32 }

/// Luz y colores según la hora (0..1; 0.5 es mediodía).
pub struct Hora { pub sol: Vec3, pub al_luz: Vec3, pub c_luz: Vec3, pub c_amb: Vec3, pub alto: Vec3, pub bajo: Vec3, pub ocaso: Vec3, pub nube: Vec3, pub dia: f32, /// Nubes que tapan, y neblina de lluvia o nieve.
    pub cubre: f32, pub bruma: f32 }
impl Hora {
    /// Apaga el sol y agrisa el cielo según el mal tiempo.
    pub fn nublar(mut self, c: &crate::clima::Clima) -> Hora {
        let k = c.nubes;
        let gris = v3(0.50, 0.55, 0.60) * (0.08 + 0.92 * self.dia);
        self.c_luz = self.c_luz * (1.0 - 0.86 * k); self.c_amb = self.c_amb.mezcla(v3(0.44, 0.48, 0.53) * (0.28 + 0.72 * self.dia), k * 0.8) + v3(0.75, 0.8, 1.0) * (c.rayo * c.rayo);
        self.alto = self.alto.mezcla(gris * 0.82, k * 0.92) + v3(0.4, 0.42, 0.5) * c.rayo; self.bajo = self.bajo.mezcla(gris, k * 0.92); self.ocaso = self.ocaso * (1.0 - k); self.nube = self.nube.mezcla(gris * 0.9, k);
        self.cubre = k; self.bruma = c.fuerza * if c.nieve { 1.0 } else { 0.55 };
        self
    }
}
pub fn hora(h: f32) -> Hora {
    let a = (h - 0.25) * std::f32::consts::TAU;
    let sol = v3(a.cos(), a.sin(), 0.38).unitario();
    let dia = suave(-0.10, 0.22, sol.y);
    let medio = suave(0.28, 0.0, sol.y.abs()) * suave(-0.22, -0.02, sol.y);
    let f = |n: Vec3, d: Vec3| n.mezcla(d, dia);
    let (al_luz, c_luz) = if sol.y > 0.0 { (sol, v3(1.0, 0.55, 0.30).mezcla(v3(0.80, 0.73, 0.61), suave(0.02, 0.4, sol.y)) * suave(0.0, 0.14, sol.y)) } else { (-sol, v3(0.22, 0.27, 0.40) * suave(0.0, 0.14, -sol.y)) };
    Hora { sol, al_luz, c_luz, c_amb: f(v3(0.13, 0.16, 0.25), v3(0.46, 0.52, 0.60)) + v3(0.12, 0.05, 0.02) * medio, alto: f(v3(0.012, 0.018, 0.05), v3(0.20, 0.43, 0.72)), bajo: f(v3(0.045, 0.06, 0.115), v3(0.66, 0.80, 0.88)).mezcla(v3(0.62, 0.42, 0.36), medio * 0.6),
        ocaso: v3(1.0, 0.42, 0.14) * medio, nube: f(v3(0.07, 0.08, 0.13), v3(0.97, 0.97, 0.98)) + v3(0.4, 0.12, 0.02) * medio, dia, cubre: 0.0, bruma: 0.0 }
}

pub struct Dibujante {
    pub ind: IndicesCuad, pub tex: Textura, pub medios: Vec<Color>, s: Sombreador, s_mue: Sombreador, sombra_mue: Sombreador, s_rec: Sombreador, sombra: Sombreador, sombra_rec: Sombreador, sol_mapa: Mat4, turno: u32, dibujadas: usize, s_cielo: Sombreador, acabado: puelche::grafico::acabado::Acabado, chispas: PintaParticulas, pub modelos: crate::objetos::Modelos, m_mano: Malla, pub mano: Vec<VSer>, pub cobre: crate::luces::PintaCobre,
    s_cae: Sombreador, m_cae: Malla, alturas: Textura, alturas_v: u32,
    s_ser: Sombreador, s_ser_s: Sombreador, m_ser: Malla, vacia: Malla, lienzo: Lienzo, bordes: u8, mapa: Option<Lienzo>,
    /// (triángulos, llamadas) del último cuadro.
    pub cuenta: (usize, usize),
}
impl Dibujante {
    pub fn nuevo(paquete: &str) -> Result<Dibujante, String> {
        let ind = IndicesCuad::nuevo(150_000);
        let (tex, medios, llenos) = texturas::crear(crate::paquetes::abrir(paquete).and_then(|p| p.ok()).as_ref());
        let s = Sombreador::nuevo(VS, &format!("#define LAVA {}.\n{NITIDA}{CIELO}{FS}", texturas::T::Lava as u32))?;
        // Dos versiones: sin "discard" la GPU descarta lo tapado antes de calcularlo, clave en celulares.
        let s_rec = Sombreador::nuevo(VS, &format!("#define RECORTE\n#define LLAMA {}.\n#define LAVA {}.\n{NITIDA}{CIELO}{FS}", texturas::T::Llama as u32, texturas::T::Lava as u32))?;
        let s_mue = Sombreador::nuevo(VS_M, &format!("#define RECORTE\n#define LLAMA {}.\n#define LAVA {}.\n{NITIDA}{CIELO}{FS}", texturas::T::Llama as u32, texturas::T::Lava as u32))?;
        let sombra_mue = Sombreador::nuevo(VS_M_SOMBRA, &format!("#define RECORTE\n{FS_SOMBRA}"))?;
        sombra_mue.usar().entero("tex", 2);
        for q in [&s, &s_rec, &s_mue] { q.usar().entero("tex", 2).entero("mapa", 3); }
        let sombra = Sombreador::nuevo(VS_SOMBRA, FS_SOMBRA)?;
        let sombra_rec = Sombreador::nuevo(VS_SOMBRA, &format!("#define RECORTE\n{FS_SOMBRA}"))?;
        for q in [&sombra, &sombra_rec] { q.usar().entero("tex", 2); }
        let s_ser = Sombreador::nuevo(VS_SER, &format!("{NITIDA}{CIELO}{FS_SER}"))?;
        s_ser.usar().entero("mapa", 3).entero("tex", 2);
        let m_ser = Malla::de_cuads::<VSer>(&[], VSER, &ind);
        let chispas = PintaParticulas::nuevo(&ind)?;
        let m_mano = Malla::de_cuads::<VSer>(&[], VSER, &ind);
        let s_ser_s = Sombreador::nuevo(VS_SER_S, FS_SER_S)?; s_ser_s.usar().entero("tex", 2);
        let s_cae = Sombreador::nuevo(VS_CAE, FS_CAE)?;
        s_cae.usar().entero("alturas", 4);
        let mut az = Azar::nuevo(4);
        let gotas: Vec<[f32; 4]> = (0..GOTAS).flat_map(|_| [[az.f32(), az.f32(), az.f32(), az.f32()]; 4]).collect();
        let m_cae = Malla::de_cuads(&gotas, &[Atributo::F(4)], &ind);
        Ok(Dibujante { cobre: crate::luces::PintaCobre::nuevo(&ind)?, s_cae, m_cae, alturas: Textura::de_numeros(), alturas_v: 0, s_ser, s_ser_s, m_ser, m_mano, mano: vec![], modelos: crate::objetos::Modelos::nuevos(llenos), chispas, s, s_mue, sombra_mue, s_rec, sombra, sombra_rec, sol_mapa: Mat4::IDENTIDAD, turno: 0, dibujadas: 0, s_cielo: Sombreador::nuevo(VS_PLENO, &format!("{CIELO}{FS_CIELO}"))?, acabado: puelche::grafico::acabado::Acabado::nuevo()?, vacia: Malla::nueva::<Vertice>(&[[0, 0]; 3], &[0, 1, 2], VERTICE), lienzo: Lienzo::nuevo(8, 8), bordes: 0, mapa: None, ind, tex, medios, cuenta: (0, 0) })
    }
    /// Dibuja las secciones visibles de una malla juntando las que están seguidas.
    fn tramos(m: &Malla, t: &[Tramo; SECCIONES], ver: impl Fn(usize) -> bool, n: &mut (usize, usize)) {
        let (mut ini, mut cant) = (0, 0);
        for (i, k) in t.iter().enumerate() {
            if k.cuads > 0 && ver(i) { if cant == 0 { ini = k.desde; } cant += k.cuads; }
            else if cant > 0 && k.cuads > 0 { m.dibujar_tramo(ini as i32 * 6, cant as i32 * 6); n.0 += cant as usize * 2; n.1 += 1; cant = 0; }
        }
        if cant > 0 { m.dibujar_tramo(ini as i32 * 6, cant as i32 * 6); n.0 += cant as usize * 2; n.1 += 1; }
    }
    /// Cambia el paquete de texturas sin reiniciar.
    pub fn vestir(&mut self, paquete: &str) -> Result<(), String> { let p = match crate::paquetes::abrir(paquete) { Some(p) => Some(p?), None => None }; let (tex, medios, llenos) = texturas::crear(p.as_ref()); self.tex = tex; self.medios = medios; self.modelos = crate::objetos::Modelos::nuevos(llenos); self.cobre.olvidar(); Ok(()) }
    #[allow(clippy::too_many_arguments)]
    pub fn cuadro(&mut self, tam: (i32, i32), mundo: &Mundo, cam: &Camara, h: &Hora, cal: Calidad, tiempo: f32, bajo_agua: bool, a_cielo: bool, chispas: &Particulas, seres: &[VSer], clima: &crate::clima::Clima) {
        let (w, al) = (((tam.0 as f32 * cal.escala) as i32).max(1), ((tam.1 as f32 * cal.escala) as i32).max(1));
        if (self.lienzo.ancho, self.lienzo.alto) != (w, al) || self.bordes != cal.bordes { self.bordes = cal.bordes; self.lienzo = Lienzo::con_muestras(w, al, if cal.bordes > 1 { 4 } else { 1 }); }
        let fino = self.lienzo.muestras > 1;
        let aspecto = tam.0 as f32 / tam.1.max(1) as f32;
        let vp = cam.matriz_local(aspecto);
        let fr = Frustum::de(&vp);
        let lejos = mundo.radio as f32 * 16.0;
        self.cuenta = (0, 0);
        self.tex.usar(2);
        // Columnas visibles, de cerca a lejos: así la GPU descarta temprano lo que queda tapado.
        let mut vis: Vec<(f32, Vec3, &MallaCol, Col, f32)> = mundo.mallas().filter_map(|(c, m, edad)| {
            let o = v3(c.0 as f32 * 16.0, 0.0, c.1 as f32 * 16.0) - cam.ojo;
            let d = v2(o.x + 8.0, o.z + 8.0).largo();
            (d < lejos + 12.0).then_some((d, o, m, c, edad))
        }).collect();
        vis.sort_by(|a, b| a.0.total_cmp(&b.0));
        unsafe { gl::Enable(gl::PROFUNDIDAD); gl::DepthFunc(0x203); gl::DepthMask(1); gl::Enable(gl::CARAS); gl::Disable(gl::MEZCLA); }

        if !seres.is_empty() { self.m_ser.actualizar_cuads(seres, &self.ind); }
        let radio_s = 60.0;
        let con_sombra = cal.sombras && !bajo_agua && h.c_luz.largo() > 0.03 && a_cielo;
        if con_sombra {
            // El sol casi no se mueve de un cuadro a otro: el mapa se rehace cuadro por medio (cada tres en
            // celulares). Queda fijo al mundo, así que las sombras no se desplazan entre una vez y otra.
            let nuevo = self.mapa.as_ref().is_none_or(|m| m.ancho != cal.lado_sombra);
            if nuevo { self.mapa = Some(Lienzo::de_sombras(cal.lado_sombra)); }
            self.turno = (self.turno + 1) % if cal.lado_sombra < 2048 { 3 } else { 2 };
            let m = self.mapa.as_ref().unwrap();
            if nuevo || self.turno == 0 || vis.len().abs_diff(self.dibujadas) > 3 {
                self.dibujadas = vis.len();
                self.sol_mapa = matriz_sol(cam.ojo, h.al_luz, radio_s, cal.lado_sombra);
                let luz = self.sol_mapa * Mat4::trasladar(cam.ojo);
                m.empezar();
                let fl = Frustum::de(&luz);
                unsafe { gl::Clear(gl::LIMPIA_PROF); gl::Enable(0x8037); gl::PolygonOffset(1.6, 2.0); gl::Disable(gl::CARAS); }
                for (q, hojas) in [(&self.sombra, false), (&self.sombra_rec, true)] {
                    q.usar().mat4("vp", &luz);
                    for (d, o, m, _, _) in &vis {
                        if *d > radio_s * 1.5 { break; }
                        let Some(s) = &m.solido else { continue };
                        q.vec3("origen", *o);
                        let ver = |i: usize| !m.oscura[i] && fl.toca_caja(*o + v3(0., i as f32 * 16., 0.), *o + v3(16., i as f32 * 16. + 16., 16.));
                        if hojas { Self::tramos(s, &m.th, ver, &mut self.cuenta); if *d < 28.0 { Self::tramos(s, &m.tf, ver, &mut self.cuenta); } } else { Self::tramos(s, &m.ts, ver, &mut self.cuenta); }
                    }
                }
                let q = self.sombra_mue.usar();
                q.mat4("vp", &luz);
                for (d, o, m, _, _) in &vis {
                    if *d > radio_s * 1.5 { break; }
                    let ver = |i: usize| fl.toca_caja(*o + v3(0., i as f32 * 16., 0.), *o + v3(16., i as f32 * 16. + 16., 16.));
                    if let Some(s) = &m.mueble { q.vec3("origen", *o); Self::tramos(s, &m.to, ver, &mut self.cuenta); if *d < 40.0 { Self::tramos(s, &m.tm, ver, &mut self.cuenta); } }
                }
                if !seres.is_empty() { self.s_ser_s.usar().mat4("vp", &luz); self.m_ser.dibujar(); }
                unsafe { gl::Disable(0x8037); gl::Enable(gl::CARAS); }
            }
            m.usar_profundidad(3);
        }
        let mundo_luz = self.sol_mapa * Mat4::trasladar(cam.ojo);
        self.lienzo.empezar();
        unsafe { gl::Clear(gl::LIMPIA_PROF | gl::LIMPIA_COLOR); } // limpiar todo evita que la GPU del celular recupere la imagen anterior
        let niebla_agua = v3(0.02, 0.16, 0.22) * (0.25 + h.dia);
        for s in [&self.s_mue, &self.s_rec, &self.s] {
        s.usar().mat4("vp", &vp).mat4("luz", &mundo_luz).f32("tiempo", tiempo).f32("lejos", lejos).f32("bajo_agua", bajo_agua as i32 as f32).f32("dia", h.dia).f32("c_mano", cal.mano).entero("con_sombra", con_sombra as i32).entero("es_agua", 0).entero("calado", fino as i32)
            .vec3("c_luz", h.c_luz).vec3("c_amb", h.c_amb).vec3("al_luz", h.al_luz).vec3("niebla_agua", niebla_agua).vec3("sol", h.sol).vec3("c_alto", h.alto).vec3("c_bajo", h.bajo).vec3("c_ocaso", h.ocaso).f32("bruma", h.bruma);
        }
        // Desde la superficie las cuevas lejanas no se ven: se omiten las secciones sin luz de cielo.
        let ver = |o: Vec3, d: f32, m: &MallaCol, i: usize| { (!m.oscura[i] || d < if a_cielo { 40.0 } else { 110.0 }) && fr.toca_caja(o + v3(0., i as f32 * 16., 0.), o + v3(16., i as f32 * 16. + 16., 16.)) };
        let situar = |s: &Sombreador, o: &Vec3, c: &Col, edad: f32| { s.vec3("origen", *o).vec2("mundo", v2((c.0.rem_euclid(64) * 16) as f32, (c.1.rem_euclid(64) * 16) as f32)).f32("nace", (1.0 - edad * 2.2).max(0.0)); };
        vis.retain(|(_, o, _, _, _)| fr.toca_caja(*o, *o + v3(16., crate::genera::ALTO as f32, 16.)));
        for (d, o, m, c, edad) in &vis { if let Some(q) = &m.solido { situar(&self.s, o, c, *edad); Self::tramos(q, &m.ts, |i| ver(*o, *d, m, i), &mut self.cuenta); } }
        puelche::grafico::calado_suave(fino);
        self.s_rec.usar();
        let flora = if cal.lado_sombra < 2048 || !cal.sombras { 44.0 } else { 80.0 };
        for (d, o, m, c, edad) in &vis {
            if let Some(q) = &m.solido { situar(&self.s_rec, o, c, *edad); Self::tramos(q, &m.th, |i| ver(*o, *d, m, i), &mut self.cuenta); if *d < flora { Self::tramos(q, &m.tf, |i| ver(*o, *d, m, i), &mut self.cuenta); } }
        }
        self.s_mue.usar();
        for (d, o, m, c, edad) in &vis {
            if let Some(q) = &m.mueble { situar(&self.s_mue, o, c, *edad); Self::tramos(q, &m.to, |i| ver(*o, *d, m, i), &mut self.cuenta); if *d < flora * 1.25 { Self::tramos(q, &m.tm, |i| ver(*o, *d, m, i), &mut self.cuenta); } }
        }
        {
            self.s_ser.usar().entero("calado", fino as i32).mat4("vp", &vp).mat4("luz", &mundo_luz).vec3("c_luz", h.c_luz).vec3("c_amb", h.c_amb).vec3("al_luz", h.al_luz).vec3("niebla_agua", niebla_agua).f32("lejos", lejos).f32("c_mano", cal.mano).f32("bajo_agua", bajo_agua as i32 as f32).entero("con_sombra", con_sombra as i32)
                .vec3("sol", h.sol).vec3("c_alto", h.alto).vec3("c_bajo", h.bajo).vec3("c_ocaso", h.ocaso).f32("bruma", h.bruma);
            if !seres.is_empty() { self.m_ser.dibujar(); self.cuenta.0 += self.m_ser.triangulos(); self.cuenta.1 += 1; }
            self.cobre.dibujar(&self.s_ser, cam.ojo);
        }
        self.cobre.pantallas(&vp, cam.ojo, h.bajo, (lejos * 0.5, lejos * 0.97), &self.ind);
        self.tex.usar(2);
        puelche::grafico::calado_suave(false);
        // Partículas
        if !chispas.v.is_empty() {
            self.chispas.dibujar(chispas, cam, &vp, h.c_amb + h.c_luz * 0.5 + v3(0.12, 0.11, 0.1), &self.ind);
        }
        // Cielo: solo pinta los píxeles que quedaron libres
        unsafe { gl::DepthFunc(0x203); gl::Disable(gl::CARAS); gl::DepthMask(0); }
        if bajo_agua { unsafe { gl::Enable(gl::CARAS); } }
        let t = (cam.fov * 0.5).tan();
        let (dir, der) = (cam.dir(), cam.derecha());
        let (alto, bajo, ocaso) = if bajo_agua { (niebla_agua, niebla_agua, Vec3::CERO) } else { (h.alto, h.bajo, h.ocaso) };
        let desvio = v2(cam.ojo.x * 0.0012 + tiempo * 0.006, cam.ojo.z * 0.0012 + tiempo * 0.002);
        unsafe { gl::Disable(gl::CARAS); }
        self.s_cielo.usar().vec3("fre", dir).vec3("der", der * (t * aspecto)).vec3("arr", der.cruz(dir) * t).vec3("sol", h.sol).vec3("c_alto", alto).vec3("c_bajo", bajo).vec3("c_ocaso", ocaso).vec3("c_nube", h.nube).f32("tiempo", tiempo)
            .f32("cubre", h.cubre).f32("noche", if bajo_agua { 0.0 } else { (1.0 - h.dia) * (1.0 - h.cubre) }).vec2("desvio", desvio).entero("nubes", (cal.nubes && !bajo_agua) as i32);
        self.vacia.dibujar();
        // Agua al final, de lejos a cerca, porque deja ver lo que hay detrás
        unsafe { gl::Enable(gl::MEZCLA); gl::BlendFunc(0x302, 0x303); gl::DepthMask(1); }
        let s = self.s.usar();
        s.entero("es_agua", 1);
        for (d, o, m, c, edad) in vis.iter().rev() {
            if let Some(q) = &m.agua { situar(s, o, c, *edad); Self::tramos(q, &m.ta, |i| ver(*o, *d, m, i), &mut self.cuenta); }
        }
        if clima.fuerza > 0.0 && !clima.mapa.is_empty() && !bajo_agua {
            if self.alturas_v != clima.version { self.alturas_v = clima.version; self.alturas.usar(4); self.alturas.poner_numeros(crate::clima::LADO, crate::clima::LADO, &clima.mapa); }
            self.alturas.usar(4);
            unsafe { gl::DepthMask(0); }
            // cada caja se recorre entera una y otra vez: basta la fracción
            let f = |v: f32| (v as f64 * tiempo as f64).rem_euclid(1.0) as f32;
            let der = cam.derecha();
            self.s_cae.usar().mat4("vp", &vp).vec3("cam", v3(cam.ojo.x.rem_euclid(26.0 * 64.0), cam.ojo.y, cam.ojo.z.rem_euclid(26.0 * 64.0))).vec3("der", der).vec3("arr", der.cruz(cam.dir())).vec2("borde", v2(cam.ojo.x - clima.origen.0 as f32, cam.ojo.z - clima.origen.1 as f32))
                .vec2("fases", v2(f(17.0 / 22.0), f(1.7 / 22.0))).vec2("viento", v2(f(1.2 / 26.0), f(0.7 / 26.0))).f32("densidad", clima.fuerza).f32("tiempo", tiempo).vec3("luz", h.c_amb * 1.1 + h.c_luz * 0.4 + v3(0.08, 0.08, 0.09));
            let n = if cal.lado_sombra < 2048 { GOTAS * 2 / 5 } else { GOTAS };
            self.m_cae.dibujar_tramo(0, n as i32 * 6);
            self.cuenta.0 += n * 2; self.cuenta.1 += 1;
            unsafe { gl::DepthMask(1); }
        }
        // la mano va al final y con su propia profundidad: así nunca se mete dentro de una muralla
        unsafe { gl::Disable(gl::MEZCLA); }
        if !self.mano.is_empty() {
            unsafe { gl::Enable(gl::CARAS); }
            // se aplasta contra la cámara en vez de borrar la profundidad: el acabado todavía la necesita para saber dónde hay cielo
            let cerca = Mat4([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.02, 0.0, 0.0, 0.0, -0.975, 1.0]);
            puelche::grafico::calado_suave(fino);
            self.m_mano.actualizar_cuads(&self.mano, &self.ind);
            self.s_ser.usar().mat4("vp", &(cerca * Mat4::perspectiva(Mano::FOV, aspecto, 0.04, 12.0) * Mat4::mirar(Vec3::CERO, v3(0.0, 0.0, -1.0), Vec3::ARRIBA))).entero("con_sombra", 0).vec3("c_amb", h.c_amb * 1.05).vec3("al_luz", v3(-0.42, 0.62, 0.66).unitario()).vec3("niebla_agua", niebla_agua).f32("bajo_agua", bajo_agua as i32 as f32).vec3("sol", h.sol).vec3("c_alto", h.alto).vec3("c_bajo", h.bajo).vec3("c_ocaso", h.ocaso).vec3("c_luz", if a_cielo { h.c_luz * 0.85 } else { h.c_luz * 0.25 }).f32("lejos", 900.0).f32("bruma", 0.0);
            self.m_mano.dibujar(); puelche::grafico::calado_suave(false);
        }
        unsafe { gl::Disable(gl::PROFUNDIDAD); }
        // el sol en la imagen, para los rayos: solo si está al frente y sobre el horizonte
        let d = h.sol; let k = cam.dir().punto(d); let sol = (k > 0.05 && d.y > -0.08 && !bajo_agua && a_cielo).then(|| { let arr = der.cruz(dir); v2(0.5 + 0.5 * d.punto(der) / (k * t * aspecto), 0.5 + 0.5 * d.punto(arr) / (k * t)) }).filter(|p| p.x > -0.5 && p.x < 1.5 && p.y > -0.5 && p.y < 1.5);
        let fuerza = if cal.rayos { (1.0 - h.cubre) * suave(-0.08, 0.05, d.y) * (0.34 + 0.5 * suave(0.45, 0.05, d.y)) } else { 0.0 };
        self.acabado.aplicar(&self.lienzo, tam, &puelche::grafico::acabado::Ajustes { suavizar: cal.bordes > 0 && !fino, brillo: cal.resplandor, rayos: (h.c_luz * 0.6 + h.ocaso * 0.5) * fuerza, sol, onda: bajo_agua as i32 as f32, tiempo, luz: cal.brillo, ..Default::default() });
    }
    /// Los muebles se dibujan de verdad, caja por caja, vistos desde una esquina del frente.
    fn icono_mueble(&self, p: &mut Pintor, b: Bloque, c: Vec2, r: f32, alfa: f32) {
        use crate::muebles::{self, Modo};
        let b = muebles::nuevo(b, 0);
        let mitades: Vec<(Bloque, [f32; 3])> = match muebles::modo(b) {
            Modo::Alto => vec![(b, [0.0, 0.0, 0.0]), (con_estado(b, estado(b) | muebles::OTRA), [0.0, 16.0, 0.0])],
            Modo::Largo => vec![(con_estado(b, estado(b) | muebles::OTRA), [0.0, 0.0, 16.0]), (b, [0.0, 0.0, 0.0])],
            Modo::Conecta if !muebles::es(b, muebles::F::Mesa) => vec![(con_estado(b, 0b1010), [0.0; 3])],
            _ => vec![(b, [0.0; 3])],
        };
        let (mut lo, mut hi) = (v2(9e9, 9e9), v2(-9e9, -9e9));
        // el frente (z = 0) y el costado x = 0 quedan a la vista
        let pr = |v: [f32; 3]| v2(v[2] - v[0], (v[0] + v[2]) * -0.5 - v[1] * 1.12) * 0.0625;
        let mut l = vec![];
        for (b, o) in mitades { for q in muebles::piezas(b).0 { for (cara, (n, qs, uv)) in muebles::caras(q).into_iter().enumerate() {
            let brillo = match n { [0, 1, 0] => 1.08, [0, 0, -1] => 0.88, [-1, 0, 0] => 0.66, _ => continue };
            let e = (0..3).find(|e| n[*e] != 0).unwrap();
            if (0..3).any(|k| k != e && q.a[k] == q.b[k]) { continue; }
            let w = qs.map(|v| std::array::from_fn::<f32, 3, _>(|i| v[i] as f32 + o[i]));
            let centro: f32 = w.iter().map(|v| v[0] + v[2] - v[1]).sum::<f32>() - q.sep[cara] as f32 * 0.05;
            let s = w.map(pr);
            for k in s { lo = v2(lo.x.min(k.x), lo.y.min(k.y)); hi = v2(hi.x.max(k.x), hi.y.max(k.y)); }
            l.push((centro, s, uv.map(|t| [t[0] as f32 / 16.0, t[1] as f32 / 16.0]), q.t as u32, if q.brilla { 1.15 } else { brillo }));
        } } }
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        let k = (r * 1.9 / (hi.x - lo.x).max(hi.y - lo.y).max(0.7)).min(r * 1.6);
        let m = (lo + hi) * 0.5;
        for (_, s, uv, t, br) in l { p.capa_uv(s.map(|v| c + (v - m) * k), uv, t, Color::BLANCO.alfa(alfa), br); }
    }
    /// Miniatura de un bloque para la interfaz: cubo en perspectiva o planta de frente.
    pub fn icono(&self, p: &mut Pintor, b: Bloque, c: Vec2, r: f32, alfa: f32) {
        let d = def(b);
        let blanco = Color::BLANCO.alfa(alfa);
        let t = if d.tinte { Color::hex(0x86a85c).alfa(alfa) } else { blanco };
        if let Some(k) = crate::laminas::capa(b) { let q = rect(c.x - r * 0.88, c.y - r * 0.88, r * 1.76, r * 1.76); p.capa([v2(q.x, q.y), v2(q.derecha(), q.y), v2(q.derecha(), q.abajo()), v2(q.x, q.abajo())], k, blanco, 1.0, false); return; }
        if d.forma == Figura::Mueble { self.icono_mueble(p, b, c, r, alfa); return; }
        if d.forma == Figura::Placa { let q = rect(c.x - r * 0.8, c.y - r * 0.8, r * 1.6, r * 1.6); p.capa([v2(q.x, q.y), v2(q.derecha(), q.y), v2(q.derecha(), q.abajo()), v2(q.x, q.abajo())], d.arriba as u32, t, 1.0, false); return; }
        if d.forma == Figura::Planta { let q = rect(c.x - r * 0.85, c.y - r * 0.85, r * 1.7, r * 1.7); p.capa([v2(q.x, q.y), v2(q.derecha(), q.y), v2(q.derecha(), q.abajo()), v2(q.x, q.abajo())], d.lado as u32, t, 1.0, false); return; }
        let (h, k) = (r * 0.88, r * 0.46);
        let f = |x: f32, y: f32| c + v2(x * h, y);
        let op = d.forma == Figura::Cubo && alfa > 0.99;
        p.capa([f(-1.0, -k), f(0.0, -k * 2.0), f(1.0, -k), f(0.0, 0.0)], d.arriba as u32, t, 1.08, op);
        p.capa([f(-1.0, -k), f(0.0, 0.0), f(0.0, r), f(-1.0, r - k)], d.lado as u32, t, 0.82, op);
        p.capa([f(0.0, 0.0), f(1.0, -k), f(1.0, r - k), f(0.0, r)], d.lado as u32, t, 0.62, op);
    }
}
