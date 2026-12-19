//! A tiny purpose-built character-cell renderer. Everything is generated from a fixed seed.
use crate::font;
use std::f32::consts::{PI, TAU};

pub const COLS: usize = 104;
pub const ROWS: usize = 86;
pub const W: usize = COLS * 6;
pub const H: usize = ROWS * 9;
pub const PERIOD: f32 = 24.0;

#[derive(Clone, Copy, Default)]
struct Rgb(f32, f32, f32);
impl Rgb {
    fn mul(self, k:f32)->Self { Self(self.0*k, self.1*k, self.2*k) }
    fn mix(self, b: Self, k:f32)->Self { Self(self.0+(b.0-self.0)*k,self.1+(b.1-self.1)*k,self.2+(b.2-self.2)*k) }
    fn pack(self)->u32 { ((self.0.clamp(0.,255.) as u32)<<16)|((self.1.clamp(0.,255.) as u32)<<8)|(self.2.clamp(0.,255.) as u32) }
}
const GOLD:Rgb=Rgb(255.,199.,78.); const IVORY:Rgb=Rgb(255.,240.,178.);
const RED:Rgb=Rgb(245.,60.,72.); const GREEN:Rgb=Rgb(46.,183.,110.);
const ICE:Rgb=Rgb(193.,219.,236.); const BLUE:Rgb=Rgb(70.,106.,237.);
fn sm(a:f32,b:f32,x:f32)->f32 {let u=((x-a)/(b-a)).clamp(0.,1.);u*u*(3.-2.*u)}
struct Rng(u32);
impl Rng {
    fn word(&mut self)->u32 {let mut x=self.0;x^=x<<13;x^=x>>17;x^=x<<5;self.0=x;x}
    fn f(&mut self)->f32 {(self.word()>>8) as f32 / 16_777_216.}
    fn glyph(&mut self,a:&[u8])->u8 {a[self.word() as usize % a.len()]}
}
#[derive(Clone,Copy)]
struct Cell {z:f32,c:Rgb,ch:u8,glow:f32}
const VOID:Cell=Cell{z:-100.,c:Rgb(0.,0.,0.),ch:0,glow:0.};
#[derive(Clone,Copy)]
struct V {x:f32,y:f32,z:f32}
#[derive(Clone,Copy)]
struct Dot {v:V,col:Rgb,ch:u8,n:f32,when:f32,glow:f32,kind:u8}
struct Snow {x:f32,y:f32,d:f32,p:f32,laps:f32,ch:u8}
struct Sky {x:i32,y:i32,mag:f32,phase:f32,ch:u8}
fn radius(y:f32,a:f32)->f32 {
    let cone=(1.-y).clamp(0.,1.).powf(0.78);
    let wave=(y*8.15+0.045*(a*6.).cos()+0.022*(a*13.).sin()).fract();
    let tier=0.82+0.18*(1.-wave).powi(3);
    cone*tier*(0.968+0.022*(a*11.+y*4.).sin()+0.010*(a*23.-y*6.).cos())
}
fn radial(y:f32,a:f32,r:f32)->V {V{x:r*a.cos(),y,z:r*a.sin()}}
struct Cam {s:f32,c:f32}
impl Cam {
    fn proj(&self,v:V)->(i32,i32,f32){
        let x=self.c*v.x+self.s*v.z; let z=-self.s*v.x+self.c*v.z; let k=1./(1.-0.046*z);
        let x=51.6+36.2*x*k; let y=68.8-57.0*v.y*k+3.45*z;
        (x.round() as i32,y.round() as i32,z)
    }
}
pub struct Scene {
    cells:Vec<Cell>, base:Vec<u32>, tree:Vec<Dot>, gems:Vec<Dot>, gifts:Vec<Dot>,
    snow:Vec<Snow>, stars:Vec<Sky>, floor:Vec<Sky>,
}
fn set(grid:&mut [Cell],x:i32,y:i32,z:f32,col:Rgb,ch:u8,glow:f32) {
    if (0..COLS as i32).contains(&x)&&(0..ROWS as i32).contains(&y){
        let dst=&mut grid[y as usize*COLS+x as usize];
        if z>=dst.z {*dst=Cell{z,c:col,ch,glow};}
    }
}
impl Scene {
    pub fn new()->Self {
        let mut r=Rng(0xa6c9_31e5);
        let mut stars=Vec::new(); let mut snow=Vec::new(); let mut floor=Vec::new();
        for _ in 0..235 {stars.push(Sky{x:(r.f()*COLS as f32) as i32,y:(r.f()*64.) as i32,
            mag:r.f(),phase:r.f()*TAU,ch:r.glyph(b".....++*")});}
        for _ in 0..155 {snow.push(Snow{x:r.f()*COLS as f32,y:r.f()*ROWS as f32,
            d:r.f(),p:r.f()*TAU,laps:1.+(r.f()*3.).floor(),ch:r.glyph(b"....+*")});}
        for y in 46..83 {let d=(y-46) as f32/37.; let every=if y<54 {4} else if y<67 {3} else {2};
            for x in (0..COLS as i32).step_by(every) {
                if r.f()>0.34+d*0.4 {continue;}
                floor.push(Sky{x:x+if r.f()<0.3 {1}else{0},y,mag:0.1+r.f()*0.9,
                    phase:r.f()*TAU,ch:r.glyph(if y<62{b"......'"}else{b"..,:-~"})});
            }
        }
        let mut tree=Vec::new();
        for ring in 0..164 {
            let y=(ring as f32+0.2)/164.;
            let count=(310.*(1.-y).powf(0.55)+22.) as usize;
            for k in 0..count {
                let a=TAU*(k as f32+0.7*r.f())/count as f32;
                let n=r.f(); let h=(y+(r.f()-0.5)*0.004).clamp(0.,0.998);
                let rr=radius(h,a)*(0.94+0.064*r.f()); let tip=(h*8.15+0.045*(a*6.).cos()).fract();
                let mut color=Rgb(24.,108.,72.).mix(Rgb(94.,203.,128.),0.18+0.68*n);
                if n>0.945 && tip<0.24 {color=color.mix(Rgb(200.,233.,200.),0.72);}
                let glyph=r.glyph(if tip<0.22 {b"*vxwo%#"}else{b"vxxwo+*%/:i&"});
                tree.push(Dot{v:radial(h,a,rr),col:color,ch:glyph,n,when:h,glow:0.,kind:0});
            }
        }
        // Three and a half warm coils, threading between the limbs.
        let mut gems=Vec::new();
        for i in 0..2250 {
            let u=i as f32/2249.;let a=-1.25+3.55*TAU*u; let y=0.095+u*0.80;
            let rr=radius(y,a)+0.055*(1.-y)+0.032;
            let v=radial(y,a,rr); let k=r.f();
            gems.push(Dot{v,col:GOLD.mix(IVORY,k*0.71),ch:r.glyph(b"*+#xo"),n:k,
              when:5.25+u*2.35,glow:0.15,kind:1});
        }
        // Ornaments are depth-tested against the tree, not painted over the back.
        for i in 0..58 {
            let y=0.045+(i as f32+0.4)/59.*0.88;let a=i as f32*2.39996+0.13*(i as f32).sin();
            let center=radial(y,a,radius(y,a)+0.044);
            let tint=match i%10 {0|3|5=>GOLD, 7=>Rgb(245.,235.,203.), _=>RED};
            let rad=if i%3==0{0.067}else{0.047}*(1.-y*0.48);
            for j in 0..76 {let h=1.-2.*(j as f32+0.5)/76.;let w=(1.-h*h).sqrt();let b=j as f32*2.39996;
                let dx=w*b.cos();let dz=w*b.sin();
                let v=V{x:center.x+rad*dx,y:center.y+rad*0.64*h,z:center.z+rad*dz};
                let light=(0.22+0.47*h+0.27*dx.abs()+0.3*dz.abs()).clamp(0.,1.);
                let color=tint.mul(0.72+0.28*light).mix(IVORY,if h>0.65&&dx<0. {0.64}else{0.});
                gems.push(Dot{v,col:color,ch:if h>0.66{b'+'}else{r.glyph(b"o%#@x")},
                    n:r.f(),when:6.8+1.35*((i*17%61) as f32/61.),glow:0.21,kind:2});
            }
        }
        // Tiny electric lights with independent breathing brightness.
        for i in 0..180 {
            let y=0.04+0.88*r.f();let a=r.f()*TAU;let rr=radius(y,a)+0.041;
            gems.push(Dot{v:radial(y,a,rr),col:match i%8{0=>RED,1=>Rgb(117.,201.,253.),_=>IVORY},
                ch:if i%4==0{b'*'}else{b'+'},n:r.f(),when:6.1+2.7*r.f(),glow:0.34,kind:3});
        }
        let mut gifts=Vec::new();
        for g in 0..7 {
            let a=g as f32*TAU/7.+0.2;let d=[1.11,1.04,1.13,0.99,1.09,1.06,1.19][g];
            let base=radial(0.,a,d);let w=[0.185,0.136,0.165,0.135,0.167,0.148,0.117][g];
            let h=[0.133,0.112,0.148,0.104,0.139,0.096,0.116][g];let ang=a*0.7+0.32;
            let (sin,cos)=ang.sin_cos(); let col=[RED,GREEN,BLUE,Rgb(196.,36.,52.),GOLD,Rgb(57.,123.,201.),Rgb(205.,76.,114.)][g];
            let ribbon=[GOLD,RED,GOLD,IVORY,RED,IVORY,GREEN][g];let when=9.0+g as f32*0.23;
            let xf=|x:f32,y:f32,z:f32| V{x:base.x+x*cos+z*sin,y:y-0.032,z:base.z-x*sin+z*cos};
            for face in 0..5 {for iy in 0..20 {for ix in 0..25 {
                let f=ix as f32/24.*2.-1.;let v=iy as f32/19.;let q=v*2.-1.;
                let (x,y,z,band)=match face{0=>(f*w,v*h,w,f.abs()<0.15),
                  1=>(f*w,v*h,-w,f.abs()<0.15),2=>(-w,v*h,f*w,f.abs()<0.15),
                  3=>(w,v*h,f*w,f.abs()<0.15),_=>(f*w,h,q*w,f.abs()<0.15||q.abs()<0.15)};
                let l=[1.0,0.72,0.78,0.92,1.11][face];let tint=if band{ribbon}else{col};
                gifts.push(Dot{v:xf(x,y,z),col:tint.mul(l*(0.81+0.19*r.f())),ch:r.glyph(if band{b"#+%"}else{b"o%#x"}),
                     n:0.,when,glow:0.06,kind:4});
            }}}
            for side in [-1.,1.] {for j in 0..35 {let t=TAU*j as f32/35.;
                gifts.push(Dot{v:xf(side*w*(0.26+0.29*t.cos()),h+0.014+0.022*t.sin(),0.),
                    col:ribbon,ch:b'*',n:0.,when,glow:0.18,kind:4});
            }}
        }
        let mut base=vec![0;W*H];
        for y in 0..H{for x in 0..W{
            let xx=x as f32/W as f32-0.48;let yy=y as f32/H as f32-0.60;
            let v=(1.-2.*xx*xx-1.6*yy*yy).clamp(0.,1.);
            base[y*W+x]=Rgb(3.+2.*v,7.+4.*v,13.+6.*v).pack();
        }}
        Self{cells:vec![VOID;COLS*ROWS],base,tree,gems,gifts,stars,snow,floor}
    }
    pub fn render(&mut self,time:f32,muted:bool,paused:bool,buf:&mut [u32]){
        let t=time.rem_euclid(PERIOD);let cycle=t/PERIOD*TAU;
        self.cells.fill(VOID);let grid=&mut self.cells;
        let ang=cycle+0.24;let (s,c)=ang.sin_cos();let cam=Cam{s,c};
        for a in &self.stars {let v=0.15+a.mag*0.44+0.16*(cycle*2.+a.phase).sin();
            set(grid,a.x,a.y,-8.,ICE.mul(v),a.ch,0.03*a.mag);}
        for a in &self.floor {let v=0.10+0.12*a.mag+0.05*(a.phase+cycle).cos();
            set(grid,a.x,a.y,-7.,Rgb(139.,164.,186.).mul(v),a.ch,0.);}
        for p in &self.snow {
            let y=(p.y+t/PERIOD*p.laps*87.).rem_euclid(87.) as i32;
            let x=(p.x+2.3*(cycle+p.p).sin()+0.5*(2.*cycle+p.p).cos()).rem_euclid(COLS as f32) as i32;
            let fade=if y>72{(83-y).max(0) as f32/11.}else{1.};
            set(grid,x,y,-2.5,ICE.mul((0.3+0.61*p.d)*fade),p.ch,0.05*p.d);
        }
        let outro=1.-sm(22.15,23.87,t); let grow=sm(0.22,5.75,t);
        for p in &self.tree {
            if p.when>grow||outro<0.005{continue;}
            let (x,y,z)=cam.proj(p.v);let ex=c*p.v.x+s*p.v.z;
            let shade=(0.58+0.19*z-0.12*ex+0.19*p.n+0.07*(p.v.y*63.+z*3.).sin()).clamp(0.4,1.19);
            let edge=(1.-(grow-p.when)/0.045).clamp(0.,1.)*(1.-sm(0.96,1.,grow));
            let col=p.col.mul(shade).mix(ICE,edge*0.92).mul(outro);
            set(grid,x,y,z,col,if edge>0.78{b'#'}else{p.ch},edge*0.18);
        }
        for p in &self.gems {
            if t<p.when||outro<0.005{continue;}
            let (x,y,z)=cam.proj(p.v);let bright=match p.kind{
                1=>0.78+0.18*(2.*cycle+p.n*5.).sin(),2=>0.91+0.07*z,
                _=>0.68+0.42*(5.*cycle+p.n*TAU).cos()};
            let f=sm(p.when,p.when+0.46,t)*outro;set(grid,x,y,z,p.col.mul(f*bright),p.ch,p.glow*f);
        }
        for p in &self.gifts {
            if t<p.when||outro<0.005{continue;}let u=sm(p.when,p.when+0.65,t);
            let mut v=p.v;v.y-=0.075*(1.-u);let (x,y,z)=cam.proj(v);
            set(grid,x,y,z,p.col.mul(u*outro),p.ch,p.glow*u*outro);
        }
        let showstar=sm(10.95,12.12,t)*outro; if showstar>0.005 {
            let ys=9.85+(1.-showstar)*1.5;let xs=51.6;
            // A filled five-point star, drawn as characters like the rest of the tree.
            let k=0.83+0.17*(2.*ang).cos().abs();let mut poly=[(0.,0.);10];
            for (i,p) in poly.iter_mut().enumerate(){let a=-PI*0.5+i as f32*PI/5.;let r=if i%2==0{1.}else{0.43};*p=(xs+5.25*k*r*a.cos(),ys+3.61*r*a.sin());}
            for yy in 5..16{for xx in 45..59{
                let (px,py)=(xx as f32,yy as f32);let mut inside=false;
                for i in 0..10{let (ax,ay)=poly[i];let (bx,by)=poly[(i+1)%10];
                    if (ay>py)!=(by>py)&&px<(bx-ax)*(py-ay)/(by-ay)+ax {inside=!inside;}
                }
                if inside{let l=(0.38+(ys-py)*0.1).clamp(0.,1.);
                    set(grid,xx,yy,2.1,GOLD.mix(IVORY,l).mul(showstar),if (xx+yy)%4==0{b'*'}else{b'#'},0.8*showstar);}
            }}
            set(grid,52,10,2.2,IVORY.mul(showstar),b'*',showstar);
        }
        buf.copy_from_slice(&self.base);
        for (i,g) in grid.iter().enumerate(){if g.ch!=0{
            let x=(i%COLS*6) as i32;let y=(i/COLS*9) as i32;
            if g.glow>0.07 {bloom(buf,x+2,y+4,g.c,g.glow);}
            glyph(buf,x,y,g.ch,g.c);
        }}
        if showstar>0.01 {let strength=showstar*(0.20+0.08*(cycle*4.).cos());aura(buf,310,90,35,GOLD,strength);}
        let greeting=b"HAPPY NEW YEAR";
        for (i,&ch) in greeting.iter().enumerate(){
            let q=sm(12.1+i as f32*0.12,12.48+i as f32*0.12,t)*outro;
            if q>0.{let spacing=13;let x=(W as i32-((greeting.len()-1)as i32*spacing+5))/2+i as i32*spacing;
            let tint=match i%5 {0|1=>IVORY,2=>RED,3=>GOLD,_=>Rgb(94.,213.,150.)};
            glyph(buf,x,76*9,ch,tint.mul(q*0.94));}
        }
        let clock=format!("t {:05.2}s",t); line(buf,W as i32-8-clock.len() as i32*6,7,clock.as_bytes(),Rgb(169.,143.,95.));
        let y=H as i32-18;
        line(buf,12,y,b"NOEL / ASCII",Rgb(95.,115.,125.));
        let status=if paused {b"SPACE: RESUME".as_slice()}else if muted {b"M: SOUND OFF".as_slice()}else{b"M: SOUND ON".as_slice()};
        line(buf,W as i32-12-status.len() as i32*6,y,status,Rgb(123.,137.,139.));
    }
}
fn glyph(buf:&mut[u32],x:i32,y:i32,ch:u8,c:Rgb){let color=c.pack();let shape=font::pattern(ch);
 for (iy,row) in shape.iter().enumerate(){let yy=y+iy as i32;if !(0..H as i32).contains(&yy){continue;}
 for ix in 0..5 {let xx=x+ix;if (row>>(4-ix))&1!=0&&(0..W as i32).contains(&xx){buf[yy as usize*W+xx as usize]=color;}}}}
