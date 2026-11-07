//! Original SCC: five oscillators, four signed 32-byte waveforms (4/5 shared).
//! Digital register behavior; analog mixing, aliasing and bus noise are approximate.
use crate::psg::{CPU_HZ, SAMPLE_RATE};
use std::cell::Cell;

#[derive(Clone)]
pub struct Scc {
    wave: [[i8; 32]; 4],
    frequency: [u16; 5],
    period: [u16; 5],
    volume: [u8; 5],
    enabled: u8,
    phase: [usize; 5],
    counter: [u64; 5],
    output: [i16; 5],
    // Memory reads can change the test register even through Z80's immutable peek API.
    deform: Cell<u8>,
    rotation_epoch: Cell<u64>,
    cycles: u64,
    sample_clock: u64,
    dc: f32,
    samples: Vec<f32>,
    peak: f32,
}
impl Default for Scc {
    fn default() -> Self {
        Self {
            wave: [[-1; 32]; 4],
            frequency: [0; 5],
            period: [0; 5],
            volume: [15; 5],
            enabled: 0,
            phase: [0; 5],
            counter: [0; 5],
            output: [-1; 5],
            deform: Cell::new(0),
            rotation_epoch: Cell::new(0),
            cycles: 0,
            sample_clock: 0,
            dc: 0.0,
            samples: Vec::new(),
            peak: 0.0,
        }
    }
}
impl Scc {
    fn set_deform(&self, value: u8) {
        if self.deform.replace(value) != value {
            self.rotation_epoch.set(self.cycles);
        }
    }
    pub fn read(&self, address: u8) -> u8 {
        if address >= 0xe0 {
            self.set_deform(255);
        }
        if address >= 0x80 {
            return 255;
        }
        let channel = (address / 32) as usize;
        let mode = self.deform.get() & 0xc0;
        let rotate = match mode {
            0x40 => true,
            0x80 => channel == 3,
            0xc0 => channel < 3,
            _ => false,
        };
        let shift = if rotate {
            let clock_channel = if channel == 3 && mode == 0x40 {
                4
            } else {
                channel
            };
            (self.cycles - self.rotation_epoch.get()) / (self.period[clock_channel] as u64 + 1)
        } else {
            0
        };
        self.wave[channel][(address as usize + shift as usize) & 31] as u8
    }
    pub fn write(&mut self, address: u8, value: u8) {
        match address {
            0..=0x7f => {
                let ch = (address / 32) as usize;
                if self.deform.get() & 0x40 == 0 && !(ch == 3 && self.deform.get() & 0x80 != 0) {
                    self.wave[ch][address as usize & 31] = value as i8;
                }
            }
            0x80..=0x9f => match address & 15 {
                reg @ 0..=9 => {
                    let ch = (reg / 2) as usize;
                    self.frequency[ch] = if reg & 1 == 0 {
                        (self.frequency[ch] & 0xf00) | value as u16
                    } else {
                        (self.frequency[ch] & 255) | ((value as u16 & 15) << 8)
                    };
                    self.period[ch] = match self.deform.get() & 3 {
                        2 | 3 => self.frequency[ch] & 255,
                        1 => self.frequency[ch] >> 8,
                        _ => self.frequency[ch],
                    };
                    self.counter[ch] = 0;
                    if self.deform.get() & 0x20 != 0 {
                        self.phase[ch] = 0;
                        self.rotation_epoch.set(self.cycles);
                    }
                    self.latch(ch);
                }
                reg @ 10..=14 => self.volume[(reg - 10) as usize] = value & 15,
                _ => self.enabled = value & 31,
            },
            0xe0..=0xff => self.set_deform(value),
            _ => {}
        }
    }
    fn latch(&mut self, ch: usize) {
        self.output[ch] =
            (self.wave[ch.min(3)][self.phase[ch]] as i16 * self.volume[ch] as i16) >> 4;
    }
    pub fn advance(&mut self, mut cycles: u64) {
        while cycles > 0 {
            let step = cycles.min((CPU_HZ - self.sample_clock).div_ceil(SAMPLE_RATE as u64));
            self.cycles += step;
            for ch in 0..5 {
                // Periods 0..8 freeze the waveform, including its latched output.
                if self.period[ch] > 8 {
                    self.counter[ch] += step;
                    let period = self.period[ch] as u64 + 1;
                    let points = self.counter[ch] / period;
                    self.counter[ch] %= period;
                    if points > 0 {
                        self.phase[ch] = (self.phase[ch] + points as usize) & 31;
                        self.latch(ch);
                    }
                }
            }
            self.sample_clock += step * SAMPLE_RATE as u64;
            cycles -= step;
            if self.sample_clock >= CPU_HZ {
                self.sample_clock -= CPU_HZ;
                let sum: i16 = (0..5)
                    .filter(|&ch| self.enabled & (1 << ch) != 0)
                    .map(|ch| self.output[ch])
                    .sum();
                let mix = sum as f32 * (0.35 / (5.0 * 128.0));
                self.dc += (mix - self.dc) * 0.001;
                let sample = mix - self.dc;
                self.peak = self.peak.max(sample.abs());
                if self.samples.len() < SAMPLE_RATE as usize {
                    self.samples.push(sample);
                }
            }
        }
    }
    pub fn take_samples(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.samples)
    }
    /// Diagnostic since the last power cycle; nonzero is not proof of sound fidelity.
    pub fn peak(&self) -> f32 {
        self.peak
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tone(ch: usize) -> Scc {
        let mut s = Scc::default();
        for i in 0..32 {
            s.write((ch.min(3) * 32 + i) as u8, if i < 16 { 127 } else { 128 });
        }
        s.write(0x8a + ch as u8, 15);
        s.write(0x80 + 2 * ch as u8, 100);
        s.write(0x81 + 2 * ch as u8, 0);
        s.write(0x8f, 1 << ch);
        s
    }
    #[test]
    fn five_channels_shared_wave_and_sample_cadence() {
        for ch in 0..5 {
            let mut s = tone(ch);
            s.advance(CPU_HZ / 10);
            let samples = s.take_samples();
            assert_eq!(samples.len(), 4799);
            assert!(samples.iter().any(|&v| v > 0.03));
            assert!(samples.iter().any(|&v| v < -0.03));
        }
        let mut s = tone(3);
        s.write(0x88, 100);
        s.write(0x89, 0);
        s.write(0x8f, 24);
        s.advance(101 * 16);
        assert_eq!(s.phase[3], s.phase[4]);
        assert_eq!(s.output[3], s.output[4]);
    }
    #[test]
    fn register_aliases_freeze_volume_latch_and_reset() {
        let mut s = tone(0);
        s.write(0x90, 8);
        s.advance(1000);
        assert_eq!(s.phase[0], 0);
        let previous = s.output[0];
        s.write(0x9a, 0);
        s.advance(100);
        assert_eq!(s.output[0], previous);
        s.write(0x90, 100);
        assert_eq!(s.output[0], 0);
        s.write(0x9f, 0);
        s.advance(CPU_HZ / 10);
        assert!(s.take_samples().last().unwrap().abs() < 0.001);
        s = Scc::default();
        s.advance(1000);
        assert!(s.take_samples().iter().all(|&x| x == 0.0));
    }
    #[test]
    fn frequency_period_phase_reset_and_test_register() {
        let mut s = tone(0);
        s.advance(100);
        assert_eq!(s.phase[0], 0);
        s.advance(1);
        assert_eq!(s.phase[0], 1);
        s.write(0xe0, 0x20);
        s.write(0x80, 100);
        assert_eq!(s.phase[0], 0);
        s.write(0xe0, 0x40);
        let wave = s.wave;
        s.write(0, 42);
        assert_eq!(s.wave, wave);
        assert_eq!(s.read(0xe0), 255);
        assert_eq!(s.deform.get(), 255);
        s.write(0xe0, 2);
        s.write(0x81, 15);
        assert_eq!(s.period[0], 100);
        s.write(0xe0, 1);
        s.write(0x81, 15);
        assert_eq!(s.period[0], 15);
    }
}
