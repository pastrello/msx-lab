use msx_lab::{Emulator, Model, cartridge::Cartridge, joystick::Joystick};
use std::{fs, io::Write};
fn frames(e: &mut Emulator, count: usize) -> bool {
    let mut sound = false;
    for _ in 0..count {
        e.frame();
        sound |= e.bus.take_audio_samples().iter().any(|v| v.abs() > 0.001);
    }
    sound
}
fn capture(e: &Emulator, path: &str) {
    let (w, h) = e.bus.vdp.output_dimensions();
    let mut f = fs::File::create(path).unwrap();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    for p in e.bus.vdp.render() {
        f.write_all(&[(p >> 16) as u8, (p >> 8) as u8, p as u8])
            .unwrap();
    }
}
fn start(e: &mut Emulator) {
    e.bus.joysticks[0] = Joystick::default();
    frames(e, 6);
    e.bus.joysticks[0].trigger_a = true;
    frames(e, 12);
    e.bus.joysticks[0].trigger_a = false;
    frames(e, 6);
    assert_eq!(e.bus.peek(0xc001), 1, "start game");
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    assert!(a.len() >= 3, "usage: ROM BIOS OUTPUT_PREFIX [SUBROM]");
    let bios = fs::read(&a[1]).unwrap();
    let ext = a.get(3).map(|p| fs::read(p).unwrap());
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
    let rom = fs::read(&a[0]).unwrap();
    assert_eq!(rom.len(), 16384);
    assert_eq!(&rom[0..2], b"AB");
    e.insert_cartridge(Cartridge::new(rom, "Ultimo Sinal".into()).unwrap());
    frames(&mut e, 600);
    println!(
        "boot {:?} marker={:02x} state={} pc={:04x} screen={}",
        e.bus.model,
        e.bus.peek(0xc000),
        e.bus.peek(0xc001),
        e.cpu.pc(),
        e.bus.vdp.screen()
    );
    assert_eq!(e.bus.peek(0xc000), 0xa5, "cartridge boot marker");
    assert_eq!(e.bus.peek(0xc001), 0, "title screen");
    assert_eq!(e.bus.vdp.screen(), 2);
    capture(&e, &format!("{}-title.ppm", a[2]));
    start(&mut e);
    let x = e.bus.peek(0xc002);
    e.bus.joysticks[0].left = true;
    frames(&mut e, 10);
    assert!(e.bus.peek(0xc002) < x, "joystick left");
    frames(&mut e, 180);
    assert_eq!(e.bus.peek(0xc002), 4, "left bound");
    e.bus.joysticks[0].left = false;
    e.bus.key(8, 7, true);
    frames(&mut e, 12);
    e.bus.key(8, 7, false);
    assert!(e.bus.peek(0xc002) > 4, "keyboard right");
    let row = e.bus.peek(0xc00c);
    e.bus.joysticks[0].trigger_a = true;
    assert!(frames(&mut e, 30), "PSG output");
    assert_ne!(e.bus.peek(0xc00c), row, "terrain scroll");
    e.bus.joysticks[0].trigger_b = true;
    frames(&mut e, 4);
    assert_ne!(e.bus.peek(0xc009), 255, "bomb button B");
    capture(&e, &format!("{}-game.ppm", a[2]));
    e.bus.joysticks[0] = Joystick::default();
    // Controlled RAM fixtures exercise rare collisions and defeat/restart.
    // Boot, movement and projectile controls above use only normal input.
    e.bus.poke(0xc007, 80);
    e.bus.poke(0xc006, 100);
    e.bus.poke(0xc004, 100);
    e.bus.poke(0xc005, 75);
    let score = e.bus.peek(0xc00e);
    frames(&mut e, 2);
    assert!(e.bus.peek(0xc00e) > score, "air collision awards score");
    e.bus.poke(0xc009, 80);
    e.bus.poke(0xc008, 176);
    e.bus.poke(0xc010, 72);
    let score = e.bus.peek(0xc00e);
    frames(&mut e, 2);
    assert!(e.bus.peek(0xc00e) > score, "ground collision awards score");
    assert_eq!(e.bus.peek(0xc010), 255, "ground target removed");
    // Repeat defeat/restart to catch state and stack lifecycle regressions.
    for _ in 0..4 {
        e.bus.poke(0xc00d, 1);
        e.bus.poke(0xc00f, 0);
        e.bus.poke(0xc004, e.bus.peek(0xc002));
        e.bus.poke(0xc005, e.bus.peek(0xc003) - 1);
        frames(&mut e, 4);
        assert_eq!(e.bus.peek(0xc001), 2, "game over");
        start(&mut e);
        assert_eq!(e.bus.peek(0xc00d), 3, "lives reset");
    }
    // Complete a full mission using only normal movement and elapsed time.
    e.bus.joysticks[0].left = true;
    frames(&mut e, 180);
    e.bus.joysticks[0].left = false;
    frames(&mut e, 1900);
    assert_eq!(e.bus.peek(0xc001), 3, "mission completion after 1800 ticks");
    capture(&e, &format!("{}-end.ppm", a[2]));
    start(&mut e);
    println!(
        "PASS: boot, title, joystick, keyboard, bounds, scroll, PSG, shot/bomb, collisions, four restarts, ending ({:?})",
        e.bus.model
    );
}