fn line(buf:&mut[u32],x:i32,y:i32,text:&[u8],c:Rgb){for(i,&ch)in text.iter().enumerate(){glyph(buf,x+i as i32*6,y,ch,c);}}
fn add(buf:&mut[u32],i:usize,c:Rgb,s:f32){let p=buf[i];let r=(((p>>16)&255)as f32+c.0*s).min(255.)as u32;
 let g=(((p>>8)&255)as f32+c.1*s).min(255.)as u32;let b=((p&255)as f32+c.2*s).min(255.)as u32;buf[i]=(r<<16)|(g<<8)|b;}
fn bloom(buf:&mut[u32],x:i32,y:i32,c:Rgb,a:f32){for dy in -5..=5{for dx in -4..=4{let d=(dx*dx+dy*dy)as f32;
 if d<=26.{let (px,py)=(x+dx,y+dy);if (0..W as i32).contains(&px)&&(0..H as i32).contains(&py){add(buf,py as usize*W+px as usize,c,a*0.12*(1.-d/27.));}}}}}
fn aura(buf:&mut[u32],x:i32,y:i32,rad:i32,c:Rgb,a:f32){for dy in -rad..=rad{for dx in -rad..=rad{
 let d=(dx*dx+dy*dy) as f32/(rad*rad) as f32;if d<1. {let(px,py)=(x+dx,y+dy);if(0..W as i32).contains(&px)&&(0..H as i32).contains(&py){add(buf,py as usize*W+px as usize,c,a*(1.-d).powi(3));}}}}}

