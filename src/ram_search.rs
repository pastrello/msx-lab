//! Byte searches over stable physical RAM offsets, independent of CPU bank switches.
#[derive(Clone, Copy)]
pub enum Filter {
    Changed,
    Unchanged,
    Increased,
    Decreased,
    Delta(i16),
    Equal(u8),
}

pub struct RamSearch {
    baseline: Vec<u8>,
    candidates: Vec<usize>,
}
impl RamSearch {
    pub fn new(ram: &[u8]) -> Self {
        Self {
            baseline: ram.to_vec(),
            candidates: (0..ram.len()).collect(),
        }
    }
    pub fn candidates(&self) -> &[usize] {
        &self.candidates
    }
    pub fn baseline(&self, offset: usize) -> Option<u8> {
        self.baseline.get(offset).copied()
    }
    /// Every filter advances the baseline. Delta is signed, without byte wrapping.
    pub fn refine(&mut self, ram: &[u8], filter: Filter) -> Result<(), &'static str> {
        if ram.len() != self.baseline.len() {
            return Err("RAM mudou de tamanho; inicie uma nova busca");
        }
        self.candidates.retain(|&offset| {
            let old = self.baseline[offset];
            let new = ram[offset];
            match filter {
                Filter::Changed => new != old,
                Filter::Unchanged => new == old,
                Filter::Increased => new > old,
                Filter::Decreased => new < old,
                Filter::Delta(delta) => i16::from(new) - i16::from(old) == delta,
                Filter::Equal(value) => new == value,
            }
        });
        self.baseline.copy_from_slice(ram);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Model, bus::Bus};

    #[test]
    fn successive_life_losses_remove_noise_and_advance_baseline() {
        let mut search = RamSearch::new(&[3, 3, 0, 255]);
        search.refine(&[2, 2, 255, 0], Filter::Delta(-1)).unwrap();
        assert_eq!(search.candidates(), &[0, 1]);
        search.refine(&[1, 2, 254, 1], Filter::Delta(-1)).unwrap();
        assert_eq!(search.candidates(), &[0]);
        assert_eq!(search.baseline(0), Some(1));
        search.refine(&[1, 0, 0, 0], Filter::Unchanged).unwrap();
        assert_eq!(search.candidates(), &[0]);
        assert!(search.refine(&[1], Filter::Changed).is_err());
        assert_eq!(search.candidates(), &[0]);
    }
    #[test]
    fn phase_and_value_searches_handle_edges_without_wrapping() {
        let old = [0, 8, 255, 9];
        let now = [1, 10, 0, 9];
        for (filter, expected) in [
            (Filter::Delta(1), vec![0]),
            (Filter::Increased, vec![0, 1]),
            (Filter::Decreased, vec![2]),
            (Filter::Changed, vec![0, 1, 2]),
            (Filter::Unchanged, vec![3]),
            (Filter::Equal(10), vec![1]),
        ] {
            let mut search = RamSearch::new(&old);
            search.refine(&now, filter).unwrap();
            assert_eq!(search.candidates(), expected);
        }
    }
    #[test]
    fn physical_ram_edit_survives_bank_switches_and_never_writes_control_ports() {
        let mut bus = Bus::with_model(Model::Msx2, &vec![0; 32768], Some(&vec![0; 16384])).unwrap();
        bus.slots = 0xff;
        bus.poke(0xffff, 0xff);
        bus.port_out(0xff, 6);
        let offset = 6 * 0x4000 + 0x123;
        bus.debug_write_ram(offset, 5).unwrap();
        assert_eq!(bus.peek(0xc123), 5);
        assert_eq!(bus.debug_ram_aliases(offset), vec![0xc123]);
        let mut search = RamSearch::new(bus.debug_ram());
        bus.port_out(0xff, 7);
        search.refine(bus.debug_ram(), Filter::Changed).unwrap();
        assert!(search.candidates().is_empty());
        assert!(bus.debug_ram_aliases(offset).is_empty());
        bus.debug_write_ram(0x1ffff, 9).unwrap();
        assert_eq!(bus.peek(0xffff), 0); // Still the inverted subslot register.
        assert!(bus.debug_ram_aliases(0x1ffff).is_empty());
        assert!(bus.debug_write_ram(0x20000, 0).is_err());
        bus.slots = 0;
        bus.debug_write_ram(0, 99).unwrap();
        assert_eq!(bus.peek(0), 0); // BIOS is untouched.
    }
}
