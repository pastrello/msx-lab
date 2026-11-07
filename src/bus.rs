use crate::vdp::Vdp;
use crate::{Model, psg::Psg};

pub struct Bus {
    pub cartridge: Option<crate::cartridge::Cartridge>,
    pub joysticks: [crate::joystick::Joystick; 2],
    pub model: Model,
    rom: Vec<u8>,
    subrom: Vec<u8>,
    ram: Vec<u8>,
    secondary: u8,
    mapper: [u8; 4],
    rtc: [[u8; 16]; 4],
    rtc_index: u8,
    rtc_mode: u8,
    pub vdp: Vdp,
    pub slots: u8,
    pub keyboard: [u8; 16],
    ppi_c: u8,
    ppi_control: u8,
    psg_index: u8,
    pub psg: Psg,
}
impl Bus {
    /// Physical RAM only: inspection does not read slots, devices or SCC registers.
    pub fn debug_ram(&self) -> &[u8] {
        &self.ram
    }
    /// Editor writes never go through mapper/control registers, including FFFF.
    pub fn debug_write_ram(&mut self, offset: usize, value: u8) -> Result<(), String> {
        let byte = self.ram.get_mut(offset).ok_or("Endereco fora da RAM")?;
        *byte = value;
        Ok(())
    }
    /// Current CPU aliases of a physical byte. Unmapped banks have no alias.
    pub fn debug_ram_aliases(&self, offset: usize) -> Vec<u16> {
        if offset >= self.ram.len() {
            return Vec::new();
        }
        (0..4)
            .filter_map(|page| {
                if (self.slots >> (page * 2)) & 3 != 3 {
                    return None;
                }
                let bank = if self.model == Model::Msx1 {
                    page
                } else if (self.secondary >> (page * 2)) & 3 == 3 {
                    (self.mapper[page] & 7) as usize
                } else {
                    return None;
                };
                let address = (page * 0x4000 + offset % 0x4000) as u16;
                (offset / 0x4000 == bank && !(self.model == Model::Msx2 && address == 0xffff))
                    .then_some(address)
            })
            .collect()
    }
    pub fn new(rom: &[u8]) -> Result<Self, String> {
        Self::with_model(Model::Msx1, rom, None)
    }
    pub fn with_model(model: Model, rom: &[u8], subrom: Option<&[u8]>) -> Result<Self, String> {
        if rom.len() != 32768 {
            return Err(format!(
                "A BIOS/BASIC ROM must be exactly 32768 bytes; received {}",
                rom.len()
            ));
        }
        if model == Model::Msx2 && subrom.is_none_or(|r| r.len() != 16384) {
            return Err("MSX2 requires a 16384-byte extension SUB-ROM (--subrom)".into());
        }
        Ok(Self {
            cartridge: None,
            joysticks: Default::default(),
            model,
            rom: rom.to_vec(),
            subrom: subrom.unwrap_or_default().to_vec(),
            ram: vec![0; if model == Model::Msx2 { 131072 } else { 65536 }],
            secondary: 0,
            mapper: [0, 1, 2, 3],
            rtc: [[0; 16]; 4],
            rtc_index: 0,
            rtc_mode: 0,
            vdp: Vdp::new(model),
            slots: 0,
            keyboard: [0xff; 16],
            ppi_c: 0,
            ppi_control: 0x82,
            psg_index: 0,
            psg: Psg::default(),
        })
    }
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.vdp = Vdp::new(self.model);
        self.secondary = 0;
        self.mapper = [0, 1, 2, 3];
        self.slots = 0;
        self.keyboard.fill(0xff);
        self.joysticks = Default::default();
        self.ppi_c = 0;
        self.ppi_control = 0x82;
        self.psg_index = 0;
        self.psg = Psg::default();
        if let Some(cart) = &mut self.cartridge {
            cart.reset();
        }
    }
    pub fn advance_audio(&mut self, cycles: u64) {
        self.psg.advance(cycles);
        if let Some(scc) = self.cartridge.as_mut().and_then(|c| c.scc.as_mut()) {
            scc.advance(cycles);
        }
    }
    pub fn take_audio_samples(&mut self) -> Vec<f32> {
        let mut samples = self.psg.take_samples();
        if let Some(scc) = self.cartridge.as_mut().and_then(|c| c.scc.as_mut()) {
            let extra = scc.take_samples();
            debug_assert_eq!(
                samples.len(),
                extra.len(),
                "audio clocks must stay synchronized"
            );
            for (sample, extra) in samples.iter_mut().zip(extra) {
                *sample = (*sample + extra).clamp(-1.0, 1.0);
            }
        }
        samples
    }
    pub fn key(&mut self, row: usize, bit: u8, down: bool) {
        if row < 16 && bit < 8 {
            if down {
                self.keyboard[row] &= !(1 << bit);
            } else {
                self.keyboard[row] |= 1 << bit;
            }
        }
    }
}
impl Bus {
    pub fn peek(&self, address: u16) -> u8 {
        if self.model == Model::Msx2 && address == 0xffff && self.slots >> 6 == 3 {
            return !self.secondary;
        }
        let slot = (self.slots >> ((address as usize / 0x4000) * 2)) & 3;
        match slot {
            0 => self.rom.get(address as usize).copied().unwrap_or(0xff),
            1 => self
                .cartridge
                .as_ref()
                .map_or(0xff, |cart| cart.read(address)),
            3 => {
                let page = address as usize / 0x4000;
                if self.model == Model::Msx1 {
                    self.ram[address as usize]
                } else {
                    match (self.secondary >> (page * 2)) & 3 {
                        0 => self.subrom.get(address as usize).copied().unwrap_or(0xff),
                        3 => {
                            self.ram[(self.mapper[page] as usize & 7) * 0x4000
                                + (address as usize & 0x3fff)]
                        }
                        _ => 0xff,
                    }
                }
            }
            _ => 0xff,
        }
    }
    pub fn poke(&mut self, address: u16, value: u8) {
        if self.model == Model::Msx2 && address == 0xffff && self.slots >> 6 == 3 {
            self.secondary = value;
            return;
        }
        let slot = (self.slots >> ((address as usize / 0x4000) * 2)) & 3;
        if slot == 1
            && let Some(cart) = &mut self.cartridge
        {
            cart.write(address, value);
        }
        if slot == 3 {
            let page = address as usize / 0x4000;
            if self.model == Model::Msx1 {
                self.ram[address as usize] = value;
            } else if (self.secondary >> (page * 2)) & 3 == 3 {
                self.ram[(self.mapper[page] as usize & 7) * 0x4000 + (address as usize & 0x3fff)] =
                    value;
            }
        }
    }
    pub fn port_in(&mut self, address: u16) -> u8 {
        match address as u8 {
            0x98 => self.vdp.read_data(),
            0x99 => self.vdp.read_status(),
            0xa2 => {
                if self.psg_index == 14 {
                    let select = ((self.psg.registers[15] >> 6) & 1) as usize;
                    let mut pins = self.joysticks[select].pins();
                    // PSG output pins share the two trigger lines (wired AND).
                    let outputs = (self.psg.registers[15] >> (select * 2)) & 3;
                    pins &= 0x0f | (outputs << 4);
                    pins | 0xc0
                } else {
                    self.psg.registers[self.psg_index as usize]
                }
            }
            0xa8 => self.slots,
            0xa9 => self.keyboard[(self.ppi_c & 15) as usize],
            0xaa => self.ppi_c,
            0xab => self.ppi_control,
            0xb5 if self.model == Model::Msx2 => {
                if self.rtc_index == 13 {
                    self.rtc_mode | 0xf0
                } else {
                    self.rtc[(self.rtc_mode & 3) as usize][self.rtc_index as usize] | 0xf0
                }
            }
            0xfc..=0xff if self.model == Model::Msx2 => self.mapper[(address as usize) & 3] | 0xf8,
            _ => 0xff,
        }
    }
    pub fn port_out(&mut self, address: u16, value: u8) {
        match address as u8 {
            0x98 => self.vdp.write_data(value),
            0x99 => self.vdp.write_control(value),
            0x9a => self.vdp.write_palette(value),
            0x9b => self.vdp.write_indirect(value),
            0xa0 => self.psg_index = value & 15,
            0xa1 => self.psg.write(self.psg_index, value),
            0xb4 if self.model == Model::Msx2 => self.rtc_index = value & 15,
            0xb5 if self.model == Model::Msx2 => {
                if self.rtc_index == 13 {
                    self.rtc_mode = value & 15;
                } else {
                    self.rtc[(self.rtc_mode & 3) as usize][self.rtc_index as usize] = value & 15;
                }
            }
            0xfc..=0xff if self.model == Model::Msx2 => {
                self.mapper[(address as usize) & 3] = value & 7
            }
            0xa8 => self.slots = value,
            0xaa => self.ppi_c = value,
            0xab => {
                if value & 0x80 != 0 {
                    self.ppi_control = value;
                    self.slots = 0;
                    self.ppi_c = 0;
                } else {
                    let bit = (value >> 1) & 7;
                    self.ppi_c = (self.ppi_c & !(1 << bit)) | ((value & 1) << bit);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapper_writes_require_selected_slot_and_audio_survives_unmapping() {
        use crate::cartridge::{Cartridge, Mapper};
        let mut rom = vec![0; 131072];
        rom[..2].copy_from_slice(b"AB");
        rom[4 * 8192..5 * 8192].fill(4);
        let mut b = Bus::new(&vec![0; 32768]).unwrap();
        b.cartridge = Some(Cartridge::with_mapper(rom, "test".into(), Mapper::KonamiScc).unwrap());
        b.poke(0x5000, 4); // BIOS selected: must not reach mapper.
        b.slots = 0xd4;
        assert_eq!(b.peek(0x4002), 0);
        b.poke(0x5000, 4);
        assert_eq!(b.peek(0x4002), 4);
        b.poke(0x9000, 63);
        for i in 0..32 {
            b.poke(0x9800 + i, if i < 16 { 127 } else { 128 });
        }
        b.poke(0x9880, 100);
        b.poke(0x9881, 0);
        b.poke(0x988a, 15);
        b.poke(0x988f, 1);
        b.poke(0x9000, 2); // Window hidden; sound chip still runs.
        b.slots = 0;
        b.advance_audio(crate::psg::CPU_HZ / 60);
        let samples = b.take_audio_samples();
        assert_eq!(samples.len(), 799);
        assert!(samples.iter().any(|s| s.abs() > 0.03));
        b.reset();
        b.advance_audio(1000);
        assert!(b.take_audio_samples().iter().all(|&s| s == 0.0));
        b.slots = 0xd4;
        assert_eq!(b.peek(0x4002), 0);
    }
    #[test]
    fn cartridge_slot_rom_protection_and_reset_preservation() {
        let mut b = Bus::new(&vec![0x55; 32768]).unwrap();
        let mut rom = vec![0x42; 16384];
        rom[..2].copy_from_slice(b"AB");
        b.cartridge = Some(crate::cartridge::Cartridge::new(rom, "test".into()).unwrap());
        assert_eq!(b.peek(0x4000), 0x55);
        b.slots = 0xd4;
        assert_eq!(b.peek(0x4000), b'A');
        assert_eq!(b.peek(0x8000), b'A');
        b.poke(0x4000, 0);
        assert_eq!(b.peek(0x4000), b'A');
        b.reset();
        assert_eq!(b.slots, 0);
        assert!(b.cartridge.is_some());
    }
    #[test]
    fn psg_joystick_port_selection_and_trigger_outputs() {
        use crate::joystick::Joystick;
        let mut b = Bus::new(&vec![0; 32768]).unwrap();
        b.joysticks[0] = Joystick {
            up: true,
            trigger_a: true,
            ..Default::default()
        };
        b.joysticks[1] = Joystick {
            right: true,
            trigger_b: true,
            ..Default::default()
        };
        b.port_out(0xa0, 15);
        b.port_out(0xa1, 0x0f);
        b.port_out(0xa0, 14);
        assert_eq!(b.port_in(0xa2), 0xee);
        b.port_out(0xa0, 15);
        b.port_out(0xa1, 0x4f);
        b.port_out(0xa0, 14);
        assert_eq!(b.port_in(0xa2), 0xd7);
        b.port_out(0xa0, 15);
        b.port_out(0xa1, 0x40);
        b.port_out(0xa0, 14);
        assert_eq!(b.port_in(0xa2), 0xc7);
        b.reset();
        assert_eq!(b.joysticks[0].pins(), 0x3f);
    }
    #[test]
    fn expanded_slots_and_mapper_isolate_banks() {
        let mut b =
            Bus::with_model(Model::Msx2, &vec![0x42; 32768], Some(&vec![0x99; 16384])).unwrap();
        b.port_out(0xa8, 0xff);
        assert_eq!(b.peek(0), 0x99);
        assert_eq!(b.peek(0xffff), 0xff);
        b.poke(0xffff, 0xff);
        assert_eq!(b.peek(0xffff), 0);
        b.poke(0, 0x11);
        b.port_out(0xfc, 4);
        b.poke(0, 0x22);
        b.port_out(0xfc, 0);
        assert_eq!(b.peek(0), 0x11);
        b.port_out(0xfc, 4);
        assert_eq!(b.peek(0), 0x22);
        assert_eq!(b.port_in(0xfc), 0xfc);
        b.poke(0xffff, 0xfc);
        assert_eq!(b.peek(0), 0x99);
        b.reset();
        assert_eq!(b.slots, 0);
        assert_eq!(b.peek(0), 0x42);
        assert_eq!(b.vdp.vram.len(), 131072);
    }
    #[test]
    fn rejects_missing_or_wrong_subrom() {
        assert!(Bus::with_model(Model::Msx2, &vec![0; 32768], None).is_err());
        assert!(Bus::with_model(Model::Msx2, &vec![0; 32768], Some(&[0; 8])).is_err());
    }
    #[test]
    fn slots_and_rom_protection() {
        let mut b = Bus::new(&vec![0x42; 32768]).unwrap();
        b.poke(0, 0x99);
        assert_eq!(b.peek(0), 0x42);
        assert_eq!(b.peek(0x8000), 0xff);
        b.port_out(0xa8, 0xf0);
        b.poke(0xc123, 0x55);
        assert_eq!(b.peek(0xc123), 0x55);
        assert_eq!(b.peek(0), 0x42);
        b.port_out(0xa8, 0);
        assert_eq!(b.peek(0xc123), 0xff);
        b.port_out(0xa8, 0xf0);
        assert_eq!(b.peek(0xc123), 0x55);
    }
    #[test]
    fn keyboard_is_active_low() {
        let mut b = Bus::new(&vec![0; 32768]).unwrap();
        b.key(2, 6, true);
        b.port_out(0xaa, 2);
        assert_eq!(b.port_in(0xa9), 0xbf);
        b.key(2, 6, false);
        assert_eq!(b.port_in(0xa9), 0xff);
    }
}
