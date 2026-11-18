pub mod ffd;
pub mod gga;

#[derive(Debug, Copy, Clone)]
pub enum Algorithm {
    FFD,
    GGA,
}
