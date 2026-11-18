use crate::domain::geometry::{Orientation, Point};
use std::cmp::Ordering;

pub trait Placeable: Sized {
    fn placed_at(&self, point: &Point) -> Self;
    fn oriented_to(&self, orientation: &Orientation) -> Self;
    fn positioned_as(&self, point: &Point, orientation: &Orientation) -> Self;
}

pub trait Volume: Sized {
    fn volume(&self) -> f32;

    fn fold(acc: f32, other: &Self) -> f32 {
        acc + other.volume()
    }

    fn asc(a: &Self, b: &Self) -> Ordering {
        a.volume().total_cmp(&b.volume())
    }

    fn desc(a: &Self, b: &Self) -> Ordering {
        b.volume().total_cmp(&a.volume())
    }
}