mod chromosome;
pub mod fitness;
mod individual;
mod packager;
mod population;

use crate::domain::packing::PackingResult;

use crate::domain::models::Payload;
pub use chromosome::Chromosome;
pub use fitness::Fitness;
pub use individual::{Genotype, Individual, Phenotype};
pub use packager::Packager;
pub use population::Population;

pub const POPULATION_SIZE: usize = 64;
pub const CONVERGENCE_THRESHOLD: u8 = 10;
pub const MAX_ITERATIONS: u8 = 100;
pub const MUTATION_PROBABILITY: f32 = 0.25;

pub const STACK_PENALTY_FACTOR: f32 = 1.25;

pub fn run(payload: &Payload) -> PackingResult {
    Packager::new(&payload).run()
}
