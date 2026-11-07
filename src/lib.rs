pub mod bus;
pub mod cartridge;
pub mod cpu;
pub mod demo;
pub mod joystick;
pub mod psg;
pub mod ram_search;
pub mod scc;
pub mod vdp;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Model {
    #[default]
    Msx1,
    Msx2,
}

use bus::Bus;
use cpu::Cpu;

/// Generic MSX1/MSX2 machine with an independent CPU/bus/frontend boundary.
pub struct Emulator {
    pub cpu: Cpu,
    pub bus: Bus,
    pub frames: u64,
    next_frame: u64,
    elapsed: u64,
}
impl Emulator {
    /// Insertion/ejection models a power cycle; invalid files are checked before calling.
    pub fn insert_cartridge(&mut self, cart: cartridge::Cartridge) {
        self.bus.cartridge = Some(cart);
        self.reset();
    }
    pub fn eject_cartridge(&mut self) {
        self.bus.cartridge = None;
        self.reset();
    }
    pub fn new(rom: &[u8]) -> Result<Self, String> {
        Self::with_model(Model::Msx1, rom, None)
    }
    pub fn with_model(model: Model, rom: &[u8], subrom: Option<&[u8]>) -> Result<Self, String> {
        Ok(Self {
            cpu: Cpu::new(),
            bus: Bus::with_model(model, rom, subrom)?,
            frames: 0,
            next_frame: 0,
            elapsed: 0,
        })
    }
    pub fn reset(&mut self) {
        self.cpu = Cpu::new();
        self.bus.reset();
        self.frames = 0;
        self.next_frame = 0;
        self.elapsed = 0;
    }
    pub fn frame(&mut self) {
        // Peripherals advance by instruction cycles; the VDP captures each scanline.
        self.next_frame += self.bus.vdp.frame_cycles();
        while self.elapsed < self.next_frame {
            self.cpu.signal_interrupt(self.bus.vdp.interrupt());
            let before = self.cpu.cycle_count();
            self.cpu.execute_instruction(&mut self.bus);
            // HALT still advances peripherals, allowing a line IRQ to wake the CPU.
            let cycles = self.cpu.cycle_count().saturating_sub(before).max(4);
            self.bus.advance_audio(cycles);
            self.bus.vdp.advance(cycles);
            self.elapsed += cycles;
        }
        self.cpu.signal_interrupt(self.bus.vdp.interrupt());
        self.frames += 1;
    }
}
