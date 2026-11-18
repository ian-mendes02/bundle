use crate::domain::packing::{Package, ReadonlyContainer};
use std::ops::Div;
use crate::domain::traits::Volume;

#[derive(Debug, Clone)]
pub struct Parcel {
    pub container: ReadonlyContainer,
    pub packages: Vec<Package>,
    pub total_weight: f32,
}

impl Parcel {
    #[inline]
    pub fn height(&self) -> f32 {
        self.container.bounding_box.height()
    }

    #[inline]
    pub fn occupation_ratio(&self) -> f32 {
        self.packages
            .iter()
            .fold(0.0, Volume::fold)
            .div(self.container.volume)
    }
}
