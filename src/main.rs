#![cfg_attr(all(windows,not(test)), windows_subsystem="windows")]
mod font;
mod scene;
mod score;
#[cfg(windows)]mod winaudio;
#[cfg(windows)]mod windows;
use std::io::{self,Write,BufWriter};
use std::path::Path;
fn frame(t:f32,path:&Path)->io::Result<()>{
    let mut scene=scene::Scene::new();let mut b=vec![0;scene::W*scene::H];scene.render(t,false,false,&mut b);
    let mut out=BufWriter::new(std::fs::File::create(path)?);write!(out,"P6\n{} {}\n255\n",scene::W,scene::H)?;
    for v in b {out.write_all(&[(v>>16)as u8,(v>>8)as u8,v as u8])?;}out.flush()
}
fn wave(path:&Path)->io::Result<()>{
    let pcm=score::render();let mut out=BufWriter::new(std::fs::File::create(path)?);let n=pcm.len()as u32*2;
    out.write_all(b"RIFF")?;out.write_all(&(36+n).to_le_bytes())?;out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;out.write_all(&1u16.to_le_bytes())?;out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&(score::RATE as u32).to_le_bytes())?;out.write_all(&(score::RATE as u32*4).to_le_bytes())?;
    out.write_all(&4u16.to_le_bytes())?;out.write_all(&16u16.to_le_bytes())?;out.write_all(b"data")?;
    out.write_all(&n.to_le_bytes())?;for s in pcm{out.write_all(&s.to_le_bytes())?;}out.flush()
}
fn main(){
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    if args.len()==3 && args[0]=="--frame" {
        if let Ok(t)=args[1].to_string_lossy().parse::<f32>() {
            if t.is_finite()&&frame(t,Path::new(&args[2])).is_ok(){return;}
        } std::process::exit(2)
    }
    if args.len()==2 && args[0]=="--wav"{if wave(Path::new(&args[1])).is_err(){std::process::exit(2)} return;}
    #[cfg(windows)] {
        let smoke=if args.len()==2 && args[0]=="--smoke"{Some(args[1].clone().into())}else{None};
        if !windows::run(smoke){std::process::exit(1);}
    }
    #[cfg(not(windows))] {eprintln!("ChristmasTree is a Windows application. Offline QA: --frame <seconds> <file.ppm> or --wav <file.wav>.");}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn render_is_periodic_and_deterministic(){
        let mut s=scene::Scene::new();let mut a=vec![0;scene::W*scene::H];let mut b=a.clone();
        s.render(18.,false,false,&mut a);s.render(42.,false,false,&mut b);assert_eq!(a,b);
        s.render(18.,false,false,&mut b);assert_eq!(a,b);
    }
    #[test]fn intro_reveal_and_colour(){
        let mut s=scene::Scene::new();let mut a=vec![0;scene::W*scene::H];
        let counts=|b:&[u32]|b.iter().filter(|&&c|{let r=(c>>16)&255;let g=(c>>8)&255;g>60&&g>r*13/10}).count();
        s.render(0.,false,false,&mut a);let intro=counts(&a);s.render(4.,false,false,&mut a);let grown=counts(&a);
        s.render(17.,false,false,&mut a);let done=counts(&a);
        assert!(grown>intro+300 && done>intro+1500);
        let red=a.iter().filter(|&&c|((c>>16)&255)>130 && ((c>>8)&255)<115).count();
        assert!(red>200);s.render(24.,false,false,&mut a);assert_eq!(intro,counts(&a));
    }
    #[test]fn stereo_score_is_a_smooth_loop(){
        let s=score::render();assert_eq!(s.len(),score::FRAMES*2);
        let peak=s.iter().map(|&v|(v as i32).abs()).max().unwrap();assert!((3000..32000).contains(&peak));
        assert!(s.chunks_exact(2).any(|p|(p[0]as i32-p[1]as i32).abs()>100));
        for i in [0,1] {assert!((s[i] as i32-s[s.len()-2+i]as i32).abs()<2500);}
    }
    #[test]fn muted_scene_changes_only_status(){
        let mut a=vec![0;scene::W*scene::H];let mut b=a.clone();let mut s=scene::Scene::new();
        s.render(15.,false,false,&mut a);s.render(15.,true,false,&mut b);
        assert_eq!(a[..scene::W*(scene::H-18)],b[..scene::W*(scene::H-18)]);assert_ne!(a,b);
    }
}
