//! Boot an original test cartridge through the user's unmodified BIOS.
//! cargo run --release --example verify_cartridge -- BIOS.ROM [EXT.ROM]
use msx_lab::{Emulator, Model, cartridge::Cartridge, joystick::Joystick};
fn frames(e: &mut Emulator, n: usize) {
    for _ in 0..n {
        e.frame();
        e.bus.take_audio_samples();
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(!args.is_empty(), "Pass BIOS.ROM [EXT.ROM]");
    let bios = std::fs::read(&args[0]).unwrap();
    let ext = args.get(1).map(|p| std::fs::read(p).unwrap());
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
    for size in [16384, 32768] {
        let mut rom = vec![0; size];
        rom[..4].copy_from_slice(&[b'A', b'B', 0x10, 0x40]);
        // DI; marker in RAM; PSG joystick 1 select; continuously read its pins.
        let code = [
            0xf3, 0x3e, 0x42, 0x32, 0x23, 0xc1, 0x3e, 15, 0xd3, 0xa0, 0x3e, 0x0f, 0xd3, 0xa1, 0x3e,
            14, 0xd3, 0xa0, 0xdb, 0xa2, 0x32, 0x24, 0xc1, 0xc3, 0x22, 0x40,
        ];
        rom[16..16 + code.len()].copy_from_slice(&code);
        e.insert_cartridge(Cartridge::new(rom, format!("original test {size}")).unwrap());
        frames(&mut e, 600);
        assert_eq!(
            e.bus.peek(0xc123),
            0x42,
            "BIOS did not execute cartridge INIT"
        );
        assert_eq!(e.bus.peek(0xc124), 0xff);
        e.bus.joysticks[0] = Joystick {
            up: true,
            trigger_a: true,
            ..Default::default()
        };
        frames(&mut e, 2);
        assert_eq!(
            e.bus.peek(0xc124),
            0xee,
            "cartridge did not observe joystick"
        );
        e.reset();
        frames(&mut e, 600);
        assert_eq!(e.bus.peek(0xc123), 0x42);
        assert_eq!(e.bus.peek(0xc124), 0xff, "reset retained pressed input");
        e.eject_cartridge();
        assert!(e.bus.cartridge.is_none());
        frames(&mut e, 600);
        assert_eq!(e.bus.vdp.screen(), 0, "BASIC text mode after eject");
        println!(
            "{:?}: {size}-byte cartridge BIOS boot, input, reset and eject passed",
            e.bus.model
        );
    }
}
