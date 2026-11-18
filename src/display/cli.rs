use crate::algorithms::Algorithm::*;
use crate::display::scene;
use crate::domain::models::Payload;
use crate::domain::solver::{ExecutionResult, Solver};
use std::error::Error;

pub fn main(algo: &String, size: &u16) -> Result<(), Box<dyn Error>> {
    let payload = Payload::random(
        *size as usize,
        match algo.to_uppercase().as_str() {
            "GGA" => GGA,
            "FFD" => FFD,
            _ => unimplemented!(),
        },
    );
    eprintln!("Running {algo} simulation with {size} item(s)...");
    let mut solver = Solver::new(payload);
    let ExecutionResult {execution_time, ..} = solver.execute();
    eprintln!("Simulation took {execution_time:?}.");
    let result = solver.last_result.unwrap();
    scene::show(&result)?;
    Ok(())
}
