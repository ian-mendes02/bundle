use crate::algorithms::Algorithm;
use crate::config::config;
use crate::domain::geometry::Dimensions;
use crate::domain::packing::{Container, Package};
use rand::prelude::IteratorRandom;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DimensionsModel {
    pub length: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProductModel {
    pub sku: String,
    pub name: String,
    pub dimensions: DimensionsModel,
    pub weight: f32,
    pub is_fragile: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContainerModel {
    pub id: String,
    pub dimensions: DimensionsModel,
    pub base_weight: f32,
    pub capacity: f32,
}

impl From<&DimensionsModel> for Dimensions {
    fn from(value: &DimensionsModel) -> Self {
        Self {
            length: value.length,
            width: value.width,
            height: value.height,
        }
    }
}

impl From<&ProductModel> for Package {
    fn from(value: &ProductModel) -> Self {
        Self::new(
            value.sku.clone(),
            Dimensions::from(&value.dimensions),
            value.weight,
            value.is_fragile,
        )
    }
}

#[derive(Debug, Clone)]
pub struct Cart {
    pub products: Vec<Package>,
    pub size: usize,
}

#[derive(Debug, Clone)]
pub struct Payload {
    pub cart: Cart,
    pub containers: Vec<Container>,
    pub algorithm: Algorithm,
}

impl Cart {
    pub fn random(size: usize) -> Self {
        let products = &config().products;
        let rng = &mut crate::random::rng();
        let packages: Vec<Package> = (0..size)
            .map(|_| Package::from(products.iter().choose(rng).unwrap()))
            .collect();
        Self {
            products: packages,
            size,
        }
    }
}

impl Payload {
    pub fn new(cart: Cart, algorithm: Algorithm) -> Self {
        let containers = &config().containers;
        Self {
            containers: containers.iter().map(Container::from).collect(),
            algorithm,
            cart,
        }
    }

    pub fn random(cart_size: usize, algorithm: Algorithm) -> Self {
        let containers = &config().containers;

        Self {
            containers: containers.iter().map(Container::from).collect(),
            cart: Cart::random(cart_size),
            algorithm,
        }
    }
}
