use crate::domain::geometry::{BoundingBox, Dimensions, Point};
use crate::domain::models::ContainerModel;
use crate::domain::packing::{Package, Parcel};
use crate::domain::traits::Volume;
use std::collections::BTreeSet;
use std::vec::Drain;

#[derive(Debug, Clone)]
pub struct ReadonlyContainer {
    pub id: String,
    pub base_weight: f32,
    pub bounding_box: BoundingBox,
    pub volume: f32,
}

#[derive(Debug, Clone)]
pub struct Container {
    pub id: String,
    pub base_weight: f32,
    pub capacity: f32,
    pub volume: f32,
    pub packages: Vec<Package>,
    pub total_weight: f32,
    pub insertion_points: BTreeSet<Point>,
    pub num_contents: usize,
    bounding_box: BoundingBox,
    bounding_boxes: Vec<BoundingBox>,
}

impl Container {
    pub fn new(id: String, dimensions: Dimensions, base_weight: f32, capacity: f32) -> Self {
        let bbox = BoundingBox::from(dimensions);
        let volume = bbox.volume();
        Self {
            id,
            base_weight,
            capacity,
            bounding_box: bbox,
            volume,
            packages: vec![],
            insertion_points: BTreeSet::from([Point::default()]),
            total_weight: base_weight,
            bounding_boxes: vec![],
            num_contents: 0,
        }
    }

    pub fn put(&mut self, package: Package) {
        let bbox = package.bounding_box.clone();
        self.num_contents += 1;
        self.total_weight += package.weight;
        self.insertion_points.remove(&bbox.position);
        self.insertion_points.extend(bbox.vertices());
        self.bounding_boxes.push(bbox);
        self.packages.push(package);
    }

    #[inline]
    pub fn unload(&mut self) -> Option<Drain<'_, Package>> {
        if !self.has_contents() {
            None
        } else {
            self.num_contents = 0;
            self.total_weight = self.base_weight;
            self.insertion_points.clear();
            self.bounding_boxes.clear();
            self.insertion_points.insert(Point::default());
            Some(self.packages.drain(..))
        }
    }

    #[inline]
    pub fn can_fit(&self, package: &Package) -> bool {
        let bbox = &package.bounding_box;
        let in_bounds = bbox.is_in_bounds(&self.bounding_box);

        if !self.has_contents() {
            return in_bounds;
        }

        in_bounds
            && !bbox.collides_with_others(&self.bounding_boxes)
            && bbox.is_supported_by(&self.bounding_boxes)
    }

    #[inline]
    pub fn can_handle(&self, package: &Package) -> bool {
        self.total_weight + package.weight <= self.capacity
    }

    #[inline]
    pub fn has_contents(&self) -> bool {
        self.num_contents != 0
    }
}

impl Volume for Container {
    #[inline]
    fn volume(&self) -> f32 {
        self.volume
    }
}

impl Volume for &Container {
    #[inline]
    fn volume(&self) -> f32 {
        self.volume
    }
}


impl From<&ContainerModel> for Container {
    fn from(value: &ContainerModel) -> Self {
        Self::new(
            value.id.clone(),
            Dimensions::from(&value.dimensions),
            value.base_weight,
            value.capacity,
        )
    }
}

impl From<&mut Container> for ReadonlyContainer {
    fn from(container: &mut Container) -> Self {
        Self {
            id: container.id.clone(),
            bounding_box: container.bounding_box,
            base_weight: container.base_weight,
            volume: container.volume,
        }
    }
}

impl From<&mut Container> for Parcel {
    fn from(container: &mut Container) -> Self {
        let weight = container.total_weight;
        let readonly: ReadonlyContainer = container.into();
        let packages = container.unload().unwrap().into_iter();
        Self {
            container: readonly,
            packages: packages.collect(),
            total_weight: weight,
        }
    }
}
