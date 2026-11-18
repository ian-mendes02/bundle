mod packager;

pub use crate::algorithms::ffd::packager::Packager as FFD3DPackager;
use crate::domain::models::Payload;
use crate::domain::packing::PackingResult;

pub fn run(payload: &Payload) -> PackingResult {
    FFD3DPackager::smart(&payload.containers, &payload.cart.products).run()
}
