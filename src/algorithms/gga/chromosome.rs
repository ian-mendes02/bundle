use std::fmt::Debug;
use std::ops::Deref;

#[derive(Debug, Clone)]
pub struct Chromosome<T: Copy>(pub Vec<T>);

impl<T: Copy + Debug> Deref for Chromosome<T> {
    type Target = Vec<T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Copy + Debug> FromIterator<T> for Chromosome<T> {
    #[inline]
    fn from_iter<U: IntoIterator<Item = T>>(iter: U) -> Self {
        Self(iter.into_iter().collect())
    }
}
