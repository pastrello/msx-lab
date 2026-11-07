//! Original generated MegaROM fixtures, booted through a locally supplied BIOS.
//! BIOS.ROM [EXT.ROM]. No vendor ROMs are included.
use msx_lab::{
    Emulator, Model,
    cartridge::{Cartridge, Mapper},
};
fn store(code: &mut Vec<u8>, address: u16, value: u8) {
    code.extend_from_slice(&[0x3e, value, 0x32, address as u8, (address >> 8) as u8]);
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(!args.is_empty(), "BIOS.ROM [EXT.ROM]");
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
    for (mapper, register, expected) in [
        (Mapper::Ascii8, 0x7000, 4),
        (Mapper::Ascii16, 0x7000, 8),
        (Mapper::Konami, 0x8000, 4),
        (Mapper::KonamiScc, 0x9000, 4),
    ] {
        let mut rom: Vec<u8> = (0..131072).map(|i| (i / 8192) as u8).collect();
        rom[..16].fill(0);
        rom[..4].copy_from_slice(&[b'A', b'B', 0x10, 0x40]);
        // DI; select primary slot 1 in page 2, preserving BIOS/RAM pages.
        let mut code = vec![0xf3, 0xdb, 0xa8, 0xe6, 0xcf, 0xf6, 0x10, 0xd3, 0xa8];
        store(&mut code, register, 4);
        code.extend_from_slice(&[0x3a, 2, 0x80, 0x32, 0x25, 0xc1]); // bank marker -> RAM
        if mapper == Mapper::KonamiScc {
            store(&mut code, 0x9000, 63);
            for i in 0..32 {
                store(&mut code, 0x9800 + i, if i < 16 { 127 } else { 128 });
            }
            for (a, v) in [
                (0x988a, 15),
                (0x9880, 100),
                (0x9881, 0),
                (0x988f, 1),
                (0x9000, 2),
            ] {
                store(&mut code, a, v);
            }
        }
        store(&mut code, 0xc123, 0x42);
        let loop_address = 0x4010 + code.len() as u16;
        code.extend_from_slice(&[0xc3, loop_address as u8, (loop_address >> 8) as u8]);
        rom[16..16 + code.len()].copy_from_slice(&code);
        e.insert_cartridge(
            Cartridge::with_mapper(rom, "original mapper test".into(), mapper).unwrap(),
        );
        for _ in 0..2 {
            for _ in 0..600 {
                e.frame();
                e.bus.take_audio_samples();
            }
            assert_eq!(e.bus.peek(0xc123), 0x42, "INIT did not finish: {mapper}");
            assert_eq!(e.bus.peek(0xc125), expected, "bank switch: {mapper}");
            if let Some(scc) = e.bus.cartridge.as_ref().and_then(|c| c.scc.as_ref()) {
                assert!(scc.peak() > 0.03);
            }
            e.reset();
        }
        println!(
            "{:?}: {mapper} BIOS boot, bank switch, reset and audio checks passed",
            e.bus.model
        );
    }
}
