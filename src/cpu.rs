//! CPU adapter. The MSX interrupt bus is undriven (FF), so IM0 executes RST 38.
//! Interrupt acknowledgement is handled at instruction boundaries here, including
//! the EI delay. This also avoids upstream z80 2.0's excessive IM0 cycle charge.
use crate::bus::Bus;
use std::cell::RefCell;
use z80::{Z80, Z80_io};

pub struct Cpu {
    core: Z80,
    cycles: u64,
    irq: bool,
    inhibit_irq: bool,
}
impl Default for Cpu {
    fn default() -> Self {
        let mut core = Z80::new();
        core.init();
        Self {
            core,
            cycles: 0,
            irq: false,
            inhibit_irq: false,
        }
    }
}
impl Cpu {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn pc(&self) -> u16 {
        self.core.pc
    }
    pub fn cycle_count(&self) -> u64 {
        self.cycles
    }
    pub fn signal_interrupt(&mut self, active: bool) {
        self.irq = active;
    }
    pub fn execute_instruction(&mut self, bus: &mut Bus) {
        let cycles = if self.irq && self.core.iff1 && !self.inhibit_irq {
            self.core.iff1 = false;
            self.core.iff2 = false;
            self.core.halted = false;
            self.core.r = (self.core.r & 0x80) | (self.core.r.wrapping_add(1) & 0x7f);
            self.core.sp = self.core.sp.wrapping_sub(1);
            bus.poke(self.core.sp, (self.core.pc >> 8) as u8);
            self.core.sp = self.core.sp.wrapping_sub(1);
            bus.poke(self.core.sp, self.core.pc as u8);
            if self.core.interrupt_mode == 2 {
                let vector = ((self.core.i as u16) << 8) | 0xff;
                self.core.pc =
                    u16::from_le_bytes([bus.peek(vector), bus.peek(vector.wrapping_add(1))]);
                19
            } else {
                self.core.pc = 0x38;
                13
            }
        } else {
            // Upstream checks INT after each instruction; this adapter checks before
            // the next one, so explicitly preserve the one-instruction EI shadow.
            let mut pc = self.core.pc;
            for _ in 0..65536 {
                if !matches!(bus.peek(pc), 0xdd | 0xfd) {
                    break;
                }
                pc = pc.wrapping_add(1);
            }
            self.inhibit_irq = !self.core.halted && bus.peek(pc) == 0xfb;
            self.core.step(&mut Io(RefCell::new(bus))) as u64
        };
        self.cycles += cycles;
    }
}
struct Io<'a>(RefCell<&'a mut Bus>);
impl Z80_io for Io<'_> {
    fn read_byte(&self, address: u16) -> u8 {
        self.0.borrow().peek(address)
    }
    fn write_byte(&mut self, address: u16, value: u8) {
        self.0.get_mut().poke(address, value);
    }
    fn port_in(&self, address: u16) -> u8 {
        self.0.borrow_mut().port_in(address)
    }
    fn port_out(&mut self, address: u16, value: u8) {
        self.0.get_mut().port_out(address, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn machine(code: &[u8]) -> (Cpu, Bus) {
        let mut bus = Bus::new(&vec![0; 32768]).unwrap();
        bus.slots = 0xff;
        for (i, b) in code.iter().enumerate() {
            bus.poke(i as u16, *b);
        }
        (Cpu::new(), bus)
    }
    #[test]
    fn im0_im1_im2_acknowledge_push_pc_and_take_correct_cycles() {
        for (opcode, vector, cycles) in [(0x46, 0x38, 13), (0x56, 0x38, 13), (0x5e, 0x1234, 19)] {
            let (mut cpu, mut b) = machine(&[0x31, 0, 0xf0, 0xed, opcode, 0xfb, 0, 0x76]);
            b.poke(0xff, 0x34);
            b.poke(0x100, 0x12);
            for _ in 0..5 {
                cpu.execute_instruction(&mut b);
            }
            assert!(cpu.core.halted);
            let before = cpu.cycle_count();
            cpu.signal_interrupt(true);
            cpu.execute_instruction(&mut b);
            assert_eq!(cpu.pc(), vector);
            assert_eq!(cpu.cycle_count() - before, cycles);
            assert_eq!(b.peek(0xeffe), 8);
            assert_eq!(b.peek(0xefff), 0);
            assert!(!cpu.core.iff1);
            assert!(!cpu.core.halted);
        }
    }
    #[test]
    fn ei_delay_di_and_halt_keep_time() {
        let (mut cpu, mut b) = machine(&[0xfb, 0, 0xf3, 0x76]);
        cpu.signal_interrupt(true);
        cpu.execute_instruction(&mut b);
        assert_eq!(cpu.pc(), 1);
        cpu.execute_instruction(&mut b);
        assert_eq!(cpu.pc(), 2);
        cpu.execute_instruction(&mut b);
        assert_eq!(cpu.pc(), 0x38);
        let (mut cpu, mut b) = machine(&[0xf3, 0x76]);
        cpu.signal_interrupt(true);
        for _ in 0..5 {
            cpu.execute_instruction(&mut b);
        }
        assert_eq!(cpu.pc(), 2);
        assert_eq!(cpu.cycle_count(), 20);
        assert!(cpu.core.halted);
    }
    #[test]
    fn reti_restores_execution_and_im2_vector_wraps() {
        let (mut cpu, mut b) = machine(&[0x31, 0, 0xf0, 0xfb, 0, 0x76]);
        b.poke(0x38, 0xed);
        b.poke(0x39, 0x4d);
        for _ in 0..4 {
            cpu.execute_instruction(&mut b);
        }
        cpu.signal_interrupt(true);
        cpu.execute_instruction(&mut b);
        cpu.signal_interrupt(false);
        cpu.execute_instruction(&mut b);
        assert_eq!(cpu.pc(), 6);
        cpu.core.i = 255;
        cpu.core.interrupt_mode = 2;
        cpu.core.iff1 = true;
        b.poke(0xffff, 0x78);
        b.poke(0, 0x56);
        cpu.signal_interrupt(true);
        cpu.execute_instruction(&mut b);
        assert_eq!(cpu.pc(), 0x5678);
    }
}
