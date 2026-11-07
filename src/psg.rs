//! AY-3-8910 digital synthesis. Analog filtering and chip-specific DAC curves are approximate.
pub const CPU_HZ: u64 = 3_579_545;
pub const SAMPLE_RATE: u32 = 48_000;
const LEVEL: [f32; 16] = [
    0.0, 0.004, 0.006, 0.009, 0.013, 0.019, 0.028, 0.041, 0.061, 0.090, 0.134, 0.199, 0.296, 0.440,
    0.660, 1.0,
];

pub struct Psg {
    pub registers: [u8; 16],
    tone_count: [u16; 3],
    tone: [bool; 3],
    noise_count: u16,
    noise: u32,
    envelope_count: u32,
    envelope_step: i8,
    attack: u8,
    holding: bool,
    ticks: u64,
    sample_clock: u64,
    dc: f32,
    samples: Vec<f32>,
}
impl Default for Psg {
    fn default() -> Self {
        Self {
            registers: [0; 16],
            tone_count: [0; 3],
            tone: [false; 3],
            noise_count: 0,
            noise: 1,
            envelope_count: 0,
            envelope_step: 15,
            attack: 0,
            holding: false,
            ticks: 0,
            sample_clock: 0,
            dc: 0.0,
            samples: Vec::new(),
        }
    }
}
impl Psg {
    pub fn write(&mut self, index: u8, value: u8) {
        let index = (index & 15) as usize;
        self.registers[index] = value
            & match index {
                1 | 3 | 5 | 13 => 15,
                6 | 8 | 9 | 10 => 31,
                _ => 255,
            };
        if index == 13 {
            self.envelope_step = 15;
            self.attack = if value & 4 != 0 { 15 } else { 0 };
            self.holding = false;
            self.envelope_count = 0;
        }
    }
    fn envelope(&mut self) {
        if self.holding {
            return;
        }
        self.envelope_step -= 1;
        if self.envelope_step < 0 {
            let shape = self.registers[13];
            if shape & 8 == 0 {
                self.attack = 0;
                self.envelope_step = 0;
                self.holding = true;
            } else if shape & 1 != 0 {
                if shape & 2 != 0 {
                    self.attack ^= 15;
                }
                self.envelope_step = 0;
                self.holding = true;
            } else {
                if shape & 2 != 0 {
                    self.attack ^= 15;
                }
                self.envelope_step = 15;
            }
        }
    }
    fn tick(&mut self) {
        // One tick = 8 PSG clocks = 16 CPU clocks.
        for ch in 0..3 {
            let period =
                (self.registers[ch * 2] as u16 | ((self.registers[ch * 2 + 1] as u16) << 8)).max(1);
            self.tone_count[ch] += 1;
            if self.tone_count[ch] >= period {
                self.tone_count[ch] = 0;
                self.tone[ch] = !self.tone[ch];
            }
        }
        self.noise_count += 1;
        if self.noise_count >= self.registers[6].max(1) as u16 * 2 {
            self.noise_count = 0;
            self.noise = (self.noise >> 1) | (((self.noise ^ (self.noise >> 3)) & 1) << 16);
        }
        self.envelope_count += 1;
        let period = (self.registers[11] as u32 | ((self.registers[12] as u32) << 8)).max(1);
        if self.envelope_count >= period * 2 {
            self.envelope_count = 0;
            self.envelope();
        }
    }
    pub fn advance(&mut self, cycles: u64) {
        // Small steps preserve oscillator phase relative to the output sample clock.
        for _ in 0..cycles {
            self.ticks += 1;
            if self.ticks == 16 {
                self.ticks = 0;
                self.tick();
            }
            self.sample_clock += SAMPLE_RATE as u64;
            if self.sample_clock >= CPU_HZ {
                self.sample_clock -= CPU_HZ;
                let mut mix = 0.0;
                for ch in 0..3 {
                    let gate = (self.tone[ch] || self.registers[7] & (1 << ch) != 0)
                        && (self.noise & 1 != 0 || self.registers[7] & (8 << ch) != 0);
                    let volume = self.registers[8 + ch];
                    let level = if volume & 16 != 0 {
                        self.envelope_step as u8 ^ self.attack
                    } else {
                        volume & 15
                    };
                    if gate {
                        mix += LEVEL[level as usize] / 3.0;
                    }
                }
                self.dc += 0.002 * (mix - self.dc);
                // Bounded even when a headless caller never consumes audio.
                if self.samples.len() < SAMPLE_RATE as usize {
                    self.samples.push((mix - self.dc) * 0.7);
                }
            }
        }
    }
    pub fn take_samples(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tone_frequency_and_sample_clock() {
        let mut p = Psg::default();
        p.write(0, 254);
        p.write(7, 0x3e);
        p.write(8, 15);
        p.advance(CPU_HZ);
        let samples = p.take_samples();
        assert_eq!(samples.len(), 48000);
        let rises = samples.windows(2).filter(|s| s[1] - s[0] > 0.1).count();
        assert!((439..=442).contains(&rises), "{rises}");
    }
    #[test]
    fn envelope_shapes_restart_and_hold() {
        let mut p = Psg::default();
        for shape in 0..16 {
            p.write(13, shape);
            for _ in 0..32 {
                p.envelope();
            }
            assert_eq!(p.holding, shape < 8 || shape & 1 != 0);
            p.write(13, shape);
            assert_eq!(p.envelope_step, 15);
            assert!(!p.holding);
        }
    }
    #[test]
    fn silent_reset_and_deterministic_noise() {
        let mut a = Psg::default();
        a.advance(1000);
        assert!(a.take_samples().iter().all(|s| *s == 0.0));
        let mut b = Psg::default();
        b.advance(1000);
        assert_eq!(a.noise, b.noise);
    }
}
