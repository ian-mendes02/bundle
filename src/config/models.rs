use crate::domain::models::{ContainerModel, ProductModel};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json as json;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{collections::HashMap, env, fs};

#[derive(Debug, Serialize, Deserialize)]
pub struct PartialExportConfig {
    pub title: Option<String>,
    pub path: Option<String>,
    pub xlabel: Option<String>,
    pub ylabel: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportConfig {
    pub title: String,
    pub path: String,
    pub xlabel: String,
    pub ylabel: String,
}

impl From<PartialExportConfig> for ExportConfig {
    fn from(partial: PartialExportConfig) -> Self {
        Self {
            title: partial.title.unwrap(),
            path: partial.path.unwrap(),
            xlabel: partial.xlabel.unwrap(),
            ylabel: partial.ylabel.unwrap(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct PartialConfig {
    pub products: Option<json::Value>,
    pub containers: Option<json::Value>,
    pub cart_sizes: Option<Vec<usize>>,
    pub seed: Option<u64>,
    pub export: Option<json::Map<String, json::Value>>,
}

impl PartialConfig {
    pub fn fill_where_missing(&mut self, other: Self) {
        let Self {
            products,
            containers,
            cart_sizes,
            export,
            ..
        } = other;

        self.products.get_or_insert(products.unwrap());
        self.containers.get_or_insert(containers.unwrap());
        self.cart_sizes.get_or_insert(cart_sizes.unwrap());
        self.export.get_or_insert(export.unwrap());
    }
}

#[derive(Debug, Serialize)]
pub struct Config {
    pub products: Vec<ProductModel>,
    pub containers: Vec<ContainerModel>,
    pub cart_sizes: Vec<usize>,
    pub seed: Option<u64>,
    pub export: HashMap<&'static str, ExportConfig>,
}

impl Config {
    fn from_partial(partial: PartialConfig) -> Result<Self, Box<dyn Error>> {
        let PartialConfig {
            products,
            containers,
            cart_sizes,
            seed,
            export,
        } = partial;

        let mut inst = Self {
            products: deserialize::<ProductModel>("products", products.unwrap())?,
            containers: deserialize::<ContainerModel>("containers", containers.unwrap())?,
            cart_sizes: cart_sizes.unwrap(),
            seed,
            export: HashMap::with_capacity(3),
        };

        let export = export.unwrap();

        for key in ["occupation_ratio", "execution_times", "parcel_count"] {
            inst.export.insert(
                key,
                json::from_value::<ExportConfig>(export.get(key).unwrap().to_owned())?,
            );
        }

        Ok(inst)
    }

    fn load(path: PathBuf, default_config_path: PathBuf) -> Result<Box<Self>, Box<dyn Error>> {
        let default_config: PartialConfig =
            json::de::from_slice(fs::read(default_config_path)?.as_slice())?;

        if path.is_empty() || !path.exists() {
            return Ok(Box::new(Self::from_partial(default_config)?));
        }

        let mut user_config: PartialConfig =
            json::de::from_slice(fs::read(path)?.as_slice())?;

        user_config.fill_where_missing(default_config);

        Ok(Box::new(Self::from_partial(user_config)?))
    }

    pub fn init() -> Result<Box<Self>, Box<dyn Error>> {
        let cwd = env::current_dir()?;
        let config_path = cwd.join("config.json");
        let default_config_path = cwd.join("data/default_config.json");

        Self::load(config_path, default_config_path)
    }
}

fn convert<T: DeserializeOwned>(vec: Vec<json::Value>) -> Result<Vec<T>, Box<dyn Error>> {
    let mut new = Vec::<T>::with_capacity(vec.len());
    for i in vec.into_iter() {
        match json::from_value::<T>(i) {
            Ok(val) => new.push(val),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(new)
}

fn deserialize<T: DeserializeOwned>(
    field: &'static str,
    value: json::Value,
) -> Result<Vec<T>, Box<dyn Error>> {
    match value {
        json::Value::Array(vec) => convert::<T>(vec),
        json::Value::String(ref path) => Ok(json::de::from_slice::<Vec<T>>(
            fs::read(Path::new(path).as_os_str())?.as_slice(),
        )?),
        _ => panic!("Invalid data type for field '{field}'."),
    }
}
