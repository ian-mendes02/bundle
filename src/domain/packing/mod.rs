pub mod container;
pub mod container_collection;
pub mod package;
pub mod parcel;

pub use container::{Container, ReadonlyContainer};
pub use container_collection::ContainerCollection;
pub use package::Package;
pub use parcel::Parcel;

use std::ops::Div;

#[derive(Debug, Clone, Default)]
pub struct PackingResult {
    pub parcels: Vec<Parcel>,
    pub unallocated: Vec<Package>,
}

impl PackingResult {
    #[inline]
    pub fn avg_occupation_ratio(&self) -> f32 {
        self.parcels
            .iter()
            .fold(0.0, |acc, p| acc + p.occupation_ratio())
            .div(self.parcels.len() as f32)
    }
}
