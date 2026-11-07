use gilrs::{Axis, Button, GamepadId, Gilrs};
use msx_lab::joystick::Joystick;

pub struct Gamepads {
    gilrs: Gilrs,
    ports: [Option<GamepadId>; 2],
}
impl Gamepads {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            gilrs: Gilrs::new().map_err(|e| e.to_string())?,
            ports: [None; 2],
        })
    }
    pub fn names(&self) -> Vec<String> {
        self.gilrs
            .gamepads()
            .map(|(id, g)| format!("{id}: {}", g.name()))
            .collect()
    }
    pub fn poll(&mut self, active: bool) -> [Joystick; 2] {
        while self.gilrs.next_event().is_some() {}
        // Keep the surviving controller on its port when the other is unplugged.
        for port in &mut self.ports {
            if port.is_some_and(|id| !self.gilrs.gamepad(id).is_connected()) {
                *port = None;
            }
        }
        for (id, _) in self.gilrs.gamepads() {
            if !self.ports.contains(&Some(id))
                && let Some(port) = self.ports.iter_mut().find(|p| p.is_none())
            {
                *port = Some(id);
            }
        }
        let mut states = [Joystick::default(); 2];
        if active {
            for (port, id) in self.ports.iter().enumerate() {
                if let Some(id) = id {
                    let g = self.gilrs.gamepad(*id);
                    let x = g.value(Axis::LeftStickX);
                    let y = g.value(Axis::LeftStickY);
                    states[port] = Joystick {
                        up: y > 0.35 || g.is_pressed(Button::DPadUp),
                        down: y < -0.35 || g.is_pressed(Button::DPadDown),
                        left: x < -0.35 || g.is_pressed(Button::DPadLeft),
                        right: x > 0.35 || g.is_pressed(Button::DPadRight),
                        trigger_a: g.is_pressed(Button::South),
                        trigger_b: g.is_pressed(Button::East),
                    };
                }
            }
        }
        states
    }
}
