use crate::config::config;
use rand::{SeedableRng, TryRng, rngs::StdRng};
use std::cell::UnsafeCell;
use std::convert::Infallible;
use std::rc::Rc;
use std::result::Result;

#[derive(Clone)]
pub struct SeededRng {
    rng: Rc<UnsafeCell<StdRng>>,
}

thread_local! {
    static RNG: Rc<UnsafeCell<StdRng>> = {
        Rc::new({
            UnsafeCell::new({
                if let Some(seed) = config().seed {
                    StdRng::seed_from_u64(seed)
                } else {
                    StdRng::from_rng(&mut rand::rng())
                }
            })
        })
    };
}

pub fn rng() -> SeededRng {
    SeededRng {
        rng: RNG.with(Clone::clone),
    }
}

impl Default for SeededRng {
    fn default() -> Self {
        rng()
    }
}

impl TryRng for SeededRng {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        let rng = unsafe { &mut *self.rng.get() };
        rng.try_next_u32()
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        let rng = unsafe { &mut *self.rng.get() };
        rng.try_next_u64()
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Infallible> {
        let rng = unsafe { &mut *self.rng.get() };
        rng.try_fill_bytes(dest)
    }
}
