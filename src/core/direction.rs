#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectionKey {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DirectionState {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl DirectionState {
    pub fn set(&mut self, key: DirectionKey, pressed: bool) {
        match key {
            DirectionKey::Up => self.up = pressed,
            DirectionKey::Down => self.down = pressed,
            DirectionKey::Left => self.left = pressed,
            DirectionKey::Right => self.right = pressed,
        }
    }

    pub fn clear(&mut self) {
        self.up = false;
        self.down = false;
        self.left = false;
        self.right = false;
    }

    pub fn vector(&self) -> (i32, i32) {
        let x = (self.right as i32) - (self.left as i32);
        let y = (self.up as i32) - (self.down as i32);
        (x, y)
    }

    pub fn is_active(&self) -> bool {
        let (x, y) = self.vector();
        x != 0 || y != 0
    }
}

#[cfg(test)]
mod tests {
    use super::{DirectionKey, DirectionState};

    #[test]
    fn vector_cancels_opposites() {
        let mut state = DirectionState::default();
        state.set(DirectionKey::Up, true);
        state.set(DirectionKey::Down, true);
        state.set(DirectionKey::Left, true);
        state.set(DirectionKey::Right, true);

        assert_eq!(state.vector(), (0, 0));
        assert!(!state.is_active());
    }
}

