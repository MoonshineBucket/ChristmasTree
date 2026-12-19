//! "December Lanterns" — original 12-bar music-box waltz, written for this scene.
//! The loop is synthesized once; note tails and stereo echo wrap across its seam.
use std::f32::consts::TAU;
pub const RATE:usize=44_100;
pub const FRAMES:usize=RATE*24;
const BEAT:f32=2./3.;
fn freq(note:i32)->f32{440.*2f32.powf((note as f32-69.)/12.)}
fn voice(buf:&mut[[f32;2]],start:f32,note:i32,kind:u8,amplitude:f32,pan:f32,length:f32){
    let pos=(start*RATE as f32).round() as usize%FRAMES;let f=freq(note); let dt=1./RATE as f32;
    let n=(length*RATE as f32)as usize;let lr=[((1.-pan)*0.5).sqrt()*amplitude,((1.+pan)*0.5).sqrt()*amplitude];
    let mut at=pos;
    for i in 0..n{let t=i as f32*dt;let p=t*TAU*f;let remaining=length-t;
        let end=(remaining/0.11).clamp(0.,1.);let end=end*end*(3.-2.*end);
        let y=match kind {
            0=>(1.-(-t*145.).exp())*((-t*1.65).exp()*p.sin()+0.40*(-t*3.3).exp()*(p*2.002).sin()
                +0.18*(-t*6.2).exp()*(p*3.993).sin()+0.082*(-t*11.).exp()*(p*5.61).sin()),
            1=>(1.-(-t*63.).exp())*(-t*2.2).exp()*(p.sin()+0.32*(2.*p).sin()+0.11*(3.*p).sin()),
            2=>{let env=(t/0.39).clamp(0.,1.)*(remaining/0.56).clamp(0.,1.);
                env*(0.62*p.sin()+0.26*(p*1.0016+0.2).sin()+0.12*(p*2.).sin())},
            _=>(1.-(-t*190.).exp())*(-t*3.1).exp()*(p.sin()+0.45*(2.76*p).sin()+0.19*(4.08*p).sin())};
        let s=y*end;buf[at][0]+=s*lr[0];buf[at][1]+=s*lr[1];at+=1;if at==FRAMES{at=0;}
    }
}
pub fn render()->Vec<i16>{
    let mut mix=vec![[0f32;2];FRAMES];
    let chords:[[i32;4];12]=[[50,57,62,66],[47,54,59,62],[43,55,59,62],[45,52,61,64],
        [50,57,62,66],[47,54,62,66],[40,55,59,64],[45,57,61,64],
        [43,55,59,62],[42,57,62,66],[45,52,61,64],[50,57,62,66]];
    let melody:&[&[(i32,f32)]]=&[
        &[(74,0.),(78,1.),(81,1.67),(78,2.52)], &[(76,0.),(74,1.5),(71,2.30)],
        &[(74,0.),(79,1.0),(78,1.75),(74,2.5)], &[(73,0.),(76,1.5),(69,2.35)],
        &[(74,0.),(78,0.9),(81,1.55),(86,2.38)], &[(83,0.),(81,1.5),(78,2.25)],
        &[(79,0.),(83,1.),(86,1.76),(83,2.51)], &[(81,0.),(76,1.5),(73,2.4)],
        &[(79,0.),(78,0.82),(74,1.56),(71,2.4)], &[(78,0.),(81,1.2),(74,2.35)],
        &[(73,0.),(76,0.89),(81,1.64),(76,2.5)], &[(74,0.),(69,1.54),(66,2.3)]];
    for (bar,ch) in chords.iter().enumerate(){let t=bar as f32*2.;
        voice(&mut mix,t,ch[0],1,0.143,-0.06,1.48);
        for (i,&n) in ch[1..].iter().enumerate(){voice(&mut mix,t,n,2,0.043,[-0.41,0.15,0.42][i],2.20);}
        for (idx,beat) in [0.51,1.0,1.51,2.0,2.54].iter().enumerate(){
            voice(&mut mix,t+*beat*BEAT,ch[[1,2,3,2,1][idx]]+if idx==2{12}else{0},
                0,if idx==1||idx==3{0.063}else{0.040},[-0.32,0.15,0.48,-0.25,0.25][idx],1.22);
        }
        for (idx,&(n,b)) in melody[bar].iter().enumerate(){
            voice(&mut mix,t+b*BEAT,n,0,if idx==0 {0.227}else{0.188},0.12+0.11*(bar as f32).sin(),2.0);
        }
        if matches!(bar,2|5|8|11){voice(&mut mix,t+1.79,ch[3]+24,3,0.042,-0.47,1.38);}
    }
    let echo1=(0.21*RATE as f32)as usize;let echo2=(0.355*RATE as f32)as usize;let echo3=(0.52*RATE as f32)as usize;
    let mut out=Vec::with_capacity(FRAMES*2);
    for f in 0..FRAMES {for side in 0..2 {
        let v=mix[f][side]+0.136*mix[(f+FRAMES-echo1)%FRAMES][1-side]
            +0.084*mix[(f+FRAMES-echo2)%FRAMES][side]+0.05*mix[(f+FRAMES-echo3)%FRAMES][1-side];
        out.push((31000.*(v*1.62).tanh()) as i16);
    }} out
}
