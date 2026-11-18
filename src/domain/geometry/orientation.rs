use std::ops::{Index, IndexMut};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Orientation {
    LWH = 0,
    LHW,
    WLH,
    WHL,
    HLW,
    HWL,
}

pub const DEFAULT_ORIENTATION: Orientation = Orientation::LWH;

pub const ALL_ORIENTATIONS: [Orientation; 6] = [
    Orientation::LWH,
    Orientation::LHW,
    Orientation::WLH,
    Orientation::WHL,
    Orientation::HLW,
    Orientation::HWL,
];

pub const FRAGILE_ORIENTATIONS: [Orientation; 2] = [Orientation::LWH, Orientation::WLH];

impl<T> Index<Orientation> for [T] {
    type Output = T;

    #[inline]
    fn index(&self, index: Orientation) -> &Self::Output {
        &self[index as usize]
    }
}

impl<T> IndexMut<Orientation> for [T] {
    #[inline]
    fn index_mut(&mut self, index: Orientation) -> &mut Self::Output {
        &mut self[index as usize]
    }
}

impl Default for Orientation {
    fn default() -> Self {
        DEFAULT_ORIENTATION
    }
}
