use crate::algorithms::{Algorithm, ffd, gga};
use crate::domain::models::Payload;
use crate::domain::packing::{Container, Package, PackingResult};
use crate::domain::traits::Volume;
use std::time::{Duration, Instant};

pub struct Solver {
    pub payload: Payload,
    pub ignored: Vec<String>,
    pub last_result: Option<PackingResult>,
}

#[derive(Default)]
pub struct ExecutionResult {
    pub num_parcels: usize,
    pub avg_occupation_ratio: f32,
    pub execution_time: Duration,
    pub num_ignored: usize,
}

impl Solver {
    pub fn new(payload: Payload) -> Self {
        Self {
            payload,
            ignored: vec![],
            last_result: None,
        }
    }

    pub fn execute(&mut self) -> ExecutionResult {
        if self.payload.cart.size == 0 {
            return ExecutionResult::default();
        }

        let timer = Instant::now();

        let max_container: &Container = self
            .payload
            .containers
            .iter()
            .max_by(Volume::asc)
            .iter()
            .last()
            .as_ref()
            .unwrap();

        let (valid, oversized): (Vec<&Package>, Vec<&Package>) = {
            self.payload
                .cart
                .products
                .iter()
                .partition(|&package| package.volume <= max_container.volume)
        };

        if valid.is_empty() {
            let elapsed = timer.elapsed();
            let mut result = ExecutionResult::default();
            result.execution_time = elapsed;
            return result;
        }

        self.ignored
            .extend(oversized.iter().map(|&package| package.sku.to_owned()));

        let algorithm = match self.payload.algorithm {
            Algorithm::FFD => ffd::run,
            Algorithm::GGA => gga::run,
        };

        let result = algorithm(&self.payload);
        let avg_occupation_ratio = result.avg_occupation_ratio();

        self.ignored.extend(
            result
                .unallocated
                .iter()
                .map(|package| package.sku.to_owned()),
        );

        let num_parcels = result.parcels.len();
        self.last_result = Some(result);
        let execution_time = timer.elapsed();

        ExecutionResult {
            num_parcels,
            avg_occupation_ratio,
            execution_time,
            num_ignored: self.ignored.len(),
        }
    }
}
