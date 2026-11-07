//! Optional minifb tool window. All RAM access happens between emulated frames.
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use msx_lab::{
    bus::Bus,
    ram_search::{Filter, RamSearch},
};

const W: usize = 1000;
const H: usize = 740;
const ROWS: usize = 14;
const BUTTONS: [(usize, usize, usize, &str); 12] = [
    (20, 64, 180, "NOVA BUSCA"),
    (212, 64, 160, "DIMINUIU 1"),
    (384, 64, 160, "AUMENTOU 1"),
    (556, 64, 150, "MUDOU"),
    (718, 64, 250, "NAO MUDOU"),
    (20, 112, 180, "MENOR"),
    (212, 112, 160, "MAIOR"),
    (384, 112, 250, "IGUAL AO VALOR"),
    (718, 112, 250, "PAUSA / RETOMA F6"),
    (640, 640, 150, "ANTERIOR"),
    (806, 640, 162, "PROXIMA"),
    (640, 202, 328, "GRAVAR BYTE (ENTER)"),
];

#[derive(Default)]
pub struct RamWindow {
    window: Option<Window>,
    search: Option<RamSearch>,
    page: usize,
    selected: Option<usize>,
    address: String,
    value: String,
    field: Option<bool>, // false: physical address, true: decimal value
    replace_field: bool,
    mouse_down: bool,
    status: String,
}
impl RamWindow {
    pub fn toggle(&mut self) -> Result<(), String> {
        if self.window.is_some() {
            self.window = None;
        } else {
            let mut window = Window::new(
                "MSX Lab | RAM - F11 fecha, F6 pausa",
                W,
                H,
                WindowOptions::default(),
            )
            .map_err(|e| e.to_string())?;
            window.set_target_fps(0); // The game window alone controls the frame rate.
            self.window = Some(window);
            self.mouse_down = false;
        }
        Ok(())
    }
    pub fn reset(&mut self) {
        self.search = None;
        self.selected = None;
        self.page = 0;
        self.address.clear();
        self.value.clear();
        self.field = None;
        self.status = "MAQUINA REINICIADA: INICIE UMA NOVA BUSCA".into();
    }
    fn refine(&mut self, bus: &Bus, filter: Filter) {
        let Some(search) = &mut self.search else {
            self.status = "CLIQUE EM NOVA BUSCA ANTES DO EVENTO NO JOGO".into();
            return;
        };
        match search.refine(bus.debug_ram(), filter) {
            Ok(()) => {
                self.page = 0;
                self.selected = None;
                self.status = format!(
                    "{} CANDIDATOS. BASE ATUALIZADA; REPITA O EVENTO E FILTRE.",
                    search.candidates().len()
                );
            }
            Err(e) => self.status = e.to_uppercase(),
        }
    }
    fn write(&mut self, bus: &mut Bus) {
        let parsed = usize::from_str_radix(&self.address, 16)
            .ok()
            .zip(self.value.parse::<u8>().ok());
        self.status = match parsed {
            Some((offset, value)) => match bus.debug_write_ram(offset, value) {
                Ok(()) => {
                    format!("RAM {offset:05X} = {value}. GRAVADO UMA VEZ; O JOGO PODE REESCREVER.")
                }
                Err(e) => e.to_uppercase(),
            },
            None => "USE ENDERECO HEX E VALOR DECIMAL DE 0 A 255".into(),
        };
    }
    fn action(&mut self, id: usize, bus: &mut Bus, paused: &mut bool) {
        match id {
            0 => {
                self.search = Some(RamSearch::new(bus.debug_ram()));
                self.page = 0;
                self.selected = None;
                self.status = "BASE CAPTURADA. VOLTE AO JOGO, PROVOQUE O EVENTO E FILTRE.".into();
            }
            1 => self.refine(bus, Filter::Delta(-1)),
            2 => self.refine(bus, Filter::Delta(1)),
            3 => self.refine(bus, Filter::Changed),
            4 => self.refine(bus, Filter::Unchanged),
            5 => self.refine(bus, Filter::Decreased),
            6 => self.refine(bus, Filter::Increased),
            7 => match self.value.parse::<u8>() {
                Ok(value) => self.refine(bus, Filter::Equal(value)),
                Err(_) => self.status = "PREENCHA VALOR DECIMAL DE 0 A 255 PARA FILTRAR".into(),
            },
            8 => *paused = !*paused,
            9 => self.page = self.page.saturating_sub(1),
            10 => {
                let len = self.search.as_ref().map_or(0, |s| s.candidates().len());
                if (self.page + 1) * ROWS < len {
                    self.page += 1;
                }
            }
            11 => self.write(bus),
            _ => {}
        }
    }
    pub fn update(&mut self, bus: &mut Bus, paused: &mut bool) -> Result<(), String> {
        let Some(window) = &mut self.window else {
            return Ok(());
        };
        if !window.is_open()
            || (window.is_active()
                && (window.is_key_pressed(Key::F11, KeyRepeat::No)
                    || window.is_key_pressed(Key::Escape, KeyRepeat::No)))
        {
            self.window = None;
            return Ok(());
        }
        let active = window.is_active();
        let keys = if active {
            window.get_keys_pressed(KeyRepeat::Yes)
        } else {
            Vec::new()
        };
        let down = active && window.get_mouse_down(MouseButton::Left);
        let click = if down && !self.mouse_down {
            window.get_mouse_pos(MouseMode::Discard)
        } else {
            None
        };
        self.mouse_down = down;
        if active && window.is_key_pressed(Key::F6, KeyRepeat::No) {
            *paused = !*paused;
        }
        if let Some((x, y)) = click {
            let (x, y) = (x as usize, y as usize);
            if let Some(id) = BUTTONS
                .iter()
                .position(|&(bx, by, bw, _)| x >= bx && x < bx + bw && y >= by && y < by + 36)
            {
                self.field = None;
                self.action(id, bus, paused);
            } else if (202..238).contains(&y) && (170..330).contains(&x) {
                self.field = Some(false);
                self.replace_field = true;
            } else if (202..238).contains(&y) && (490..610).contains(&x) {
                self.field = Some(true);
                self.replace_field = true;
            } else if (292..292 + ROWS * 24).contains(&y) {
                let index = self.page * ROWS + (y - 292) / 24;
                if let Some(offset) = self
                    .search
                    .as_ref()
                    .and_then(|s| s.candidates().get(index))
                    .copied()
                {
                    self.selected = Some(offset);
                    self.address = format!("{offset:05X}");
                    self.value = bus.debug_ram()[offset].to_string();
                    self.field = Some(true);
                    self.replace_field = true;
                }
            }
        }
        for key in keys {
            if key == Key::Enter {
                self.write(bus);
                continue;
            }
            if key == Key::Tab {
                self.field = Some(!self.field.unwrap_or(true));
                self.replace_field = true;
                continue;
            }
            let Some(value_field) = self.field else {
                continue;
            };
            let field = if value_field {
                &mut self.value
            } else {
                &mut self.address
            };
            if key == Key::Backspace {
                if self.replace_field {
                    field.clear();
                } else {
                    field.pop();
                }
                self.replace_field = false;
                continue;
            }
            let ch = match key {
                Key::Key0 | Key::NumPad0 => '0',
                Key::Key1 | Key::NumPad1 => '1',
                Key::Key2 | Key::NumPad2 => '2',
                Key::Key3 | Key::NumPad3 => '3',
                Key::Key4 | Key::NumPad4 => '4',
                Key::Key5 | Key::NumPad5 => '5',
                Key::Key6 | Key::NumPad6 => '6',
                Key::Key7 | Key::NumPad7 => '7',
                Key::Key8 | Key::NumPad8 => '8',
                Key::Key9 | Key::NumPad9 => '9',
                Key::A => 'A',
                Key::B => 'B',
                Key::C => 'C',
                Key::D => 'D',
                Key::E => 'E',
                Key::F => 'F',
                _ => continue,
            };
            if value_field && !ch.is_ascii_digit() {
                continue;
            }
            if self.replace_field {
                field.clear();
                self.replace_field = false;
            }
            if field.len() < if value_field { 3 } else { 5 } {
                field.push(ch);
            }
        }
        let pixels = self.render(bus, *paused);
        self.window
            .as_mut()
            .unwrap()
            .update_with_buffer(&pixels, W, H)
            .map_err(|e| e.to_string())
    }
    fn render(&self, bus: &Bus, paused: bool) -> Vec<u32> {
        let mut p = vec![0x111924; W * H];
        text(
            &mut p,
            20,
            18,
            &format!(
                "RAM LAB  |  {} KIB  |  {}",
                bus.debug_ram().len() / 1024,
                if paused {
                    "JOGO PAUSADO"
                } else {
                    "JOGO RODANDO"
                }
            ),
            0x7ae0c0,
        );
        for &(x, y, width, label) in &BUTTONS {
            rect(&mut p, x, y, width, 36, 0x2b4058);
            text(&mut p, x + 8, y + 11, label, 0xffffff);
        }
        text(&mut p, 20, 166, &self.status, 0xffd27a);
        text(&mut p, 20, 212, "RAM HEX:", 0xc1cedb);
        text(&mut p, 350, 212, "VALOR DEC:", 0xc1cedb);
        for (x, width, field, content) in [
            (170, 160, false, &self.address),
            (490, 120, true, &self.value),
        ] {
            rect(
                &mut p,
                x,
                202,
                width,
                36,
                if self.field == Some(field) {
                    0x406158
                } else {
                    0x223044
                },
            );
            text(&mut p, x + 8, 212, content, 0xffffff);
        }
        text(
            &mut p,
            20,
            260,
            "RAM HEX  BANCO:OFF  CPU AGORA   BASE  ATUAL DEC/HEX  DELTA",
            0x7ae0c0,
        );
        if let Some(search) = &self.search {
            for (row, &offset) in search
                .candidates()
                .iter()
                .skip(self.page * ROWS)
                .take(ROWS)
                .enumerate()
            {
                let y = 292 + row * 24;
                if self.selected == Some(offset) {
                    rect(&mut p, 16, y - 4, 952, 24, 0x2a4d50);
                }
                let now = bus.debug_ram()[offset];
                let old = search.baseline(offset).unwrap();
                let aliases = bus.debug_ram_aliases(offset);
                let cpu = aliases.first().map_or("----".into(), |a| {
                    format!("{a:04X}{}", if aliases.len() > 1 { "+" } else { " " })
                });
                text(
                    &mut p,
                    20,
                    y,
                    &format!(
                        "{offset:05X}    {}:{:04X}    {cpu:5}       {old:3}   {now:3} / {now:02X}      {:+4}",
                        offset / 0x4000,
                        offset % 0x4000,
                        i16::from(now) - i16::from(old)
                    ),
                    if now != old { 0xffd27a } else { 0xe1e8ef },
                );
            }
            text(
                &mut p,
                20,
                650,
                &format!(
                    "{} CANDIDATOS | PAG {} / {}",
                    search.candidates().len(),
                    self.page + 1,
                    search.candidates().len().div_ceil(ROWS).max(1)
                ),
                0xc1cedb,
            );
        } else {
            text(
                &mut p,
                20,
                310,
                "1. NOVA BUSCA ANTES DE PERDER UMA VIDA OU MUDAR DE FASE.",
                0xe1e8ef,
            );
            text(
                &mut p,
                20,
                346,
                "2. JOGUE E CLIQUE EM DIMINUIU 1 OU AUMENTOU 1.",
                0xe1e8ef,
            );
            text(
                &mut p,
                20,
                382,
                "3. REPITA PARA REDUZIR A LISTA. CLIQUE NUM BYTE E EDITE.",
                0xe1e8ef,
            );
        }
        text(
            &mut p,
            20,
            694,
            "BYTES 0..255 | BASE = ULTIMO FILTRO | CPU ---- = NAO MAPEADO",
            0x96a8bc,
        );
        text(
            &mut p,
            20,
            718,
            "F11 / ESC FECHA | F6 PAUSA | EDITAR NAO CONGELA O VALOR",
            0x96a8bc,
        );
        p
    }
}

