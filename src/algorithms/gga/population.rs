use crate::algorithms::gga::{CONVERGENCE_THRESHOLD, Fitness, Individual, POPULATION_SIZE};
use approx::abs_diff_eq;
use rand::Rng;
use rand::prelude::IndexedRandom;

#[derive(Debug, Default)]
pub struct Population {
    individuals: Vec<Individual>,
    best_fitness: Fitness,
    prev_best_fitness: Fitness,
    convergence_count: u8,
}

impl Population {
    pub fn new(mut individuals: Vec<Individual>) -> Self {
        individuals.sort_unstable_by(|a, b| b.cmp(a));

        let best_fitness = individuals[0].fitness;
        Self {
            individuals,
            best_fitness,
            prev_best_fitness: best_fitness,
            convergence_count: 0,
        }
    }

    #[inline]
    pub fn sample_2(&self, rng: &mut impl Rng) -> [&Individual; 2] {
        [
            self.individuals.sample(rng, 2).max().unwrap(),
            self.individuals.sample(rng, 2).max().unwrap(),
        ]
    }

    pub fn merge(&mut self, other: Vec<Individual>) {
        self.individuals.extend(other);

        self.individuals
            .select_nth_unstable_by(POPULATION_SIZE - 1, |a, b| b.cmp(a));

        self.individuals.truncate(POPULATION_SIZE);
        self.individuals.sort_unstable_by(|a, b| b.cmp(a));

        self.prev_best_fitness = self.best_fitness;
        self.best_fitness = self.individuals[0].fitness;
        self.convergence_count = {
            if abs_diff_eq!(self.best_fitness, self.prev_best_fitness) {
                self.convergence_count + 1
            } else {
                0
            }
        };
    }

    #[inline]
    pub fn most_fit(&self) -> &Individual {
        &self.individuals[0]
    }

    #[inline]
    pub fn converged(&mut self) -> bool {
        self.convergence_count >= CONVERGENCE_THRESHOLD
    }
}

impl FromIterator<Individual> for Population {
    #[inline]
    fn from_iter<T: IntoIterator<Item = Individual>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}
