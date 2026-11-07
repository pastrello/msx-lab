use minifb::{Key, KeyRepeat, Window, WindowOptions};
use msx_lab::{
    Emulator, Model, demo,
    vdp::{HEIGHT, WIDTH},
};

#[cfg(windows)]
fn menu(window: &mut Window) -> Result<(), String> {
    let mut machine = minifb::Menu::new("Maquina").map_err(|e| e.to_string())?;
    for (label, id) in [
        ("Configurar / abrir BIOS MSX1...", 1),
        ("Configurar / abrir MSX2 (BIOS + EXT)...", 7),
        ("Usar BIOS salva MSX1", 14),
        ("Usar BIOS salva MSX2", 15),
        ("Inserir cartucho ROM (reinicia)...", 10),
        ("Ejetar cartucho (reinicia)", 11),
        ("Demonstracao propria", 2),
        ("Demonstracao MSX2", 8),
        ("Pausar / Continuar (F6)", 3),
        ("Reiniciar (F7)", 4),
        ("Velocidade 1x / 2x (F8)", 5),
        ("Som ligado / mudo (F9)", 9),
        ("Joystick pelo teclado ligado / desligado (F10)", 12),
        ("RAM: buscar / editar (F11)", 13),
        ("Sair (F12)", 6),
    ] {
        machine.add_item(label, id).build();
    }
    window.add_menu(&machine);
    let mut mapper = minifb::Menu::new("Mapper (proximo cartucho)").map_err(|e| e.to_string())?;
    for (label, id) in [
        ("Automatico", 20),
        ("Simples 16/32 KiB", 21),
        ("ASCII8", 22),
        ("ASCII16", 23),
        ("Konami", 24),
        ("Konami SCC", 25),
    ] {
        mapper.add_item(label, id).build();
    }
    window.add_menu(&mapper);
    Ok(())
}
pub fn run(
    emu: &mut Emulator,
    options: &crate::Options,
    saved: &mut crate::settings::Settings,
    config_path: &std::path::Path,
) -> Result<(), String> {
    #[cfg(not(windows))]
    let _ = (&saved, config_path);
    let (scale, frames, mut mute) = (options.scale, options.frames, options.mute);
    #[cfg(windows)]
    let mut bios_loaded = options.rom.is_some();
    #[cfg(windows)]
    let mut next_mapper = options.mapper;
    let mut joystick_keys = !options.no_joystick_keys;
    let mut gamepads = if options.no_gamepad {
        None
    } else {
        match crate::gamepad::Gamepads::new() {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("Gamepads unavailable: {e}");
                None
            }
        }
    };
    let mut window = Window::new(
        "MSX Lab 0.5.2 | experimental | F6 pausa F7 reset F9 som F12 sair",
        WIDTH * scale,
        HEIGHT * scale,
        WindowOptions {
            resize: true,
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    window.set_target_fps(60);
    #[cfg(windows)]
    menu(&mut window)?;
    let mut paused = false;
    let mut audio = None;
    if !mute {
        audio = open_audio();
    }
    let mut speed = 1;
    let mut iterations = 0u64;
    let mut ram_tool = crate::ram_window::RamWindow::default();
    if options.ram_tool {
        ram_tool.toggle()?;
    }
    while window.is_open() && !window.is_key_down(Key::F12) && frames.is_none_or(|n| iterations < n)
    {
        #[cfg(windows)]
        let mut action = window.is_menu_pressed();
        #[cfg(not(windows))]
        let mut action = None;
        if window.is_active() && window.is_key_pressed(Key::F6, KeyRepeat::No) {
            action = Some(3);
        }
        if window.is_active() && window.is_key_pressed(Key::F7, KeyRepeat::No) {
            action = Some(4);
        }
        if window.is_active() && window.is_key_pressed(Key::F8, KeyRepeat::No) {
            action = Some(5);
        }
        if window.is_active() && window.is_key_pressed(Key::F9, KeyRepeat::No) {
            action = Some(9);
        }
        if window.is_active() && window.is_key_pressed(Key::F10, KeyRepeat::No) {
            action = Some(12);
        }
        if window.is_active() && window.is_key_pressed(Key::F11, KeyRepeat::No) {
            action = Some(13);
        }
        if action.is_some()
            && let Some(a) = &audio
        {
            a.clear();
        }
        match action {
            #[cfg(windows)]
            Some(1) => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("BIOS/BASIC MSX1 - 32 KiB")
                    .add_filter("ROM", &["rom", "bin"])
                    .pick_file()
                {
                    match std::fs::read(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|rom| Emulator::new(&rom))
                    {
                        Ok(new) => {
                            remember_bios(saved, config_path, Model::Msx1, &path, None);
                            *emu = new;
                            ram_tool.reset();
                            bios_loaded = true;
                            paused = false;
                        }
                        Err(e) => {
                            rfd::MessageDialog::new()
                                .set_title("Nao foi possivel abrir a ROM")
                                .set_description(&e)
                                .set_level(rfd::MessageLevel::Error)
                                .show();
                        }
                    }
                }
            }
            Some(2) => {
                *emu = Emulator::new(&demo::rom())?;
                ram_tool.reset();
                #[cfg(windows)]
                {
                    bios_loaded = false;
                }
                paused = false;
            }
            #[cfg(windows)]
            Some(7) => {
                if let Some(main) = rfd::FileDialog::new()
                    .set_title("MSX2 BIOS/BASIC - 32 KiB")
                    .add_filter("ROM", &["rom", "bin"])
                    .pick_file()
                    && let Some(ext) = rfd::FileDialog::new()
                        .set_title("MSX2 EXT / SUB-ROM - 16 KiB")
                        .set_directory(main.parent().unwrap_or(std::path::Path::new(".")))
                        .add_filter("ROM", &["rom", "bin"])
                        .pick_file()
                {
                    let result = (|| {
                        let main = std::fs::read(&main).map_err(|e| e.to_string())?;
                        let ext = std::fs::read(&ext).map_err(|e| e.to_string())?;
                        Emulator::with_model(Model::Msx2, &main, Some(&ext))
                    })();
                    match result {
                        Ok(new) => {
                            remember_bios(saved, config_path, Model::Msx2, &main, Some(&ext));
                            *emu = new;
                            ram_tool.reset();
                            bios_loaded = true;
                            paused = false;
                        }
                        Err(e) => {
                            rfd::MessageDialog::new()
                                .set_title("Erro ao abrir MSX2")
                                .set_description(e)
                                .set_level(rfd::MessageLevel::Error)
                                .show();
                        }
                    }
                }
            }
            Some(8) => {
                *emu = Emulator::with_model(Model::Msx2, &demo::msx2_rom(), Some(&vec![0; 16384]))?;
                ram_tool.reset();
                #[cfg(windows)]
                {
                    bios_loaded = false;
                }
                paused = false;
            }
            Some(9) => {
                mute = !mute;
                if !mute && audio.is_none() {
                    audio = open_audio();
                }
            }
            #[cfg(windows)]
            Some(10) => {
                if !bios_loaded {
                    rfd::MessageDialog::new().set_title("Carregar BIOS primeiro").set_description("Abra a BIOS MSX1 ou o par BIOS + EXT MSX2 pelo menu antes de inserir o cartucho.").show();
                } else if let Some(path) = rfd::FileDialog::new()
                    .set_title(format!(
                        "Cartucho ROM - mapper {next_mapper} - reinicia a maquina"
                    ))
                    .add_filter("ROM", &["rom", "bin"])
                    .pick_file()
                {
                    match msx_lab::cartridge::Cartridge::from_file_with_mapper(&path, next_mapper) {
                        Ok(cart) => {
                            emu.insert_cartridge(cart);
                            ram_tool.reset();
                            paused = false;
                        }
                        Err(e) => {
                            rfd::MessageDialog::new()
                                .set_title("Cartucho nao carregado")
                                .set_description(e)
                                .set_level(rfd::MessageLevel::Error)
                                .show();
                        }
                    }
                }
            }
            Some(11) => {
                if emu.bus.cartridge.is_some() {
                    emu.eject_cartridge();
                    ram_tool.reset();
                    paused = false;
                }
            }
            Some(12) => joystick_keys = !joystick_keys,
            #[cfg(windows)]
            Some(id @ 14..=15) => {
                let model = if id == 14 { Model::Msx1 } else { Model::Msx2 };
                match saved.boot(model) {
                    Ok(new) => {
                        *emu = new;
                        ram_tool.reset();
                        bios_loaded = true;
                        paused = false;
                        saved.model = model;
                        save_bios(saved, config_path);
                    }
                    Err(e) => {
                        rfd::MessageDialog::new()
                            .set_title("BIOS salva indisponivel")
                            .set_description(e)
                            .set_level(rfd::MessageLevel::Error)
                            .show();
                    }
                }
            }
            Some(13) => {
                if let Err(e) = ram_tool.toggle() {
                    eprintln!("RAM window: {e}");
                }
            }
            #[cfg(windows)]
            Some(id @ 20..=25) => {
                use msx_lab::cartridge::Mapper;
                next_mapper = [
                    Mapper::Auto,
                    Mapper::Plain,
                    Mapper::Ascii8,
                    Mapper::Ascii16,
                    Mapper::Konami,
                    Mapper::KonamiScc,
                ][id - 20];
            }
            Some(3) => paused = !paused,
            Some(4) => {
                emu.reset();
                ram_tool.reset();
            }
            Some(5) => speed = if speed == 1 { 2 } else { 1 },
            Some(6) => break,
            _ => {}
        }
        let was_paused = paused;
        if let Err(e) = ram_tool.update(&mut emu.bus, &mut paused) {
            eprintln!("RAM window: {e}");
        }
        if was_paused != paused
            && let Some(a) = &audio
        {
            a.clear();
        }
        keyboard(emu, &mut window);
        if paused {
            emu.bus.keyboard.fill(0xff);
        }
        emu.bus.joysticks = gamepads.as_mut().map_or(Default::default(), |p| {
            p.poll(window.is_active() && !paused)
        });
        if joystick_keys && window.is_active() && !paused {
            use msx_lab::joystick::Joystick;
            emu.bus.joysticks[0] = emu.bus.joysticks[0].merged(Joystick {
                up: window.is_key_down(Key::Up),
                down: window.is_key_down(Key::Down),
                left: window.is_key_down(Key::Left),
                right: window.is_key_down(Key::Right),
                trigger_a: window.is_key_down(Key::Z),
                trigger_b: window.is_key_down(Key::X),
            });
        }
        window.set_target_fps(if emu.bus.vdp.frame_cycles() > 60000 {
            50
        } else {
            60
        });
        if !paused {
            let mut samples = Vec::new();
            for _ in 0..speed {
                emu.frame();
                samples.extend(emu.bus.take_audio_samples());
            }
            if !mute && let Some(a) = &audio {
                a.push(samples, speed);
            }
        }
        window.set_title(&format!(
            "MSX Lab 0.5.2 {:?} | {} | {}x | frame {} | {} | {} | JOY teclas {}",
            emu.bus.model,
            if paused { "PAUSADO" } else { "executando" },
            speed,
            emu.frames,
            if mute {
                "MUDO"
            } else if audio.is_some() {
                if emu.bus.cartridge.as_ref().is_some_and(|c| c.scc.is_some()) {
                    "PSG+SCC"
                } else {
                    "PSG"
                }
            } else {
                "SEM AUDIO"
            },
            emu.bus.cartridge.as_ref().map_or_else(
                || "sem cartucho".to_string(),
                |c| format!("{} [{}]", c.name, c.mapper())
            ),
            if joystick_keys { "ON" } else { "OFF" }
        ));
        let (width, height) = emu.bus.vdp.output_dimensions();
        // Double scanlines for 512-dot modes to retain the machine's aspect ratio.
        let frame = emu.bus.vdp.render();
        let (frame, height) = if width == 512 {
            (
                frame
                    .chunks(width)
                    .flat_map(|row| row.iter().chain(row.iter()).copied())
                    .collect::<Vec<_>>(),
                height * 2,
            )
        } else {
            (frame, height)
        };
        window
            .update_with_buffer(&frame, width, height)
            .map_err(|e| e.to_string())?;
        iterations += 1;
    }
    Ok(())
}
fn open_audio() -> Option<crate::audio::Audio> {
    match crate::audio::Audio::new() {
        Ok(a) => Some(a),
        Err(e) => {
            eprintln!("Audio unavailable: {e}");
            None
        }
    }
}
#[cfg(windows)]
fn save_bios(saved: &crate::settings::Settings, path: &std::path::Path) {
    if let Err(e) = saved.save(path) {
        rfd::MessageDialog::new()
            .set_title("BIOS carregada; configuracao nao salva")
            .set_description(e)
            .set_level(rfd::MessageLevel::Warning)
            .show();
    }
}
#[cfg(windows)]
fn remember_bios(
    saved: &mut crate::settings::Settings,
    config: &std::path::Path,
    model: Model,
    main: &std::path::Path,
    ext: Option<&std::path::Path>,
) {
    match saved.remember(model, main, ext) {
        Ok(()) => save_bios(saved, config),
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title("Nao foi possivel salvar o caminho da BIOS")
                .set_description(e)
                .set_level(rfd::MessageLevel::Warning)
                .show();
        }
    }
}
fn keyboard(emu: &mut Emulator, window: &mut Window) {
    use Key::*;
    emu.bus.keyboard.fill(0xff);
    // International MSX keyboard matrix; localized layouts remain a follow-up.
    let rows: [&[Key]; 9] = [
        &[Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7],
        &[
            Key8,
            Key9,
            Minus,
            Equal,
            Backslash,
            LeftBracket,
            RightBracket,
            Semicolon,
        ],
        &[Apostrophe, Backquote, Comma, Period, Slash, Unknown, A, B],
        &[C, D, E, F, G, H, I, J],
        &[K, L, M, N, O, P, Q, R],
        &[S, T, U, V, W, X, Y, Z],
        &[LeftShift, LeftCtrl, LeftAlt, CapsLock, RightAlt, F1, F2, F3],
        &[F4, F5, Escape, Tab, Pause, Backspace, End, Enter],
        &[Space, Home, Insert, Delete, Left, Up, Down, Right],
    ];
    if window.is_active() {
        for (row, keys) in rows.iter().enumerate() {
            for (bit, key) in keys.iter().enumerate() {
                if *key != Unknown && window.is_key_down(*key) {
                    emu.bus.key(row, bit as u8, true);
                }
            }
        }
        if window.is_key_down(RightShift) {
            emu.bus.key(6, 0, true);
        }
        if window.is_key_down(RightCtrl) {
            emu.bus.key(6, 1, true);
        }
    }
}
