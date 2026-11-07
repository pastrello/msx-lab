//! Optional MSX2 local-ROM check: BIOS.ROM Salamander.ROM EXT.ROM.
//! Exercises the same initial input as smoke_game, then F5 and keyboard controls.
//! Captures require visual inspection; this does not certify complete gameplay.
use msx_lab::{
    Emulator, Model,
    cartridge::{Cartridge, Mapper},
    joystick::Joystick,
};
use std::io::Write;

fn frames(e: &mut Emulator, n: usize) {
    for _ in 0..n {
        e.frame();
        e.bus.take_audio_samples();
    }
}
fn key(e: &mut Emulator, row: usize, bit: u8) {
    e.bus.key(row, bit, true);
    frames(e, 8);
    e.bus.key(row, bit, false);
}
fn capture(e: &Emulator, stage: &str) -> Vec<u32> {
    std::fs::create_dir_all("captures").unwrap();
    let path = format!("captures/salamander-check-{:?}-{stage}.ppm", e.bus.model);
    let mut file = std::fs::File::create(&path).unwrap();
    let (w, h) = e.bus.vdp.output_dimensions();
    let pixels = e.bus.vdp.render();
    write!(file, "P6\n{w} {h}\n255\n").unwrap();
    for &p in &pixels {
        file.write_all(&[(p >> 16) as u8, (p >> 8) as u8, p as u8])
            .unwrap();
    }
    println!("{path}: frame={} pc={:04X}", e.frames, e.cpu.pc());
    pixels
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 3, "MSX2 BIOS.ROM Salamander.ROM EXT.ROM");
    let bios = std::fs::read(&args[0]).unwrap();
    let ext = std::fs::read(&args[2]).unwrap();
    let mut e = Emulator::with_model(Model::Msx2, &bios, Some(&ext)).unwrap();
    let cart = Cartridge::from_file(std::path::Path::new(&args[1])).unwrap();
    assert_eq!(
        cart.mapper(),
        Mapper::KonamiScc,
        "This check expects the SCC Salamander ROM"
    );
    e.insert_cartridge(cart);
    frames(&mut e, 900);
    key(&mut e, 8, 0);
    frames(&mut e, 180);
    e.bus.joysticks[0].trigger_a = true;
    frames(&mut e, 6);
    e.bus.joysticks[0] = Joystick::default();
    frames(&mut e, 120);
    key(&mut e, 7, 7);
    frames(&mut e, 180);
    e.bus.joysticks[0] = Joystick {
        right: true,
        trigger_a: true,
        ..Default::default()
    };
    frames(&mut e, 90);
    e.bus.joysticks[0] = Joystick::default();
    key(&mut e, 8, 0);
    frames(&mut e, 1800);
    let game_over = capture(&e, "game-over");
    key(&mut e, 7, 1); // F5, as offered by the game's continue screen.
    frames(&mut e, 600);
    let resumed = capture(&e, "continued");
    assert!(resumed != game_over, "F5 did not change the screen");
    // A short horizontal move during the beginning of the resumed stage.
    e.bus.key(8, 7, true); // Right, with Space for fire.
    e.bus.key(8, 0, true);
    frames(&mut e, 20);
    let moving = capture(&e, "right-fire");
    assert!(
        moving != resumed,
        "No visible progression with keyboard input"
    );
    e.bus.key(8, 7, false);
    e.bus.key(8, 4, true);
    frames(&mut e, 20);
    capture(&e, "left-fire");
    e.bus.joysticks[0] = Joystick::default();
    e.bus.key(8, 4, false);
    e.bus.key(8, 0, false);
    frames(&mut e, 180);
    capture(&e, "after-input");
    let peak = e
        .bus
        .cartridge
        .as_ref()
        .unwrap()
        .scc
        .as_ref()
        .unwrap()
        .peak();
    assert!(peak > 0.01, "SCC produced no significant output");
    println!(
        "{:?}: input/continue progression and SCC generation checked; peak={peak:.6}. Inspect captures for visual correctness.",
        e.bus.model
    );
}
