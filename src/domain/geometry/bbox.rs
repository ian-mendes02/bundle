use super::{Dimensions, Orientation, Point};
use crate::domain::traits::{Placeable, Volume};
use approx::abs_diff_eq;

#[derive(Debug, Copy, Clone, Default)]
pub struct BoundingBox {
    pub position: Point,
    pub orientation: Orientation,
    pub dimensions: Dimensions,
}

impl BoundingBox {
    const MIN_SUPPORT_RATIO: f32 = 0.8;

    #[inline]
    pub fn is_cube(&self) -> bool {
        self.dimensions.is_cubic()
    }

    #[inline]
    pub fn x(&self) -> f32 {
        self.position.x
    }

    #[inline]
    pub fn y(&self) -> f32 {
        self.position.y
    }

    #[inline]
    pub fn z(&self) -> f32 {
        self.position.z
    }

    #[inline]
    pub fn length(&self) -> f32 {
        self.dimensions.length
    }

    #[inline]
    pub fn width(&self) -> f32 {
        self.dimensions.width
    }

    #[inline]
    pub fn height(&self) -> f32 {
        self.dimensions.height
    }

    #[inline]
    pub fn max_x(&self) -> f32 {
        self.position.x + self.dimensions.length
    }

    #[inline]
    pub fn max_y(&self) -> f32 {
        self.position.y + self.dimensions.width
    }

    #[inline]
    pub fn max_z(&self) -> f32 {
        self.position.z + self.dimensions.height
    }

    pub fn vertices(&self) -> Vec<Point> {
        let Point { x, y, z } = self.position;
        let max = self.position + self.dimensions;
        vec![
            Point { x: max.x, y, z },
            Point { x, y: max.y, z },
            Point { x, y, z: max.z },
            Point {
                x: max.x,
                y: max.y,
                z,
            },
            Point {
                x: max.x,
                y,
                z: max.z,
            },
            Point {
                x,
                y: max.y,
                z: max.z,
            },
        ]
    }

    pub fn fits_inside(&self, other: &BoundingBox) -> bool {
        !(self.length() > other.length()
            || self.width() > other.width()
            || self.height() > other.height())
    }

    #[inline]
    pub fn can_fit(&self, other: &BoundingBox) -> bool {
        other.fits_inside(self)
    }

    pub fn collides_with(&self, other: &BoundingBox) -> bool {
        !(self.max_x() <= other.x()
            || self.x() >= other.max_x()
            || self.max_y() <= other.y()
            || self.y() >= other.max_y()
            || self.max_z() <= other.z()
            || self.z() >= other.max_z())
    }

    #[inline]
    pub fn collides_with_others(&self, others: &Vec<BoundingBox>) -> bool {
        others.iter().any(|b| self.collides_with(b))
    }

    pub fn is_out_of_bounds(&self, boundary: &BoundingBox) -> bool {
        self.x() < boundary.x()
            || self.max_x() > boundary.max_x()
            || self.y() < boundary.y()
            || self.max_y() > boundary.max_y()
            || self.z() < boundary.z()
            || self.max_z() > boundary.max_z()
    }

    #[inline]
    pub fn is_in_bounds(&self, boundary: &BoundingBox) -> bool {
        !self.is_out_of_bounds(boundary)
    }

    pub fn is_supported_by(&self, others: &Vec<BoundingBox>) -> bool {
        if self.z() == 0.0 {
            return true;
        }

        let base_area = self.width() * self.length();
        let mut support_area: f32 = 0.0;

        for &other in others {
            if abs_diff_eq!(self.z(), other.max_z()) {
                let inter_x = {
                    let min_x = f32::min(self.max_x(), other.max_x());
                    let max_x = f32::max(self.x(), other.x());
                    f32::max(min_x - max_x, 0.0)
                };
                let inter_y = {
                    let min_y = f32::min(self.max_y(), other.max_y());
                    let max_y = f32::max(self.y(), other.y());
                    f32::max(min_y - max_y, 0.0)
                };
                support_area += inter_x * inter_y
            }
        }

        let support_ratio = support_area / base_area;

        support_ratio >= Self::MIN_SUPPORT_RATIO
            || abs_diff_eq!(support_ratio, Self::MIN_SUPPORT_RATIO)
    }
}

impl Volume for BoundingBox {
    #[inline]
    fn volume(&self) -> f32 {
        self.length() * self.width() * self.height()
    }
}

impl Placeable for BoundingBox {
    fn placed_at(&self, point: &Point) -> Self {
        Self {
            position: *point,
            ..*self
        }
    }

    fn oriented_to(&self, orientation: &Orientation) -> Self {
        Self {
            dimensions: self.dimensions.transposed_to(*orientation),
            orientation: *orientation,
            ..*self
        }
    }

    fn positioned_as(&self, point: &Point, orientation: &Orientation) -> Self {
        Self {
            dimensions: self.dimensions.transposed_to(*orientation),
            orientation: *orientation,
            position: *point,
        }
    }
}

impl From<Dimensions> for BoundingBox {
    fn from(value: Dimensions) -> Self {
        Self {
            dimensions: value,
            ..Default::default()
        }
    }
}
