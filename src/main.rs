#![cfg_attr(
    all(windows, feature = "desktop", not(feature = "console")),
    windows_subsystem = "windows"
)]

use msx_lab::{Emulator, Model, demo};
use std::{io::Write, path::PathBuf};
#[cfg(feature = "desktop")]
mod audio;
#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod gamepad;
#[cfg(feature = "desktop")]
mod ram_window;
mod settings;

#[derive(Default, Debug)]
struct Options {
    config: Option<PathBuf>,
    demo: bool,
    model_explicit: bool,
    rom: Option<PathBuf>,
    cart: Option<PathBuf>,
    mapper: msx_lab::cartridge::Mapper,
    no_joystick_keys: bool,
    no_gamepad: bool,
    list_gamepads: bool,
    subrom: Option<PathBuf>,
    model: Model,
    mute: bool,
    headless: bool,
    ram_tool: bool,
    frames: Option<u64>,
    capture: Option<PathBuf>,
    scale: usize,
}
fn options(args: impl IntoIterator<Item = String>) -> Result<Option<Options>, String> {
    let mut args = args.into_iter();
    let mut o = Options {
        scale: 3,
        ..Default::default()
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "MSX Lab 0.5.2 - experimental MSX1/MSX2\n\nmsx-lab [--machine msx1|msx2] [--rom BIOS.rom --subrom EXT.rom | --demo]\n        [--cart GAME.rom --mapper auto|plain|ascii8|ascii16|konami|konami-scc]\n        [--scale 1|2|3|4] [--mute] [--ram-tool]\n        [--headless --frames N] [--capture screen.ppm]\n        [--no-joystick-keys] [--no-gamepad] [--list-gamepads] [--config PATH]\n\nBIOS paths are remembered in msx-lab.ini beside the executable. --demo bypasses saved BIOS.\nMSX2 needs a 32 KiB BIOS + 16 KiB SUB-ROM (except original demo).\nCartridges: plain 16/32 KiB, ASCII8/16, Konami and SCC; requires --rom or a saved BIOS.\nAuto mapper is heuristic; override manually if necessary.\nJoystick 1: arrows + Z/X; gamepads: D-pad/left stick + South/East.\nDesktop: F6 pause, F7 reset, F8 speed, F9 mute, F10 joystick keys, F11 RAM search/editor, F12 quit.\nNo SRAM variants, SCC+, disk or tape support yet."
                );
                return Ok(None);
            }
            "--rom" => o.rom = Some(args.next().ok_or("--rom requires a path")?.into()),
            "--config" => o.config = Some(args.next().ok_or("--config requires a path")?.into()),
            "--cart" => o.cart = Some(args.next().ok_or("--cart requires a path")?.into()),
            "--mapper" => o.mapper = args.next().ok_or("--mapper requires a type")?.parse()?,
            "--no-joystick-keys" => o.no_joystick_keys = true,
            "--no-gamepad" => o.no_gamepad = true,
            "--list-gamepads" => o.list_gamepads = true,
            "--subrom" => o.subrom = Some(args.next().ok_or("--subrom requires a path")?.into()),
            "--machine" => {
                o.model_explicit = true;
                o.model = match args.next().as_deref() {
                    Some("msx1") => Model::Msx1,
                    Some("msx2") => Model::Msx2,
                    _ => return Err("--machine requires msx1 or msx2".into()),
                }
            }
            "--mute" => o.mute = true,
            "--demo" => o.demo = true,
            "--headless" => o.headless = true,
            "--ram-tool" => o.ram_tool = true,
            "--frames" => {
                let n = args
                    .next()
                    .ok_or("--frames requires a count")?
                    .parse::<u64>()
                    .map_err(|_| "Invalid frame count")?;
                if n == 0 {
                    return Err("Frame count must be positive".into());
                }
                o.frames = Some(n);
            }
            "--scale" => {
                o.scale = args
                    .next()
                    .ok_or("--scale requires 1, 2, 3 or 4")?
                    .parse()
                    .map_err(|_| "Invalid scale")?;
                if !(1..=4).contains(&o.scale) {
                    return Err("Scale must be 1, 2, 3 or 4".into());
                }
            }
            "--capture" => {
                o.capture = Some(args.next().ok_or("--capture requires a .ppm path")?.into())
            }
            _ => return Err(format!("Unknown argument: {arg}; use --help")),
        }
    }
    if o.demo && (o.rom.is_some() || o.subrom.is_some() || o.cart.is_some()) {
        return Err("Choose --rom or --demo".into());
    }
    if o.mapper != msx_lab::cartridge::Mapper::Auto && o.cart.is_none() {
        return Err("--mapper requires --cart".into());
    }
    if o.subrom.is_some() && (o.model != Model::Msx2 || o.rom.is_none()) {
        return Err("--subrom requires --machine msx2 and --rom".into());
    }
    if o.model == Model::Msx2 && o.rom.is_some() && o.subrom.is_none() {
        return Err("MSX2 requires --subrom EXT.rom".into());
    }
    if o.ram_tool && o.headless {
        return Err("--ram-tool requires the desktop window; remove --headless".into());
    }
    if o.headless && o.frames.is_none() {
        o.frames = Some(60);
    }
    Ok(Some(o))
}
fn resolve_bios(o: &mut Options, saved: &settings::Settings) -> Result<bool, String> {
    let from_saved = !o.demo && o.rom.is_none();
    if from_saved {
        if !o.model_explicit {
            o.model = saved.model;
        }
        (o.rom, o.subrom) = saved.paths(o.model);
        if o.model == Model::Msx2 && o.rom.is_some() && o.subrom.is_none() {
            return Err("Saved MSX2 profile needs BIOS + EXT; configure both files again".into());
        }
    }
    if o.cart.is_some() && o.rom.is_none() {
        return Err("--cart requires --rom or a saved BIOS for this model".into());
    }
    Ok(from_saved && o.rom.is_some())
}
fn capture(path: &std::path::Path, emu: &Emulator) -> Result<(), String> {
    let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let (width, height) = emu.bus.vdp.output_dimensions();
    write!(file, "P6\n{width} {height}\n255\n").map_err(|e| e.to_string())?;
    let pixels = emu.bus.vdp.render();
    let bytes: Vec<u8> = pixels
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect();
    file.write_all(&bytes).map_err(|e| e.to_string())
}
fn run() -> Result<(), String> {
    let Some(mut o) = options(std::env::args().skip(1))? else {
        return Ok(());
    };
    if o.list_gamepads {
        #[cfg(feature = "desktop")]
        {
            let pads = gamepad::Gamepads::new()?;
            let names = pads.names();
            if names.is_empty() {
                println!("Nenhum controle conectado.");
            } else {
                for name in names {
                    println!("{name}");
                }
            }
            return Ok(());
        }
        #[cfg(not(feature = "desktop"))]
        return Err("This build has no gamepad frontend".into());
    }
    let config_path = o.config.clone().map_or_else(
        || {
            std::env::current_exe()
                .map(|p| p.with_file_name("msx-lab.ini"))
                .map_err(|e| e.to_string())
        },
        Ok,
    )?;
    let mut saved = settings::Settings::load(&config_path)?;
    let from_saved = resolve_bios(&mut o, &saved)?;
    let loaded = if let Some(main) = &o.rom {
        settings::load_bios(o.model, main, o.subrom.as_deref())
    } else {
        demo_machine(o.model)
    };
    let mut emu = match loaded {
        Ok(emu) => emu,
        Err(e) if from_saved && !o.headless && o.cart.is_none() => {
            eprintln!("BIOS salva indisponivel: {e}. Configure novamente pelo menu.");
            #[cfg(all(windows, feature = "desktop"))]
            rfd::MessageDialog::new()
                .set_title("BIOS salva indisponivel")
                .set_description(format!(
                    "{e}\n\nA demo sera aberta. Configure as BIOS novamente no menu Maquina."
                ))
                .set_level(rfd::MessageLevel::Warning)
                .show();
            o.rom = None;
            o.subrom = None;
            demo_machine(o.model)?
        }
        Err(e) => return Err(e),
    };
    if let Some(path) = &o.cart {
        let cart = msx_lab::cartridge::Cartridge::from_file_with_mapper(path, o.mapper)?;
        println!(
            "cart={} mapper={} bytes={}",
            cart.name,
            cart.mapper(),
            cart.size()
        );
        emu.insert_cartridge(cart);
    }
    if let Some(main) = &o.rom {
        saved.remember(o.model, main, o.subrom.as_deref())?;
        if let Err(e) = saved.save(&config_path) {
            eprintln!("Nao foi possivel salvar BIOS: {e}");
        }
    }
    if o.headless {
        for _ in 0..o.frames.unwrap() {
            emu.frame();
            emu.bus.take_audio_samples();
        }
    } else {
        #[cfg(feature = "desktop")]
        desktop::run(&mut emu, &o, &mut saved, &config_path)?;
        #[cfg(not(feature = "desktop"))]
        return Err("This build has no desktop frontend; use --headless".into());
    }
    if let Some(path) = &o.capture {
        capture(path, &emu)?;
    }
    println!(
        "frames={} cpu_cycles={} pc={:04X} vdp_mode_regs={:02X}/{:02X}",
        emu.frames,
        emu.cpu.cycle_count(),
        emu.cpu.pc(),
        emu.bus.vdp.registers[0],
        emu.bus.vdp.registers[1]
    );
    Ok(())
}
fn demo_machine(model: Model) -> Result<Emulator, String> {
    if model == Model::Msx2 {
        Emulator::with_model(model, &demo::msx2_rom(), Some(&vec![0; 16384]))
    } else {
        Emulator::new(&demo::rom())
    }
}
fn main() {
    if let Err(e) = run() {
        #[cfg(all(windows, feature = "desktop", not(feature = "console")))]
        rfd::MessageDialog::new()
            .set_title("MSX Lab - erro")
            .set_description(&e)
            .set_level(rfd::MessageLevel::Error)
            .show();
        eprintln!("MSX Lab: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cli_validation() {
        assert!(options(["--ram-tool", "--headless"].map(String::from)).is_err());
        assert!(
            options(["--ram-tool"].map(String::from))
                .unwrap()
                .unwrap()
                .ram_tool
        );
        assert!(options(["--scale", "5"].map(String::from)).is_err());
        assert!(options(["--rom", "a", "--demo"].map(String::from)).is_err());
        assert!(options(["--frames", "0"].map(String::from)).is_err());
        let mut without_bios = options(["--cart", "game.rom"].map(String::from))
            .unwrap()
            .unwrap();
        assert!(resolve_bios(&mut without_bios, &settings::Settings::default()).is_err());
        assert!(options(["--rom", "bios.rom", "--cart"].map(String::from)).is_err());
        assert!(options(["--mapper", "ascii8"].map(String::from)).is_err());
        assert!(options(["--mapper", "unknown"].map(String::from)).is_err());
        assert!(options(["--mapper"].map(String::from)).is_err());
        let forced = options(
            [
                "--rom",
                "bios.rom",
                "--cart",
                "game.rom",
                "--mapper",
                "konami-scc",
            ]
            .map(String::from),
        )
        .unwrap()
        .unwrap();
        assert_eq!(forced.mapper, msx_lab::cartridge::Mapper::KonamiScc);
        let cart = options(["--rom", "bios.rom", "--cart", "game.rom"].map(String::from))
            .unwrap()
            .unwrap();
        assert_eq!(cart.cart, Some("game.rom".into()));
        assert_eq!(
            options(["--headless".into()]).unwrap().unwrap().frames,
            Some(60)
        );
    }
    #[test]
    fn saved_bios_precedence_and_demo_override() {
        let saved = settings::Settings {
            model: Model::Msx2,
            msx1: Some("one.rom".into()),
            msx2: Some("two.rom".into()),
            ext: Some("ext.rom".into()),
        };
        for (args, model, rom) in [
            (vec![], Model::Msx2, Some("two.rom")),
            (vec!["--cart", "game.rom"], Model::Msx2, Some("two.rom")),
            (vec!["--machine", "msx1"], Model::Msx1, Some("one.rom")),
            (
                vec!["--rom", "override.rom"],
                Model::Msx1,
                Some("override.rom"),
            ),
            (vec!["--demo"], Model::Msx1, None),
            (vec!["--demo", "--machine", "msx2"], Model::Msx2, None),
        ] {
            let mut o = options(args.into_iter().map(String::from))
                .unwrap()
                .unwrap();
            resolve_bios(&mut o, &saved).unwrap();
            assert_eq!(o.model, model);
            assert_eq!(o.rom, rom.map(PathBuf::from));
        }
        // An explicit BIOS never silently pairs with a saved extension.
        assert!(options(["--machine", "msx2", "--rom", "new.rom"].map(String::from)).is_err());
    }
}
