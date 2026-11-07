//! ROM banking in primary slot 1. SRAM and SCC+ variants are not implemented.
use crate::scc::Scc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mapper {
    #[default]
    Auto,
    Plain,
    Ascii8,
    Ascii16,
    Konami,
    KonamiScc,
}
impl std::fmt::Display for Mapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Auto => "auto",
            Self::Plain => "plain",
            Self::Ascii8 => "ascii8",
            Self::Ascii16 => "ascii16",
            Self::Konami => "konami",
            Self::KonamiScc => "konami-scc",
        })
    }
}
impl std::str::FromStr for Mapper {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "plain" => Ok(Self::Plain),
            "ascii8" => Ok(Self::Ascii8),
            "ascii16" => Ok(Self::Ascii16),
            "konami" => Ok(Self::Konami),
            "konami-scc" => Ok(Self::KonamiScc),
            _ => Err("Mapper: use auto, plain, ascii8, ascii16, konami ou konami-scc".into()),
        }
    }
}
impl Mapper {
    /// Heuristic literal LD (nn),A writes; not a database or disassembler.
    fn detect(rom: &[u8]) -> Result<Self, String> {
        if rom.len() <= 32768 {
            return Ok(Self::Plain);
        }
        let mut scores = [0usize; 4];
        for b in rom.windows(3).filter(|b| b[0] == 0x32) {
            match u16::from_le_bytes([b[1], b[2]]) {
                0x6800 | 0x7800 => scores[0] += 1,
                0x6000 | 0x7000 => scores[1] += 1,
                0x8000 | 0xa000 => scores[2] += 1,
                0x5000 | 0x9000 | 0xb000 => scores[3] += 1,
                _ => {}
            }
        }
        // Shared registers are only weak ASCII16 evidence.
        if scores[0] + scores[2] + scores[3] > 0 {
            scores[1] = 0;
        }
        let max = *scores.iter().max().unwrap();
        if max == 0 || scores.iter().filter(|&&s| s == max).count() != 1 {
            return Err("Mapper inconclusivo: escolha --mapper ascii8|ascii16|konami|konami-scc (ou menu Mapper).".into());
        }
        Ok([Self::Ascii8, Self::Ascii16, Self::Konami, Self::KonamiScc]
            [scores.iter().position(|&s| s == max).unwrap()])
    }
}
#[derive(Clone)]
pub struct Cartridge {
    rom: Vec<u8>,
    pub name: String,
    mapper: Mapper,
    banks: [u8; 4],
    scc_visible: bool,
    pub scc: Option<Scc>,
}
impl Cartridge {
    pub fn new(rom: Vec<u8>, name: String) -> Result<Self, String> {
        Self::with_mapper(rom, name, Mapper::Auto)
    }
    pub fn with_mapper(rom: Vec<u8>, name: String, requested: Mapper) -> Result<Self, String> {
        if !(16384..=4 * 1024 * 1024).contains(&rom.len()) || !rom.len().is_power_of_two() {
            return Err(format!(
                "ROM com {} bytes: esperado tamanho potencia de 2, de 16 KiB a 4 MiB; extraia o ZIP antes de abrir.",
                rom.len()
            ));
        }
        if &rom[..2] != b"AB" {
            return Err("Cabecalho AB ausente no inicio; layout de cartucho nao suportado.".into());
        }
        let mapper = if requested == Mapper::Auto {
            Mapper::detect(&rom)?
        } else {
            requested
        };
        let max = match mapper {
            Mapper::Plain => 32768,
            Mapper::Ascii8 => 2 * 1024 * 1024,
            Mapper::Ascii16 => 4 * 1024 * 1024,
            Mapper::Konami => 256 * 1024,
            Mapper::KonamiScc => 512 * 1024,
            Mapper::Auto => unreachable!(),
        };
        if rom.len() > max {
            return Err(format!(
                "ROM maior que o limite de {} KiB do mapper {mapper}.",
                max / 1024
            ));
        }
        let mut c = Self {
            rom,
            name,
            mapper,
            banks: [0; 4],
            scc_visible: false,
            scc: (mapper == Mapper::KonamiScc).then(Scc::default),
        };
        c.reset();
        Ok(c)
    }
    pub fn mapper(&self) -> Mapper {
        self.mapper
    }
    pub fn reset(&mut self) {
        self.banks = match self.mapper {
            Mapper::Konami | Mapper::KonamiScc => [0, 1, 2, 3],
            _ => [0; 4],
        };
        self.scc_visible = false;
        if let Some(s) = &mut self.scc {
            *s = Scc::default();
        }
    }
    pub fn read(&self, address: u16) -> u8 {
        if self.scc_visible && (0x9800..0xa000).contains(&address) {
            return self.scc.as_ref().unwrap().read(address as u8);
        }
        let a = address as usize;
        let offset = match self.mapper {
            Mapper::Konami => {
                self.banks[[0, 1, 0, 1, 2, 3, 2, 3][a / 8192]] as usize * 8192 + (a & 8191)
            }
            Mapper::KonamiScc => {
                self.banks[[2, 3, 0, 1, 2, 3, 0, 1][a / 8192]] as usize * 8192 + (a & 8191)
            }
            _ if !(0x4000..0xc000).contains(&address) => return 0xff,
            Mapper::Plain => a - 0x4000,
            Mapper::Ascii8 => self.banks[(a - 0x4000) / 8192] as usize * 8192 + (a & 8191),
            Mapper::Ascii16 => self.banks[(a - 0x4000) / 16384] as usize * 16384 + (a & 16383),
            Mapper::Auto => unreachable!(),
        };
        // The non-SCC Konami decoder has a fixed 5-bit bank space, even for
        // smaller ROMs. Absent banks float high instead of wrapping to ROM 0.
        if self.mapper == Mapper::Konami {
            self.rom.get(offset).copied().unwrap_or(0xff)
        } else {
            self.rom[offset & (self.rom.len() - 1)]
        }
    }
    pub fn write(&mut self, address: u16, value: u8) {
        if self.scc_visible && (0x9800..0xa000).contains(&address) {
            self.scc.as_mut().unwrap().write(address as u8, value);
            return;
        }
        match self.mapper {
            Mapper::Ascii8 if (0x6000..0x8000).contains(&address) => {
                self.banks[(address as usize - 0x6000) / 0x800] = value
            }
            Mapper::Ascii16 if (0x6000..0x6800).contains(&address) => self.banks[0] = value,
            Mapper::Ascii16 if (0x7000..0x7800).contains(&address) => self.banks[1] = value,
            Mapper::Konami if (0x6000..0xc000).contains(&address) => {
                self.banks[(address as usize - 0x4000) / 8192] = value & 31
            }
            Mapper::KonamiScc
                if (0x5000..0xb800).contains(&address) && address & 0x1800 == 0x1000 =>
            {
                let bank = (address as usize - 0x5000) / 8192;
                self.banks[bank] = value & 63;
                if bank == 2 {
                    self.scc_visible = value & 63 == 63;
                }
            }
            _ => {}
        }
    }
    pub fn size(&self) -> usize {
        self.rom.len()
    }
    pub fn from_file(path: &std::path::Path) -> Result<Self, String> {
        Self::from_file_with_mapper(path, Mapper::Auto)
    }
    pub fn from_file_with_mapper(path: &std::path::Path, mapper: Mapper) -> Result<Self, String> {
        let size = std::fs::metadata(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .len();
        if !(16384..=4 * 1024 * 1024).contains(&size) || !size.is_power_of_two() {
            return Err(format!(
                "Tamanho de ROM nao suportado: {size} bytes. Extraia o ZIP antes de abrir."
            ));
        }
        Self::with_mapper(
            std::fs::read(path).map_err(|e| e.to_string())?,
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            mapper,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rom(size: usize) -> Vec<u8> {
        let mut r: Vec<u8> = (0..size).map(|i| (i / 8192) as u8).collect();
        r[..2].copy_from_slice(b"AB");
        r
    }
    fn cart(m: Mapper) -> Cartridge {
        Cartridge::with_mapper(rom(131072), "test".into(), m).unwrap()
    }
    #[test]
    fn plain_mapping_and_validation() {
        for size in [16384, 32768] {
            let c = Cartridge::new(rom(size), "test".into()).unwrap();
            assert_eq!(c.read(0x4000), b'A');
            assert_eq!(c.read(0x8000), if size == 16384 { b'A' } else { 2 });
            assert_eq!(c.read(0x3fff), 255);
            assert_eq!(c.read(0xc000), 255);
        }
        assert!(Cartridge::new(vec![0; 131072], "bad".into()).is_err());
        assert!(Cartridge::with_mapper(rom(65536), "bad".into(), Mapper::Plain).is_err());
        assert!(Cartridge::with_mapper(rom(24576), "bad".into(), Mapper::Ascii8).is_err());
    }
    #[test]
    fn ascii8_windows_wrap_reset_and_boundaries() {
        let mut c = cart(Mapper::Ascii8);
        for (reg, dest, bank) in [
            (0x6000, 0x4002, 4),
            (0x6fff, 0x6002, 5),
            (0x7000, 0x8002, 6),
            (0x7fff, 0xa002, 7),
        ] {
            assert_eq!(c.read(dest), 0);
            c.write(reg, bank);
            assert_eq!(c.read(dest), bank);
        }
        c.write(0x5fff, 9);
        c.write(0x8000, 9);
        assert_eq!(c.read(0x4002), 4);
        c.write(0x6000, 255);
        assert_eq!(c.read(0x4002), 15);
        assert_eq!(c.read(0xc000), 255);
        c.reset();
        assert_eq!(c.read(0xa002), 0);
    }
    #[test]
    fn ascii16_windows_ignore_gaps_and_wrap() {
        let mut c = cart(Mapper::Ascii16);
        c.write(0x67ff, 3);
        c.write(0x77ff, 4);
        assert_eq!(c.read(0x4002), 6);
        assert_eq!(c.read(0x7fff), 7);
        assert_eq!(c.read(0x8002), 8);
        assert_eq!(c.read(0xbfff), 9);
        for a in [0x5fff, 0x6800, 0x6fff, 0x7800, 0x7fff] {
            c.write(a, 1);
        }
        assert_eq!(c.read(0x4002), 6);
        assert_eq!(c.read(0x8002), 8);
        c.write(0x7000, 255);
        assert_eq!(c.read(0x8002), 14);
        c.reset();
        assert_eq!(c.read(0x8002), 0);
    }
    #[test]
    fn konami_fixed_bank_and_mirrors() {
        let mut c = cart(Mapper::Konami);
        c.write(0x5fff, 7);
        assert_eq!(c.read(0x4002), 0);
        for (reg, dest, mirror, bank) in [
            (0x7fff, 0x6002, 0x2002, 6),
            (0x8000, 0x8002, 0xc002, 7),
            (0xbfff, 0xa002, 0xe002, 8),
        ] {
            c.write(reg, bank);
            assert_eq!(c.read(dest), bank);
            assert_eq!(c.read(mirror), bank);
        }
        assert_eq!(c.read(2), 0);
        c.write(0x6000, 255);
        assert_eq!(c.read(0x6002), 255);
        assert_eq!(c.read(0x2002), 255);
        c.write(0x6000, 33);
        assert_eq!(c.read(0x6002), 1);
        c.reset();
        assert_eq!(c.read(0x6002), 1);
    }
    #[test]
    fn scc_overlay_aliases_and_mapper_gaps() {
        let mut c = cart(Mapper::KonamiScc);
        for (reg, dest, mirror, bank) in [
            (0x57ff, 0x4002, 0xc002, 4),
            (0x7000, 0x6002, 0xe002, 5),
            (0x97ff, 0x8002, 0x0002, 6),
            (0xb000, 0xa002, 0x2002, 7),
        ] {
            c.write(reg, bank);
            assert_eq!(c.read(dest), bank);
            assert_eq!(c.read(mirror), bank);
        }
        for a in [0x5800, 0x6800, 0x7800, 0x8800, 0xb800] {
            c.write(a, 0);
        }
        assert_eq!(c.read(0x4002), 4);
        assert_eq!(c.read(0xa002), 7);
        c.write(0x9000, 255);
        c.write(0x9800, 0x42);
        assert_eq!(c.read(0x9900), 0x42);
        assert_eq!(c.read(0x1800), 15);
        assert_eq!(c.read(0x9880), 255);
        assert_eq!(c.read(0x98a0), 255);
        c.write(0x9000, 2);
        assert_eq!(c.read(0x9800), 2);
        c.write(0x9000, 63);
        assert_eq!(c.read(0x9800), 0x42);
        c.reset();
        assert_eq!(c.read(0x9800), 2);
    }
    #[test]
    fn autodetection_and_override() {
        for (reg, expected) in [
            (0x6800u16, Mapper::Ascii8),
            (0x6000, Mapper::Ascii16),
            (0xa000, Mapper::Konami),
            (0x9000, Mapper::KonamiScc),
        ] {
            let mut r = rom(65536);
            r[16..19].copy_from_slice(&[0x32, reg as u8, (reg >> 8) as u8]);
            assert_eq!(Cartridge::new(r, "test".into()).unwrap().mapper(), expected);
        }
        let mut r = rom(65536);
        assert!(Cartridge::new(r.clone(), "?".into()).is_err());
        r[16..22].copy_from_slice(&[0x32, 0, 0x90, 0x32, 0, 0xa0]);
        assert!(Cartridge::new(r.clone(), "tie".into()).is_err());
        assert!(Cartridge::with_mapper(r, "override".into(), Mapper::Konami).is_ok());
    }
}
