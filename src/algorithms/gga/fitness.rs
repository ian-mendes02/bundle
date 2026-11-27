use crate::algorithms::gga::{Phenotype, STACK_PENALTY_FACTOR};
use approx::AbsDiffEq;
use std::cmp::Ordering;
use std::ops::{Deref, Div, Sub};

#[derive(Debug, Default, Copy, Clone, PartialOrd, PartialEq)]
pub struct Fitness(f32);

impl Fitness {
    pub fn calculate_for(phenotype: &Phenotype) -> Self {
        Self(
            phenotype
                .parcels
                .iter()
                .fold(0.0, |acc, parcel| {
                    let num_packages = parcel.packages.len() as f32;
                    let z_mean: f32 = parcel
                        .packages
                        .iter()
                        .fold(0.0, |acc, p| {
                            acc + p.bounding_box.z() + (p.bounding_box.height() / 2.0)
                        })
                        .div(num_packages);
                    let height_score = STACK_PENALTY_FACTOR * (z_mean / parcel.height());
                    let occupation_score = parcel.occupation_ratio() * num_packages;

                    acc + occupation_score - height_score
                })
                .div(phenotype.parcels.len().max(1) as f32)
                .sub(phenotype.unallocated.len() as f32),
        )
    }
}

impl Deref for Fitness {
    type Target = f32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Eq for Fitness {}

impl Ord for Fitness {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl AbsDiffEq for Fitness {
    type Epsilon = f32;

    #[inline]
    fn default_epsilon() -> Self::Epsilon {
        f32::EPSILON
    }

    #[inline]
    fn abs_diff_eq(&self, other: &Self, epsilon: Self::Epsilon) -> bool {
        (self.0 - other.0).abs() <= epsilon
    }
}
