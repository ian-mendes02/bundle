use crate::domain::packing::parcel::Parcel;
use crate::domain::packing::{Container, ContainerCollection, Package, PackingResult};
use crate::domain::traits::{Placeable, Volume};
use std::collections::VecDeque;

pub enum PackingBehavior {
    Smart,
    Direct,
}

pub struct Packager {
    containers: ContainerCollection,
    packages: VecDeque<Package>,
    remaining_volume: f32,
    working_container: Container,
    behavior: PackingBehavior,
}

impl Packager {
    pub fn direct(mut containers: ContainerCollection, packages: VecDeque<Package>) -> Self {
        let remaining_volume: f32 = packages.iter().fold(0.0, Volume::fold);
        let working_container: Container = containers.best_fit(remaining_volume);
        Self {
            packages,
            containers,
            remaining_volume,
            working_container,
            behavior: PackingBehavior::Direct,
        }
    }

    pub fn smart(containers: &Vec<Container>, packages: &Vec<Package>) -> Self {
        let mut containers = ContainerCollection::from({
            let mut cloned = containers.clone();
            cloned.sort_unstable_by(Volume::asc);
            cloned
        });

        let packages = VecDeque::from({
            let mut cloned = packages.clone();
            cloned.sort_unstable_by(Volume::asc);
            cloned
        });

        let remaining_volume: f32 = packages.iter().fold(0.0, Volume::fold);
        let working_container: Container = containers.best_fit(remaining_volume);

        Self {
            packages,
            containers,
            remaining_volume,
            working_container,
            behavior: PackingBehavior::Smart,
        }
    }

    pub fn run(&mut self) -> PackingResult {
        let mut parcels: Vec<Parcel> = vec![];
        let mut unallocated: Vec<Package> = vec![];

        while let Some(package) = self.packages.pop_back() {
            if self.try_allocate(&package) {
                self.remaining_volume -= package.volume;
                continue;
            }

            // allocation failed because the container wasn't big enough
            if let Some(container) = self.containers.next() {
                self.packages.push_back(package);
                if let Some(deallocated) = self.working_container.unload() {
                    for package in deallocated.into_iter().rev() {
                        self.remaining_volume += package.volume;
                        self.packages.push_back(package);
                    }
                }
                self.working_container = container;
                continue;
            }

            // allocation failed because the container was too full
            if self.working_container.has_contents() {
                self.packages.push_back(package);
                parcels.push(Parcel::from(&mut self.working_container));
                self.adjust_container_size();
                continue;
            }
            
            // allocation failed because the package was too large
            self.remaining_volume -= package.volume;
            unallocated.push(package);
            self.adjust_container_size();
        }

        if self.working_container.has_contents() {
            parcels.push(Parcel::from(&mut self.working_container));
        }

        PackingResult {
            parcels,
            unallocated,
        }
    }

    #[inline]
    fn adjust_container_size(&mut self) {
        self.working_container = self.containers.best_fit(self.remaining_volume)
    }

    fn try_allocate(&mut self, package: &Package) -> bool {
        if self.working_container.can_handle(package) {
            if let Some(placed) = match self.behavior {
                PackingBehavior::Smart => self.try_placements_and_orientations(package),
                PackingBehavior::Direct => self.try_placements(package),
            } {
                self.working_container.put(placed);
                return true;
            }
        }

        false
    }

    fn try_placements_and_orientations(&self, package: &Package) -> Option<Package> {
        for p in self.working_container.insertion_points.iter() {
            for o in package.allowed_orientations {
                let placed = package.positioned_as(p, o);
                if self.working_container.can_fit(&placed) {
                    return Some(placed);
                }
            }
        }

        None
    }

    fn try_placements(&self, package: &Package) -> Option<Package> {
        for p in self.working_container.insertion_points.iter() {
            let placed = package.placed_at(p);
            if self.working_container.can_fit(&placed) {
                return Some(placed);
            }
        }

        None
    }
}
