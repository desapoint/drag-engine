use drag_engine::{audio::Audio,career_car,progression::{Campaign,PARTS},race::{Action,Phase,Race,ResultSlip,TICK_HZ}};
fn timed_pass(seed:u32,c:&Campaign,early:bool)->ResultSlip {
    let car=career_car(c);
    let mut race=Race::new(seed,car,c.rival_et(),c.surface_grip());
    let mut f=race.step(Action::Stage);
    let mut after=0;
    for _ in 0..TICK_HZ*98 {
        let action=if early&&f.phase==Phase::Staged {Action::Launch}
            else if f.phase==Phase::Staged&&f.green {
                after+=1;if after==15{Action::Launch}else{Action::None}
            } else if f.phase==Phase::Racing&&f.gear<6&&f.rpm>=car.redline*0.858 {Action::Shift}
            else{Action::None};
        f=race.step(action);
        if let Some(result)=f.result {return result;}
    }
    panic!("bounded race never ended");
}
fn bench(trials:u32) {
    for car in 0..2 {
        let mut cleared=0;
        let mut deaths=[0u32;24];
        for i in 0..trials {
            let seed=123+101*i;
            let mut c=Campaign::new(seed,car);
            loop {
                if c.state==4 {assert!(c.choose_branch(i%2));}
                let r=timed_pass(seed^c.round,&c,false);
                let round=c.round as usize;
                assert!(c.report(r.won,r.et));
                if c.state==3 {cleared+=1;break;}
                if c.state==2 {deaths[round]+=1;break;}
                let pick=c.offers().into_iter().enumerate().max_by(|(_,a),(_,b)|{
                    let score=|k:u32|{let p=PARTS[k as usize].1;p[0]+0.35*p[1]+0.35*p[3]};
                    score(*a).total_cmp(&score(*b))
                }).unwrap().0;
                assert!(c.draft(pick as u32));
            }
        }
        println!("{}: {cleared}/{trials} clears (clean driver, performance-first draft; forks alternate by seed)",drag_engine::CARS[car as usize].name);
        for (round,n) in deaths.into_iter().enumerate() {if n>0 {println!("  stopped at round {}: {n}",round+1);}}
    }
}
fn wav(path:&str,kind:u32) -> std::io::Result<()> {
    let sr=48000u32;let mut a=Audio::new(sr,kind);let mut pcm=Vec::with_capacity((sr*4)as usize*2);
    for i in 0..4*sr {
      if i%240==0 {
        let rpm=if kind==0{3000.0}else{1500.0};
        a.update(rpm,0.72,0.,true,0);
      }
      let v=(a.sample().clamp(-1.,1.)*32767.).round() as i16;pcm.extend(v.to_le_bytes());
    }
    let n=pcm.len() as u32;let mut out=b"RIFF".to_vec();out.extend((36+n).to_le_bytes());out.extend(b"WAVEfmt ");out.extend(16u32.to_le_bytes());out.extend(1u16.to_le_bytes());out.extend(1u16.to_le_bytes());out.extend(sr.to_le_bytes());out.extend((sr*2).to_le_bytes());out.extend(2u16.to_le_bytes());out.extend(16u16.to_le_bytes());out.extend(b"data");out.extend(n.to_le_bytes());out.extend(pcm);std::fs::write(path,out)
}
fn main(){
    let args:Vec<_>=std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("bench")=>bench(args.get(2).and_then(|s|s.parse::<u32>().ok()).unwrap_or(48).clamp(1,1000)),
        Some("wav") if args.len()==4=>wav(&args[3],args[2].parse().expect("engine 0 or 1")).expect("WAV export"),
        Some("civic-ab") if args.len()==3 => {
            let r = drag_engine::civic::export(std::path::Path::new(&args[2])).expect("Civic A/B export");
            println!("Civic EK fixture: {:.3} s green to finish, {:.3} s after launch, reaction {:.3} s, trap {:.1} km/h, {} clean shifts",
                r.et, r.et-r.reaction, r.reaction, r.trap * 3.6, r.clean_shifts);
            println!("Both exhausts rendered on the same telemetry; A then B, separated by 1 s.");
        }
        Some("check")=> {
            let c=Campaign::new(123,0);let r=timed_pass(123,&c,false);
            assert!(r.won);assert_eq!(timed_pass(123,&c,false),r);
            assert_eq!(timed_pass(123,&c,true).foul,1);
            println!("Deterministic opener: {:.3} s, {} clean shifts",r.et,r.clean_shifts);
        }
        _=>println!("Drag Engine · native tools\n  drag-engine check\n  drag-engine bench [trials]\n  drag-engine civic-ab <output-directory>\n  drag-engine wav <0:I4|1:V8> <output.wav>\nSee README for the browser cockpit."),
    }
}
