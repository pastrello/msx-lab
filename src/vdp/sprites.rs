use super::Vdp;
use crate::Model;

impl Vdp {
    pub(super) fn sprites(&self) -> (Vec<u8>, bool, Option<u8>) {
        let mut pixels = Vec::new();
        let mut collision = false;
        let mut overflow = None;
        for y in 0..self.dimensions().1 {
            let (row, c, o) = self.sprite_line(y);
            pixels.extend_from_slice(&row);
            collision |= c;
            overflow = overflow.or(o);
        }
        (pixels, collision, overflow)
    }
    pub(super) fn sprite_line(&self, y: usize) -> ([u8; 256], bool, Option<u8>) {
        let mut pixels = [0; 256];
        if self.screen() == 0
            || self.registers[1] & 0x40 == 0
            || (self.model == Model::Msx2 && self.registers[8] & 2 != 0)
        {
            return (pixels, false, None);
        }
        let mode2 = self.model == Model::Msx2 && self.screen() >= 4;
        let base = ((self.registers[11] as usize & 3) << 15) | ((self.registers[5] as usize) << 7);
        let base = if mode2 { base & !0x1ff } else { base };
        let colors = base & !0x3ff;
        let patterns = (self.registers[6] as usize & 63) * 0x800;
        let size = if self.registers[1] & 2 != 0 { 16 } else { 8 };
        let zoom = if self.registers[1] & 1 != 0 { 2 } else { 1 };
        let mut collision = false;
        let mut overflow = None;

        let mut count = 0;
        let mut occupied = [false; 256];
        let mut owner = [255; 256];
        let mut group = None;
        for n in 0..32 {
            let yy = self.byte(base + n * 4);
            if yy == if mode2 { 216 } else { 208 } {
                break;
            }
            let top = yy.wrapping_add(1).wrapping_sub(self.registers[23]) as usize;
            let line = (y + 256 - top) & 255;
            if line >= size * zoom {
                continue;
            }
            count += 1;
            if count > if mode2 { 8 } else { 4 } {
                if overflow.is_none() {
                    overflow = Some(n as u8);
                }
                break;
            }
            let row = line / zoom;
            let c = self.byte(if mode2 {
                colors + n * 16 + row
            } else {
                base + n * 4 + 3
            });
            let cc = mode2 && c & 0x40 != 0;
            if !cc {
                group = Some(n as u8);
            }
            let ic = mode2 && c & 0x20 != 0;
            let xx = self.byte(base + n * 4 + 1) as isize - if c & 0x80 != 0 { 32 } else { 0 };
            let pattern = self.byte(base + n * 4 + 2) as usize & if size == 16 { !3 } else { 255 };
            for column in 0..size {
                let bits = self.byte(patterns + pattern * 8 + row + (column / 8) * 16);
                if bits & (0x80 >> (column % 8)) == 0 {
                    continue;
                }
                for z in 0..zoom {
                    let x = xx + (column * zoom + z) as isize;
                    if !(0..256).contains(&x) {
                        continue;
                    }
                    let x = x as usize;
                    if !ic && !cc {
                        if occupied[x] {
                            collision = true;
                        }
                        occupied[x] = true;
                    }
                    if c & 15 == 0 {
                        continue;
                    }
                    let p = &mut pixels[x];
                    if let Some(group) = group {
                        if owner[x] == group {
                            *p |= c & 15;
                        } else if owner[x] == 255 {
                            *p = c & 15;
                            owner[x] = group;
                        }
                    }
                }
            }
        }
        (pixels, collision, overflow)
    }
    pub(super) fn overlay_sprite_line(&self, pixels: &mut [u32], y: usize) {
        let (width, _) = self.dimensions();
        let (sprites, _, _) = self.sprite_line(y);

        for x in 0..width {
            let c = sprites[x * 256 / width];
            if c != 0 {
                // SCREEN 8 uses fixed sprite colors; other modes use the palette.
                pixels[x] = if self.screen() == 8 {
                    // Fixed RGB333 color codes specified for GRAPHIC 7 sprites.
                    let rgb: [u16; 16] = [
                        0, 2, 192, 194, 48, 50, 240, 242, 482, 7, 448, 455, 56, 63, 504, 511,
                    ];
                    let rgb = rgb[c as usize];
                    Self::rgb3((rgb >> 6) as u8 & 7, (rgb >> 3) as u8 & 7, rgb as u8 & 7)
                } else if self.screen() == 6 {
                    self.color(if x & 1 == 0 { c >> 2 } else { c & 3 })
                } else {
                    self.color(c)
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mode2_line_colors_combination_and_limit() {
        let mut v = Vdp::new(Model::Msx2);
        v.registers[0] = 6;
        v.registers[1] = 0x40;
        v.registers[5] = 0xef;
        v.registers[6] = 15;
        v.vram[0x7800..0x7808].fill(0xff);
        for n in 0..9 {
            v.vram[0x7600 + n * 4..0x7604 + n * 4].copy_from_slice(&[9, 20, 0, 0]);
            v.vram[0x7400 + n * 16] = if n == 1 { 0x44 } else { 2 };
        }
        v.vram[0x7624] = 216;
        let (s, c, o) = v.sprites();
        assert_eq!(s[10 * 256 + 20], 6);
        assert!(c);
        assert_eq!(o, Some(8));
        assert_eq!(s[11 * 256 + 20], 0);
    }
    #[test]
    fn sprite_priority_collision_overflow_and_clear() {
        let mut v = Vdp::default();
        v.registers[1] = 0x40;
        v.registers[5] = 0x20;
        v.registers[6] = 3;
        v.vram[0x1800] = 0xff;
        for n in 0..5 {
            v.vram[0x1000 + n * 4..0x1004 + n * 4].copy_from_slice(&[9, 20, 0, (n + 1) as u8]);
        }
        v.vram[0x1014] = 208;
        assert_eq!(v.sprites().0[10 * 256 + 20], 1);
        v.vblank();
        assert_eq!(v.read_status() & 0x7f, 0x64);
        assert_eq!(v.read_status() & 0xe0, 0);
    }
    #[test]
    fn sprite_early_clock_magnification_and_quadrants() {
        let mut v = Vdp::default();
        v.registers[1] = 0x43;
        v.registers[5] = 0x20;
        v.registers[6] = 3;
        v.vram[0x1000..0x1005].copy_from_slice(&[255, 31, 3, 0x8f, 208]);
        v.vram[0x1800] = 0x80;
        v.vram[0x1810] = 0x80;
        let s = v.sprites().0;
        assert_eq!(s[0], 15);
        assert_eq!(s[15], 15);
        assert_eq!(s[1], 0);
    }
}
