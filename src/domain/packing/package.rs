use crate::domain::geometry::{
    ALL_ORIENTATIONS, BoundingBox, DEFAULT_ORIENTATION, Dimensions, FRAGILE_ORIENTATIONS,
    Orientation, Point,
};
use crate::domain::traits::{Placeable, Volume};

#[derive(Debug, Clone)]
pub struct Package {
    pub sku: String,
    pub weight: f32,
    pub is_fragile: bool,
    pub bounding_box: BoundingBox,
    pub volume: f32,
    pub allowed_orientations: &'static [Orientation],
}

impl Package {
    pub fn new(sku: String, dimensions: Dimensions, weight: f32, is_fragile: bool) -> Self {
        let bounding_box = BoundingBox {
            dimensions,
            ..Default::default()
        };
        Self {
            volume: bounding_box.volume(),
            allowed_orientations: match true {
                _ if bounding_box.is_cube() => &[DEFAULT_ORIENTATION],
                _ if is_fragile => &FRAGILE_ORIENTATIONS,
                _ => &ALL_ORIENTATIONS,
            },
            sku,
            weight,
            is_fragile,
            bounding_box,
        }
    }
}

impl Placeable for Package {
    fn placed_at(&self, point: &Point) -> Self {
        Self {
            bounding_box: self.bounding_box.placed_at(point),
            sku: self.sku.clone(),
            ..*self
        }
    }

    fn oriented_to(&self, orientation: &Orientation) -> Self {
        Self {
            bounding_box: self.bounding_box.oriented_to(orientation),
            sku: self.sku.clone(),
            ..*self
        }
    }

    fn positioned_as(&self, point: &Point, orientation: &Orientation) -> Self {
        Self {
            bounding_box: self.bounding_box.positioned_as(point, orientation),
            sku: self.sku.clone(),
            ..*self
        }
    }
}

impl Volume for Package {
    #[inline]
    fn volume(&self) -> f32 {
        self.volume
    }
}
