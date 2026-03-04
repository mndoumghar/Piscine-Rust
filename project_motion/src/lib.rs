#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThrowObject {
    pub init_position: Object,
    pub init_velocity: Object,
    pub actual_position: Object,
    pub actual_velocity: Object,
    pub time: f32,
}

impl ThrowObject {
    pub fn new(init_position: Object, init_velocity: Object) -> ThrowObject {
        ThrowObject {
            init_position: init_position.clone(),
            init_velocity: init_velocity.clone(),
            actual_position: init_position,
            actual_velocity: init_velocity,
            time: 0.0,
        }
    }
}

impl Iterator for ThrowObject {
    type Item = ThrowObject;

    fn next(&mut self) -> Option<Self::Item> {
        self.time += 1.0;

        let actual_position = Object {
            x: round_two(self.init_position.x + self.init_velocity.x * self.time),
            y: round_two(
                self.init_position.y
                    + self.init_velocity.y * self.time
                    - 9.8 * self.time * self.time / 2.0,
            ),
        };

        if actual_position.y < 0.0 {
            return None;
        }

        let actual_velocity = Object {
            x: round_two(self.init_velocity.x),
            y: round_two(self.init_velocity.y - 9.8 * self.time),
        };

        self.actual_position = actual_position.clone();
        self.actual_velocity = actual_velocity.clone();

        Some(self.clone())
    }
}

fn round_two(n: f32) -> f32 {
    (n * 100.0).round() / 100.0
}