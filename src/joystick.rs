//! Host-independent two-button MSX joystick state. Opposite directions cancel.
#[derive(Clone, Copy, Default, Debug)]
pub struct Joystick {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub trigger_a: bool,
    pub trigger_b: bool,
}
impl Joystick {
    pub fn pins(self) -> u8 {
        let pressed = [
            self.up && !self.down,
            self.down && !self.up,
            self.left && !self.right,
            self.right && !self.left,
            self.trigger_a,
            self.trigger_b,
        ];
        pressed.iter().enumerate().fold(
            0x3f,
            |pins, (bit, &down)| if down { pins & !(1 << bit) } else { pins },
        )
    }
    pub fn merged(self, other: Self) -> Self {
        Self {
            up: self.up || other.up,
            down: self.down || other.down,
            left: self.left || other.left,
            right: self.right || other.right,
            trigger_a: self.trigger_a || other.trigger_a,
            trigger_b: self.trigger_b || other.trigger_b,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_diagonal_and_opposite_inputs() {
        assert_eq!(Joystick::default().pins(), 0x3f);
        let j = Joystick {
            up: true,
            right: true,
            trigger_a: true,
            ..Default::default()
        };
        assert_eq!(j.pins(), 0x26);
        assert_eq!(
            j.merged(Joystick {
                down: true,
                left: true,
                ..Default::default()
            })
            .pins(),
            0x2f
        );
    }
}
