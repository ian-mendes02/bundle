use crate::domain::geometry::Dimensions;
use std::cmp::Ordering;
use std::cmp::Ordering::*;
use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialOrd, Default)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.x.partial_cmp(&other.x) {
            Some(Equal) => match self.y.partial_cmp(&other.y) {
                Some(Equal) => self.z.partial_cmp(&other.z).unwrap_or(Equal),
                Some(ordering) => ordering,
                None => Equal,
            },
            Some(ordering) => ordering,
            None => Equal,
        }
    }
}

impl PartialEq for Point {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Equal
    }
}

impl Eq for Point {}

impl Add<Dimensions> for Point {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Dimensions) -> Self::Output {
        Self { 
            x: self.x + rhs.length, 
            y: self.y + rhs.width, 
            z: self.z + rhs.height 
        }
    }
}
