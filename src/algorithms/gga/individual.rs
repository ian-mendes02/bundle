use crate::algorithms::gga::chromosome::Chromosome;
use crate::algorithms::gga::fitness::Fitness;
use crate::domain::geometry::Orientation;
use crate::domain::packing::PackingResult;
use std::cmp::Ordering;
use std::cmp::Ordering::Equal;
use std::iter::Zip;
use std::slice::Iter;

pub type Phenotype = PackingResult;

#[derive(Debug, Clone)]
pub struct Genotype {
    pub priority_sequence: Chromosome<usize>,
    pub orientation_sequence: Chromosome<Orientation>,
}

impl Genotype {
    #[inline]
    pub fn zip(&self) -> Zip<Iter<'_, usize>, Iter<'_, Orientation>> {
        self.priority_sequence.iter().zip(self.orientation_sequence.iter())
    }
}

#[derive(Debug, Clone)]
pub struct Individual {
    pub genotype: Genotype,
    pub phenotype: Phenotype,
    pub fitness: Fitness,
}

impl Individual {
    pub fn new(genotype: Genotype, phenotype: Phenotype) -> Self {
        Self {
            fitness: Fitness::calculate_for(&phenotype),
            genotype,
            phenotype,
        }
    }
}

impl PartialEq<Self> for Individual {
    fn eq(&self, other: &Self) -> bool {
        self.fitness.cmp(&other.fitness) == Equal
    }
}

impl PartialOrd for Individual {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.fitness.cmp(&other.fitness))
    }
}

impl Eq for Individual {}

impl Ord for Individual {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.fitness.cmp(&other.fitness)
    }
}

impl Into<Individual> for (Genotype, Phenotype) {
    fn into(self) -> Individual {
        Individual::new(self.0, self.1)
    }
}
