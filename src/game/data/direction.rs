use bevy::math::IVec2;
use bevy::prelude::Entity;

#[derive(Clone, Copy)]
pub enum Direction {
    UP,
    RIGHT,
    DOWN,
    LEFT,
}

impl From<Direction> for IVec2 {
    fn from(value: Direction) -> Self {
        match value {
            Direction::UP => IVec2::new(0, 1),
            Direction::RIGHT => IVec2::new(1, 0),
            Direction::DOWN => IVec2::new(0, -1),
            Direction::LEFT => IVec2::new(-1, 0),
        }
    }
}

impl Direction {
    pub const fn opposite(&self) -> Direction {
        match self {
            Direction::UP => Direction::DOWN,
            Direction::RIGHT => Direction::LEFT,
            Direction::DOWN => Direction::UP,
            Direction::LEFT => Direction::RIGHT,
        }
    }
}