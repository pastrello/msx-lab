pub const WIDTH: usize = 256;
pub const HEIGHT: usize = 192;
pub const PALETTE: [u32; 16] = [
    0x000000, 0x000000, 0x3eb849, 0x74d07d, 0x5955e0, 0x8076f1, 0xb95e51, 0x65dbef, 0xdb6559,
    0xff897d, 0xccc35e, 0xded087, 0x3aa241, 0xb766b5, 0xcccccc, 0xffffff,
];

use crate::Model;
mod commands;
mod sprites;
/// TMS9918 / V9938 interface. Command execution and raster timing are approximate.
pub struct Vdp {
    pub model: Model,
    pub vram: Vec<u8>,
    pub registers: [u8; 64],
    palette: [u32; 16],
    palette_latch: Option<u8>,
    statuses: [u8; 16],
    transfer: Option<commands::Transfer>,
    address: usize,
    latch: Option<u8>,
    read_buffer: u8,
    status: u8,
    raster_cycle: u64,
    scanout: Vec<u32>,
    scan_width: usize,
    scan_height: usize,
    completed: Option<(usize, usize, Vec<u32>)>,
    line_match_remaining: u64,
}
impl Default for Vdp {
    fn default() -> Self {
        Self::new(Model::Msx1)
    }
}
impl Vdp {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            vram: vec![
                0;
                if model == Model::Msx2 {
                    0x20000
                } else {
                    0x4000
                }
            ],
            registers: [0; 64],
            palette: PALETTE,
            palette_latch: None,
            statuses: [0; 16],
            transfer: None,
            address: 0,
            latch: None,
            read_buffer: 0,
            status: 0x1f,
            raster_cycle: 0,
            scanout: vec![0; 512 * 212],
            scan_width: 256,
            scan_height: 192,
            completed: None,
            line_match_remaining: 0,
        }
    }
    pub fn write_control(&mut self, value: u8) {
        if let Some(first) = self.latch.take() {
            if value & 0x80 != 0 {
                self.write_register(
                    value & if self.model == Model::Msx2 { 63 } else { 7 },
                    first,
                );
            } else {
                self.address = ((self.registers[14] as usize & 7) << 14)
                    | (((value as usize) & 0x3f) << 8)
                    | first as usize;
                if value & 0x40 == 0 {
                    self.read_buffer = self.byte(self.address);
                    self.increment_address();
                }
            }
        } else {
            self.latch = Some(value);
        }
    }
    pub fn write_data(&mut self, value: u8) {
        self.latch = None;
        let address = self.physical(self.address);
        self.vram[address] = value;
        self.read_buffer = value;
        self.increment_address();
    }
    pub fn read_data(&mut self) -> u8 {
        self.latch = None;
        let value = self.read_buffer;
        self.read_buffer = self.byte(self.address);
        self.increment_address();
        value
    }
    pub fn read_status(&mut self) -> u8 {
        self.latch = None;
        let index = self.registers[15] as usize & 15;
        if self.model == Model::Msx2 && index != 0 {
            if index == 7 {
                return self.transfer_read();
            }
            let value = if index == 1 && self.registers[0] & 0x10 == 0 {
                (self.statuses[1] & !1) | u8::from(self.line_match_remaining > 0)
            } else {
                self.statuses[index]
            };
            if index == 1 {
                self.statuses[1] &= !1;
            }
            return value;
        }
        let value = self.status;
        self.status &= 0x1f;
        self.latch = None;
        value
    }
    pub fn vblank(&mut self) {
        let (_, collision, overflow) = self.sprites();
        if collision {
            self.status |= 0x20;
        }
        if self.status & 0xc0 == 0 {
            self.status = (self.status & 0xe0) | overflow.unwrap_or(31);
            if overflow.is_some() {
                self.status |= 0x40;
            }
        }
        self.status |= 0x80;
    }
    pub fn frame_cycles(&self) -> u64 {
        228 * if self.model == Model::Msx2 && self.registers[9] & 2 != 0 {
            313
        } else {
            262
        }
    }
    pub fn advance(&mut self, mut cycles: u64) {
        // Render each line before its IRQ handler changes page/scroll/palette.
        // CPU/VRAM arbitration and changes within a line remain approximate.
        while cycles > 0 {
            let step = cycles.min(228 - self.raster_cycle % 228);
            if self.raster_cycle == 0 {
                self.scan_height = self.dimensions().1;
                self.scan_width = 256;
            }
            self.raster_cycle += step;
            self.line_match_remaining = self.line_match_remaining.saturating_sub(step);
            cycles -= step;
            if self.raster_cycle.is_multiple_of(228) {
                let line = (self.raster_cycle / 228 - 1) as usize;
                if line < self.scan_height {
                    let pixels = self.render_line(line);
                    self.scan_width = self.scan_width.max(pixels.len());
                    for x in 0..512 {
                        self.scanout[line * 512 + x] = pixels[x * pixels.len() / 512];
                    }
                    let (_, collision, overflow) = self.sprite_line(line);
                    if collision {
                        self.status |= 0x20;
                    }
                    if self.status & 0x40 == 0 {
                        self.status = (self.status & 0xe0) | overflow.unwrap_or(31);
                        if overflow.is_some() {
                            self.status |= 0x40;
                        }
                    }
                }
                if self.model == Model::Msx2
                    && line < 256
                    && (line as u8).wrapping_add(self.registers[23]) == self.registers[19]
                {
                    self.line_match_remaining = 48;
                    if self.registers[0] & 0x10 != 0 {
                        self.statuses[1] |= 1;
                    }
                }
                if line + 1 == self.scan_height {
                    self.status |= 0x80;
                    let mut frame = Vec::with_capacity(self.scan_width * self.scan_height);
                    for y in 0..self.scan_height {
                        for x in 0..self.scan_width {
                            frame.push(self.scanout[y * 512 + x * 512 / self.scan_width]);
                        }
                    }
                    self.completed = Some((self.scan_width, self.scan_height, frame));
                }
                if self.raster_cycle >= self.frame_cycles() {
                    self.raster_cycle = 0;
                    self.statuses[2] ^= 2;
                }
            }
        }
        let line = self.raster_cycle / 228;
        let height = self.scan_height as u64;
        self.statuses[2] = (self.statuses[2] & !0x60)
            | 0x0c
            | if line >= height { 0x40 } else { 0 }
            | if self.raster_cycle % 228 >= 171 {
                0x20
            } else {
                0
            };
    }
    pub fn interrupt(&self) -> bool {
        (self.status & 0x80 != 0 && self.registers[1] & 0x20 != 0)
            || (self.model == Model::Msx2
                && self.statuses[1] & 1 != 0
                && self.registers[0] & 0x10 != 0)
    }
    fn byte(&self, address: usize) -> u8 {
        self.vram[self.physical(address)]
    }
    fn physical(&self, address: usize) -> usize {
        let address = address & (self.vram.len() - 1);
        let address = if matches!(self.screen(), 7 | 8) {
            (address >> 1) | ((address & 1) << 16)
        } else {
            address
        };
        address & (self.vram.len() - 1)
    }
    fn increment_address(&mut self) {
        let low = (self.address + 1) & 0x3fff;
        if low == 0 && self.model == Model::Msx2 && self.screen() >= 4 {
            self.registers[14] = (self.registers[14] + 1) & 7;
        }
        self.address = ((self.registers[14] as usize & 7) << 14) | low;
    }
    pub fn write_register(&mut self, index: u8, value: u8) {
        let index = (index & 63) as usize;
        self.registers[index] = value;
        // Unlike vertical IRQ, horizontal IRQ must not remain pending while IE1
        // is disabled. Otherwise re-enabling it in vblank re-runs the split ISR.
        if index == 0 && value & 0x10 == 0 {
            self.statuses[1] &= !1;
        }
        if index == 14 {
            self.address = (self.address & 0x3fff) | ((value as usize & 7) << 14);
        }
        if index == 16 {
            self.palette_latch = None;
        }
        if index == 44 {
            self.transfer_write(value);
        }
        if index == 46 {
            self.command(value);
        }
    }
    pub fn write_indirect(&mut self, value: u8) {
        if self.model != Model::Msx2 {
            return;
        }
        let index = self.registers[17] & 63;
        if index != 17 {
            self.write_register(index, value);
        }
        if self.registers[17] & 0x80 == 0 {
            self.registers[17] = (index + 1) & 63;
        }
    }
    pub fn write_palette(&mut self, value: u8) {
        if self.model != Model::Msx2 {
            return;
        }
        if let Some(rb) = self.palette_latch.take() {
            self.palette[(self.registers[16] & 15) as usize] =
                Self::rgb3((rb >> 4) & 7, value & 7, rb & 7);
            self.registers[16] = (self.registers[16] + 1) & 15;
        } else {
            self.palette_latch = Some(value);
        }
    }
    fn rgb3(r: u8, g: u8, b: u8) -> u32 {
        ((r as u32 * 255 / 7) << 16) | ((g as u32 * 255 / 7) << 8) | (b as u32 * 255 / 7)
    }
    fn rgb8(c: u8) -> u32 {
        Self::rgb3((c >> 2) & 7, c >> 5, [0, 2, 4, 7][(c & 3) as usize])
    }
    /// BASIC screen number; text width is reported separately.
    pub fn screen(&self) -> u8 {
        if self.registers[1] & 0x10 != 0 {
            return 0;
        }
        if self.registers[1] & 8 != 0 {
            return 3;
        }
        match self.registers[0] & if self.model == Model::Msx2 { 14 } else { 2 } {
            2 => 2,
            4 => 4,
            6 => 5,
            8 => 6,
            10 => 7,
            14 => 8,
            _ => 1,
        }
    }
    pub fn dimensions(&self) -> (usize, usize) {
        let wide = matches!(self.screen(), 6 | 7)
            || (self.screen() == 0 && self.model == Model::Msx2 && self.registers[0] & 4 != 0);
        (
            if wide { 512 } else { 256 },
            if self.model == Model::Msx2 && self.registers[9] & 128 != 0 {
                212
            } else {
                192
            },
        )
    }
    fn color(&self, c: u8) -> u32 {
        self.palette[if c & 15 == 0 && (self.model == Model::Msx1 || self.registers[8] & 32 == 0) {
            (self.registers[7] & 15) as usize
        } else {
            (c & 15) as usize
        }]
    }
    /// Last completed raster frame; direct snapshots are available for diagnostics.
    pub fn render(&self) -> Vec<u32> {
        self.completed
            .as_ref()
            .map_or_else(|| self.render_snapshot(), |f| f.2.clone())
    }
    pub fn output_dimensions(&self) -> (usize, usize) {
        self.completed
            .as_ref()
            .map_or_else(|| self.dimensions(), |f| (f.0, f.1))
    }
    pub fn render_snapshot(&self) -> Vec<u32> {
        (0..self.dimensions().1)
            .flat_map(|y| self.render_line(y))
            .collect()
    }
    fn render_line(&self, display_y: usize) -> Vec<u32> {
        let (width, _) = self.dimensions();
        let mut pixels = vec![
            if self.screen() == 8 {
                Self::rgb8(self.registers[7])
            } else {
                self.color(0)
            };
            width
        ];
        if self.registers[1] & 0x40 == 0 {
            return pixels;
        }
        let text = self.registers[1] & 0x10 != 0;
        if self.screen() >= 5 {
            let page_y = if matches!(self.screen(), 7 | 8) {
                (self.registers[2] as usize & 0x20) * 8
            } else {
                (self.registers[2] as usize & 0x60) * 8
            };
            let y = display_y;
            for (x, pixel) in pixels.iter_mut().enumerate() {
                let c = self.point(x, page_y + ((y + self.registers[23] as usize) & 255));
                *pixel = if self.screen() == 8 {
                    Self::rgb8(c)
                } else {
                    self.color(c)
                };
            }
            self.overlay_sprite_line(&mut pixels, display_y);
            return pixels;
        }
        let multicolor = self.registers[1] & 8 != 0;
        let graphics2 = matches!(self.screen(), 2 | 4);
        let names = (self.registers[2] as usize & if width == 512 { 0x7c } else { 0x7f }) * 0x400;
        let patterns = (self.registers[4] as usize & 7) * 0x800;
        let colors = self.registers[3] as usize * 64;

        let y = (display_y + self.registers[23] as usize) & 255;
        for (x, pixel) in pixels.iter_mut().enumerate() {
            let margin = if width == 512 { 16 } else { 8 };
            if text && !(margin..width - margin).contains(&x) {
                continue;
            }
            let (column, bit, columns) = if text {
                (
                    (x - margin) / 6,
                    (x - margin) % 6,
                    if width == 512 { 80 } else { 40 },
                )
            } else {
                (x / 8, x % 8, 32)
            };
            let name = self.byte(names + (y / 8) * columns + column) as usize;
            let (pattern, color) = if text {
                (self.byte(patterns + name * 8 + y % 8), self.registers[7])
            } else if multicolor {
                let c = self.byte(patterns + name * 8 + (y % 32) / 4);
                *pixel = self.color(if bit < 4 { c >> 4 } else { c & 15 });
                continue;
            } else if graphics2 {
                let offset = (y / 64) * 0x800 + name * 8 + y % 8;
                let pbase = (self.registers[4] as usize & 4) * 0x800;
                let pmask = (self.registers[4] as usize & 3) * 0x800 + 0x7ff;
                let cbase = (self.registers[3] as usize & 0x80) * 64;
                let cmask = (self.registers[3] as usize & 0x7f) * 64 + 63;
                (
                    self.byte(pbase + (offset & pmask)),
                    self.byte(cbase + (offset & cmask)),
                )
            } else {
                (
                    self.byte(patterns + name * 8 + y % 8),
                    self.byte(colors + name / 8),
                )
            };
            *pixel = self.color(if pattern & (0x80 >> bit) != 0 {
                color >> 4
            } else {
                color & 15
            });
        }
        self.overlay_sprite_line(&mut pixels, display_y);
        pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanout_preserves_page_scroll_palette_and_vram_before_split() {
        let mut v = Vdp::new(Model::Msx2);
        v.write_register(0, 6);
        v.write_register(1, 0x40);
        v.write_register(8, 2);
        v.write_register(2, 0x1f);
        v.vram[..0x8000].fill(0x22);
        v.vram[0x8000..0x10000].fill(0x33);
        v.vram[0x9000..0x9080].fill(0x55); // page 1, source line 32
        v.advance(16 * 228);
        v.vram[..0x8000].fill(0x44); // must not change rows already scanned
        v.write_register(2, 0x3f);
        v.write_register(23, 16);
        v.write_register(16, 5);
        v.write_palette(0x70);
        v.write_palette(0);
        v.advance(176 * 228);
        let frame = v.render();
        assert_eq!(frame[0], PALETTE[2]);
        assert_eq!(frame[15 * 256], PALETTE[2]);
        assert_eq!(frame[16 * 256], 0xff0000);
        assert_eq!(frame[17 * 256], PALETTE[3]);
        assert_ne!(frame[0], v.render_snapshot()[0]);
    }
    #[test]
    fn scanout_preserves_sprite_enable_and_frame_dimensions() {
        let mut v = Vdp::new(Model::Msx2);
        v.write_register(0, 6);
        v.write_register(1, 0x40);
        v.write_register(5, 0xef);
        v.write_register(6, 15);
        v.vram[0x7600..0x7605].copy_from_slice(&[255, 10, 0, 0, 216]);
        v.vram[0x7400..0x7408].fill(15);
        v.vram[0x7800..0x7808].fill(255);
        v.advance(4 * 228);
        v.write_register(8, 2);
        v.advance(188 * 228);
        let frame = v.render();
        assert_eq!(frame[3 * 256 + 10], PALETTE[15]);
        assert_eq!(frame[4 * 256 + 10], PALETTE[0]);
        v.advance(70 * 228);
        v.write_register(0, 8);
        v.advance(192 * 228);
        v.write_register(0, 6); // vblank mode change must not resize a finished frame
        assert_eq!(v.output_dimensions(), (512, 192));
        assert_eq!(v.render().len(), 512 * 192);
    }
    #[test]
    fn disabled_line_irq_does_not_latch_or_reappear_on_enable() {
        let mut v = Vdp::new(Model::Msx2);
        v.write_register(19, 0);
        v.write_register(15, 1);
        v.advance(228);
        assert_eq!(v.read_status() & 1, 1); // disabled IE1 exposes a short comparator pulse
        assert_eq!(v.read_status() & 1, 1);
        v.advance(48);
        assert_eq!(v.read_status() & 1, 0);
        v.write_register(0, 0x10);
        assert!(!v.interrupt());
        v.write_register(19, 2);
        v.advance(2 * 228 - 48);
        assert!(v.interrupt());
        v.write_register(0, 0);
        assert!(!v.interrupt());
        v.write_register(0, 0x10);
        assert!(!v.interrupt());
    }
    #[test]
    fn line_compare_wraps_scroll_and_runs_in_bottom_border() {
        let mut v = Vdp::new(Model::Msx2);
        v.write_register(0, 0x10);
        v.write_register(19, 4);
        v.write_register(23, 32);
        // (228 + 32) mod 256 = 4. Line 228 lies below the visible image.
        v.advance(228 * 228);
        assert!(!v.interrupt());
        v.advance(228);
        assert!(v.interrupt());
        v.write_register(15, 1);
        assert_eq!(v.read_status() & 1, 1);
        assert!(!v.interrupt());
    }
    #[test]
    fn v9938_palette_indirect_and_banked_vram() {
        let mut v = Vdp::new(Model::Msx2);
        v.write_register(16, 15);
        v.write_palette(0x70);
        v.write_palette(0);
        assert_eq!(v.palette[15], 0xff0000);
        assert_eq!(v.registers[16], 0);
        v.write_register(17, 0x87);
        v.write_indirect(0x42);
        assert_eq!(v.registers[7], 0x42);
        assert_eq!(v.registers[17], 0x87);
        v.write_register(17, 18);
        v.write_indirect(3);
        assert_eq!(v.registers[17], 19);
        v.write_register(0, 6);
        v.write_register(14, 3);
        v.write_control(255);
        v.write_control(0x7f);
        v.write_data(0xab);
        v.write_data(0xcd);
        assert_eq!(v.vram[0xffff], 0xab);
        assert_eq!(v.vram[0x10000], 0xcd);
        assert_eq!(v.registers[14], 4);
    }
    #[test]
    fn v9938_planar_mapping_and_dimensions() {
        let mut v = Vdp::new(Model::Msx2);
        v.registers[0] = 10;
        v.registers[9] = 128;
        v.write_control(0);
        v.write_control(0x40);
        v.write_data(0x12);
        v.write_data(0x34);
        assert_eq!(v.vram[0], 0x12);
        assert_eq!(v.vram[0x10000], 0x34);
        assert_eq!(v.physical(0x20001), 0x10000);
        assert_eq!(v.dimensions(), (512, 212));
        v.registers[0] = 4;
        v.registers[1] = 0x10;
        assert_eq!(v.dimensions(), (512, 212));
    }
    #[test]
    fn raster_interrupt_acknowledgement() {
        let mut v = Vdp::new(Model::Msx2);
        v.registers[0] = 0x10;
        v.registers[19] = 0;
        for _ in 0..57 {
            v.advance(4);
        }
        assert!(v.interrupt());
        v.registers[15] = 1;
        assert_eq!(v.read_status() & 1, 1);
        assert!(!v.interrupt());
        v.registers[1] = 0x20;
        for _ in 0..(191 * 57) {
            v.advance(4);
        }
        assert!(v.interrupt());
        v.registers[15] = 2;
        assert_ne!(v.read_status() & 0x40, 0);
        v.registers[15] = 0;
        v.read_status();
        assert!(!v.interrupt());
    }
    #[test]
    fn read_ahead_and_wrap() {
        let mut v = Vdp::default();
        v.write_control(0xff);
        v.write_control(0x7f);
        v.write_data(12);
        v.write_data(34);
        v.write_control(0xff);
        v.write_control(0x3f);
        assert_eq!(v.read_data(), 12);
        assert_eq!(v.read_data(), 34);
    }
    #[test]
    fn interrupt_acknowledgement() {
        let mut v = Vdp::default();
        v.registers[1] = 0x20;
        v.vblank();
        assert!(v.interrupt());
        assert_ne!(v.read_status() & 0x80, 0);
        assert!(!v.interrupt());
    }
    #[test]
    fn text_and_graphics_pixels() {
        let mut v = Vdp::default();
        v.registers[..8].copy_from_slice(&[0, 0x50, 0, 0, 1, 0, 0, 0xf4]);
        v.vram[0] = 1;
        v.vram[0x808] = 0x80;
        let p = v.render();
        assert_eq!(p[8], PALETTE[15]);
        assert_eq!(p[9], PALETTE[4]);
        assert_eq!(p[0], PALETTE[4]);
        v.registers[1] = 0x40;
        v.registers[3] = 0x80;
        v.vram[0x2000] = 0x24;
        assert_eq!(v.render()[0], PALETTE[2]);
    }
}
