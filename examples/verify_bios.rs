//! Local integration check with user-supplied ROMs; no BIOS bytes are embedded.
//! cargo run --release --example verify_bios -- BIOS.ROM [EXT.ROM]
use msx_lab::{Emulator, Model};
use std::{io::Write, path::Path};

fn frames(e: &mut Emulator, n: usize) {
    for _ in 0..n {
        e.frame();
        e.bus.take_audio_samples();
    }
}
fn key(c: u8) -> (usize, u8, bool) {
    match c {
        b'A'..=b'Z' => {
            let n = c - b'A' + 22;
            (n as usize / 8, n % 8, false)
        }
        b'0'..=b'7' => (0, c - b'0', false),
        b'8'..=b'9' => (1, c - b'8', false),
        b' ' => (8, 0, false),
        b'\r' => (7, 7, false),
        b':' => (1, 7, true),
        b'"' => (2, 0, true),
        b'(' => (1, 1, true),
        b')' => (0, 0, true),
        b',' => (2, 2, false),
        b'-' => (1, 2, false),
        b'=' => (1, 3, false),
        b'+' => (1, 3, true),
        b'$' => (0, 4, true),
        b';' => (1, 7, false),
        _ => panic!("unsupported test character {}", c as char),
    }
}
fn type_line(e: &mut Emulator, line: &str) {
    for c in line.bytes().chain(*b"\r") {
        let (row, bit, shift) = key(c);
        e.bus.key(6, 0, shift);
        e.bus.key(row, bit, true);
        frames(e, 4);
        e.bus.key(row, bit, false);
        e.bus.key(6, 0, false);
        frames(e, 3);
    }
    frames(e, 30);
}
fn text(e: &Emulator) -> String {
    let cols = if e.bus.vdp.output_dimensions().0 == 512 {
        80
    } else {
        40
    };
    let base = (e.bus.vdp.registers[2] as usize & if cols == 80 { 0x7c } else { 0x7f }) * 1024;
    e.bus.vdp.vram[base..base + cols * 24]
        .chunks(cols)
        .map(|row| {
            row.iter()
                .map(|b| {
                    if (32..127).contains(b) {
                        *b as char
                    } else {
                        ' '
                    }
                })
                .collect::<String>()
                + "\n"
        })
        .collect()
}
fn capture(e: &Emulator, name: &str) {
    std::fs::create_dir_all("captures").unwrap();
    let mut f = std::fs::File::create(Path::new("captures").join(name)).unwrap();
    let (w, h) = e.bus.vdp.output_dimensions();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    for p in e.bus.vdp.render() {
        f.write_all(&[(p >> 16) as u8, (p >> 8) as u8, p as u8])
            .unwrap();
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(!args.is_empty(), "Pass BIOS.ROM [EXT.ROM]");
    let main = std::fs::read(&args[0]).unwrap();
    let sub = args.get(1).map(|p| std::fs::read(p).unwrap());
    let model = if sub.is_some() {
        Model::Msx2
    } else {
        Model::Msx1
    };
    let mut e = Emulator::with_model(model, &main, sub.as_deref()).unwrap();
    frames(&mut e, 600);
    println!("Boot {:?}:\n{}", model, text(&e));
    assert!(text(&e).contains("BASIC"), "BASIC boot not reached");
    capture(
        &e,
        if model == Model::Msx2 {
            "msx2-boot.ppm"
        } else {
            "msx1-boot.ppm"
        },
    );
    type_line(&mut e, "PRINT 2+2");
    println!("Keyboard:\n{}", text(&e));
    type_line(&mut e, "CLS");
    e.bus.joysticks[0] = msx_lab::joystick::Joystick {
        up: true,
        right: true,
        trigger_a: true,
        ..Default::default()
    };
    type_line(&mut e, "PRINT STICK(1);STRIG(1)");
    let output = text(&e);
    assert!(
        output
            .lines()
            .any(|line| line.split_whitespace().collect::<Vec<_>>() == ["2", "-1"]),
        "BIOS joystick: {output}"
    );
    e.bus.joysticks = Default::default();
    if model == Model::Msx2 {
        type_line(&mut e, "WIDTH 80");
        assert_eq!(e.bus.vdp.output_dimensions().0, 512, "WIDTH 80");
        capture(&e, "msx2-text80.ppm");
        for mode in 5..=8 {
            type_line(&mut e, "NEW");
            type_line(&mut e, &format!("10 SCREEN {mode}"));
            type_line(&mut e, "20 LINE (10,10)-(100,100),3,BF");
            type_line(&mut e, "30 PSET (120,120),2");
            type_line(
                &mut e,
                "35 SPRITE$(0)=STRING$(8,255):PUT SPRITE 0,(150,50),15,0",
            );
            type_line(&mut e, "40 GOTO 40");
            type_line(&mut e, "RUN");
            assert_eq!(
                e.bus.vdp.screen(),
                mode,
                "SCREEN command pc={:04x} text={} regs={:?}",
                e.cpu.pc(),
                text(&e),
                &e.bus.vdp.registers[..24]
            );
            let (w, _) = e.bus.vdp.output_dimensions();
            let pixels = e.bus.vdp.render();
            assert_ne!(
                pixels[20 * w + 20],
                pixels[0],
                "SCREEN {mode} LINE rectangle"
            );
            let pixels = e.bus.vdp.render();
            assert_ne!(pixels[120 * w + 120], pixels[0], "PSET {mode}");
            assert_ne!(
                pixels[51 * w + 150 * w / 256],
                pixels[0],
                "PUT SPRITE {mode}"
            );
            capture(&e, &format!("msx2-screen{mode}.ppm"));
            println!("SCREEN {mode}: LINE/PSET pixels verified");
            e.bus.key(6, 1, true);
            e.bus.key(7, 4, true);
            frames(&mut e, 10);
            e.bus.key(6, 1, false);
            e.bus.key(7, 4, false);
            frames(&mut e, 30);
        }
    }
    type_line(&mut e, "SCREEN 0");
    type_line(&mut e, "PLAY \"CDEFGAB\"");
    // Start a sustained note to verify real BIOS PSG writes produce nonzero samples.
    type_line(&mut e, "SOUND 0,254:SOUND 1,0:SOUND 7,62:SOUND 8,15");
    e.frame();
    let samples = e.bus.take_audio_samples();
    assert!(
        samples.iter().any(|s| s.abs() > 0.01),
        "No PSG waveform after SOUND"
    );
    println!("PSG: nonzero waveform; registers={:?}", e.bus.psg.registers);
}