fn rect(p: &mut [u32], x: usize, y: usize, w: usize, h: usize, color: u32) {
    for row in y..(y + h).min(H) {
        for col in x..(x + w).min(W) {
            p[row * W + col] = color;
        }
    }
}
fn text(p: &mut [u32], x: usize, y: usize, s: &str, color: u32) {
    for (n, ch) in s.chars().enumerate() {
        let x = x + n * 12;
        if x + 10 >= W {
            break;
        }
        for (row, bits) in glyph(ch).iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    rect(p, x + col * 2, y + row * 2, 2, 2, color);
                }
            }
        }
    }
}
// Original 5x7 UI alphabet; no manufacturer font or extra GUI dependency.
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        '.' => [0, 0, 0, 0, 0, 4, 4],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '/' => [1, 2, 2, 4, 8, 8, 16],
        '|' => [4, 4, 4, 4, 4, 4, 4],
        '=' => [0, 0, 31, 0, 31, 0, 0],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        ';' => [0, 4, 4, 0, 4, 4, 8],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_search_write_validation_and_reset_lifecycle() {
        let mut bus = Bus::new(&vec![0; 32768]).unwrap();
        let mut tool = RamWindow::default();
        let mut paused = false;
        bus.debug_write_ram(0xc123, 3).unwrap();
        tool.action(0, &mut bus, &mut paused);
        bus.debug_write_ram(0xc123, 2).unwrap();
        tool.action(1, &mut bus, &mut paused);
        assert_eq!(tool.search.as_ref().unwrap().candidates(), &[0xc123]);
        tool.address = "0C123".into();
        tool.value = "9".into();
        tool.action(11, &mut bus, &mut paused);
        assert_eq!(bus.debug_ram()[0xc123], 9);
        tool.value = "256".into();
        tool.action(11, &mut bus, &mut paused);
        assert_eq!(bus.debug_ram()[0xc123], 9);
        tool.value = "7".into();
        tool.address = "10000".into(); // Outside MSX1 RAM.
        tool.action(11, &mut bus, &mut paused);
        assert_eq!(bus.debug_ram()[0xc123], 9);
        tool.action(8, &mut bus, &mut paused);
        assert!(paused);
        tool.reset();
        assert!(tool.search.is_none());
        assert!(tool.address.is_empty());
        assert!(tool.value.is_empty());
        assert_eq!(bus.debug_ram()[0xc123], 9); // Clearing search never resets RAM.
    }
}
