//! Local gameplay smoke capture: BIOS.ROM GAME.ROM [EXT.ROM] [--extra-frames N].
//! Sends Space, joystick fire, Enter and right+fire. Visual inspection is required.
use msx_lab::{Emulator, Model, cartridge::Cartridge, joystick::Joystick};
use std::io::Write;
fn frames(e: &mut Emulator, n: usize) {
    for _ in 0..n {
        e.frame();
        e.bus.take_audio_samples();
    }
}
fn main() {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let extra_frames = if let Some(i) = args.iter().position(|a| a == "--extra-frames") {
        let n = args
            .get(i + 1)
            .expect("--extra-frames N")
            .parse::<usize>()
            .expect("Invalid extra frame count");
        args.drain(i..i + 2);
        n
    } else {
        0
    };
    assert!(args.len() >= 2, "BIOS.ROM GAME.ROM [EXT.ROM]");
    let bios = std::fs::read(&args[0]).unwrap();
    let ext = args.get(2).map(|p| std::fs::read(p).unwrap());
    let mut e = Emulator::with_model(
        if ext.is_some() {
            Model::Msx2
        } else {
            Model::Msx1
        },
        &bios,
        ext.as_deref(),
    )
    .unwrap();
    e.insert_cartridge(Cartridge::from_file(std::path::Path::new(&args[1])).unwrap());
    println!("mapper={}", e.bus.cartridge.as_ref().unwrap().mapper());
    let stem = std::path::Path::new(&args[1])
        .file_stem()
        .unwrap()
        .to_string_lossy();
    frames(&mut e, 900);
    capture(&e, &stem, "title");
    e.bus.key(8, 0, true); // Space: most Konami title menus use keyboard start.
    frames(&mut e, 8);
    e.bus.key(8, 0, false);
    frames(&mut e, 180);
    e.bus.joysticks[0].trigger_a = true;
    frames(&mut e, 6);
    e.bus.joysticks[0] = Joystick::default();
    frames(&mut e, 120);
    e.bus.key(7, 7, true); // Enter: accept game/character selection.
    frames(&mut e, 8);
    e.bus.key(7, 7, false);
    frames(&mut e, 180);
    e.bus.joysticks[0] = Joystick {
        right: true,
        trigger_a: true,
        ..Default::default()
    };
    frames(&mut e, 90);
    e.bus.joysticks[0] = Joystick::default();
    capture(&e, &stem, "play");
    e.bus.key(8, 0, true);
    frames(&mut e, 8);
    e.bus.key(8, 0, false);
    frames(&mut e, 600);
    capture(&e, &stem, "later");
    let mut remaining = extra_frames;
    while remaining > 0 {
        let count = remaining.min(60);
        frames(&mut e, count);
        remaining -= count;
        capture(&e, &stem, &format!("frame-{}", e.frames));
    }
    if let Some(scc) = e.bus.cartridge.as_ref().and_then(|c| c.scc.as_ref()) {
        println!("SCC peak since boot={:.6}", scc.peak());
    }
}
fn capture(e: &Emulator, stem: &str, stage: &str) {
    std::fs::create_dir_all("captures").unwrap();
    let path = format!("captures/{stem}-{:?}-{stage}.ppm", e.bus.model);
    let mut f = std::fs::File::create(&path).unwrap();
    let (w, h) = e.bus.vdp.output_dimensions();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    for p in e.bus.vdp.render() {
        f.write_all(&[(p >> 16) as u8, (p >> 8) as u8, p as u8])
            .unwrap();
    }
    println!("{path}: frame={} pc={:04X}", e.frames, e.cpu.pc());
    println!(
        "screen={} regs={:02X?}",
        e.bus.vdp.screen(),
        &e.bus.vdp.registers[..24]
    );
    let pixels = e.bus.vdp.render();
    let active_body = pixels[..w * h.saturating_sub(24)]
        .iter()
        .filter(|&&p| p != 0)
        .count();
    println!("nonblack_body_pixels={active_body}");
}
