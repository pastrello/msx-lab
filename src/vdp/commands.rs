use super::Vdp;

#[derive(Clone, Copy)]
pub(super) struct Transfer {
    command: u8,
    x: usize,
    y: usize,
    start_x: usize,
    columns: usize,
    remaining_x: usize,
    remaining_y: usize,
    dx: isize,
    dy: isize,
    step: usize,
}
impl Vdp {
    fn packing(&self) -> (usize, usize) {
        match self.screen() {
            5 => (256, 2),
            6 => (512, 4),
            7 => (512, 2),
            _ => (256, 1),
        }
    }
    fn pixel_address(&self, x: usize, y: usize) -> (usize, usize, u8) {
        let (width, pack) = self.packing();
        let bits = 8 / pack;
        (
            self.physical(y * (width / pack) + (x % width) / pack),
            (pack - 1 - x % pack) * bits,
            ((1u16 << bits) - 1) as u8,
        )
    }
    pub(super) fn point(&self, x: usize, y: usize) -> u8 {
        let (a, shift, mask) = self.pixel_address(x, y);
        (self.vram[a] >> shift) & mask
    }
    fn pset(&mut self, x: usize, y: usize, color: u8, op: u8) {
        let (a, shift, mask) = self.pixel_address(x, y);
        let color = color & mask;
        if op & 8 != 0 && color == 0 {
            return;
        }
        let old = (self.vram[a] >> shift) & mask;
        let result = match op & 7 {
            0 => color,
            1 => old & color,
            2 => old | color,
            3 => old ^ color,
            4 => !color,
            _ => return,
        } & mask;
        self.vram[a] = (self.vram[a] & !(mask << shift)) | (result << shift);
    }
    fn coord(&self, r: usize) -> usize {
        self.registers[r] as usize
            | (((self.registers[r + 1] & if r == 34 || r == 38 || r == 42 { 3 } else { 1 })
                as usize)
                << 8)
    }
    fn finish_command(&mut self) {
        self.transfer = None;
        self.statuses[2] &= !0x81;
        self.registers[46] = 0;
    }
    pub(super) fn command(&mut self, command: u8) {
        self.finish_command();
        if command >> 4 == 0 || self.screen() < 5 {
            return;
        }
        self.registers[46] = command;
        let (sx, sy, dx, dy) = (
            self.coord(32),
            self.coord(34),
            self.coord(36),
            self.coord(38),
        );
        let (nx, ny) = (self.coord(40), self.coord(42));
        let arg = self.registers[45];
        let ix = if arg & 4 != 0 { -1isize } else { 1 };
        let iy = if arg & 8 != 0 { -1isize } else { 1 };
        let color = self.registers[44];
        let (width, pack) = self.packing();
        let high = command >= 0xc0;
        let step = if high { pack } else { 1 };
        let start_x = if command >> 4 == 0xa { sx } else { dx };
        let start_y = if command >> 4 == 0xa { sy } else { dy };
        let start_x = start_x & !(step - 1);
        let edge = if ix > 0 {
            width.saturating_sub(start_x)
        } else {
            start_x + step
        };
        let columns = if command >> 4 == 0xe {
            edge / step
        } else {
            (if nx == 0 { 512 } else { nx } / step)
                .max(1)
                .min(edge / step)
        };
        let rows = if ny == 0 { 1024 } else { ny };
        if columns == 0 {
            self.finish_command();
            return;
        }
        if matches!(command >> 4, 0xa | 0xb | 0xf) {
            self.transfer = Some(Transfer {
                command,
                x: start_x,
                y: start_y,
                start_x,
                columns,
                remaining_x: columns,
                remaining_y: rows,
                dx: ix,
                dy: iy,
                step,
            });
            self.statuses[2] |= 0x81;
            if command >> 4 == 0xa {
                self.statuses[7] = self.point(sx, sy);
            } else {
                self.transfer_write(color);
            }
            return;
        }
        match command >> 4 {
            4 => self.statuses[7] = self.point(sx, sy),
            5 => self.pset(dx, dy, color, command & 15),
            6 => {
                let mut x = sx as isize;
                let mut found = false;
                while (0..width as isize).contains(&x) {
                    if (self.point(x as usize, sy) == color) == (arg & 2 == 0) {
                        found = true;
                        break;
                    }
                    x += ix;
                }
                self.statuses[2] = (self.statuses[2] & !0x10) | if found { 0x10 } else { 0 };
                self.statuses[8] = x as u8;
                self.statuses[9] = ((x as u16 >> 8) & 1) as u8;
            }
            7 => {
                let (mut x, mut y) = (dx as isize, dy as isize);
                let mut error = (nx / 2) as isize;
                for _ in 0..=nx {
                    if !(0..width as isize).contains(&x) {
                        break;
                    }
                    self.pset(x as usize, y as usize & 1023, color, command & 15);
                    if arg & 1 == 0 {
                        x += ix;
                    } else {
                        y += iy;
                    }
                    error -= ny as isize;
                    if error < 0 {
                        error += nx.max(1) as isize;
                        if arg & 1 == 0 {
                            y += iy;
                        } else {
                            x += ix;
                        }
                    }
                }
            }
            8 | 9 | 0xc | 0xd | 0xe => {
                for row in 0..rows {
                    let yy = dy.wrapping_add_signed(iy * row as isize) & 1023;
                    let source_y = sy.wrapping_add_signed(iy * row as isize) & 1023;
                    for col in 0..columns {
                        let x = start_x.wrapping_add_signed(ix * (col * step) as isize);
                        let source_x = if command >> 4 == 0xe {
                            x
                        } else {
                            (sx & !(step - 1)).wrapping_add_signed(ix * (col * step) as isize)
                        };
                        if matches!(command >> 4, 9 | 0xd) && source_x >= width {
                            break;
                        }
                        if high {
                            let (a, _, _) = self.pixel_address(x, yy);
                            self.vram[a] = if command >> 4 == 0xc {
                                color
                            } else {
                                let (sa, _, _) = self.pixel_address(source_x, source_y);
                                self.vram[sa]
                            };
                        } else {
                            let c = if command >> 4 == 8 {
                                color
                            } else {
                                self.point(source_x, source_y)
                            };
                            self.pset(x, yy, c, command & 15);
                        }
                    }
                }
            }
            _ => {}
        }
        self.finish_command();
    }
    fn advance_transfer(&mut self, mut t: Transfer) {
        t.remaining_x -= 1;
        if t.remaining_x == 0 {
            t.remaining_y -= 1;
            if t.remaining_y == 0 {
                self.finish_command();
                return;
            }
            t.remaining_x = t.columns;
            t.x = t.start_x;
            t.y = t.y.wrapping_add_signed(t.dy) & 1023;
        } else {
            t.x = t.x.wrapping_add_signed(t.dx * t.step as isize);
        }
        if t.command >> 4 == 0xa {
            self.statuses[7] = self.point(t.x, t.y);
        }
        self.transfer = Some(t);
    }
    pub(super) fn transfer_write(&mut self, value: u8) {
        if let Some(t) = self.transfer {
            match t.command >> 4 {
                0xb => self.pset(t.x, t.y, value, t.command & 15),
                0xf => {
                    let (a, _, _) = self.pixel_address(t.x, t.y);
                    self.vram[a] = value;
                }
                _ => return,
            }
            self.advance_transfer(t);
        }
    }
    pub(super) fn transfer_read(&mut self) -> u8 {
        let value = self.statuses[7];
        if let Some(t) = self.transfer
            && t.command >> 4 == 0xa
        {
            self.advance_transfer(t);
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;
    #[test]
    fn bitmap_fill_copy_and_logical_operations() {
        let mut v = Vdp::new(Model::Msx2);
        v.registers[0] = 6;
        v.registers[40] = 4;
        v.registers[42] = 2;
        v.registers[44] = 3;
        v.command(0x80);
        assert_eq!(v.point(3, 1), 3);
        assert_eq!(v.point(4, 1), 0);
        v.registers[36] = 10;
        v.command(0x90);
        assert_eq!(v.point(13, 1), 3);
        v.registers[44] = 5;
        v.command(0x53);
        assert_eq!(v.point(10, 0), 6);
        v.registers[44] = 0;
        v.command(0x58);
        assert_eq!(v.point(10, 0), 6);
    }
    #[test]
    fn cpu_transfers_handshake_and_readback() {
        let mut v = Vdp::new(Model::Msx2);
        v.registers[0] = 14;
        v.registers[40] = 2;
        v.registers[42] = 1;
        v.registers[44] = 12;
        v.command(0xf0);
        assert_eq!(v.statuses[2] & 0x81, 0x81);
        v.write_register(44, 34);
        assert_eq!(v.statuses[2] & 0x81, 0);
        v.command(0xa0);
        assert_eq!(v.transfer_read(), 12);
        assert_eq!(v.transfer_read(), 34);
        assert_eq!(v.statuses[2] & 0x81, 0);
    }
    #[test]
    fn line_and_screen_packing() {
        for mode in [6, 8, 10, 14] {
            let mut v = Vdp::new(Model::Msx2);
            v.registers[0] = mode;
            v.registers[40] = 10;
            v.registers[42] = 10;
            v.registers[44] = 3;
            v.command(0x70);
            assert_eq!(v.point(10, 10), 3);
            assert_eq!(v.point(11, 10), 0);
            v.pset(1, 0, 1, 0);
            assert_eq!(v.point(1, 0), 1);
            assert_eq!(v.point(0, 0), 3);
        }
    }
}
