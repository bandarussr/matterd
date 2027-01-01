use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub matter: Matter,
    pub mqtt: Mqtt,
    pub device: Device,
}

#[derive(Debug, Deserialize)]
pub struct Matter {
    pub name: String,
    pub serial_number: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub port: u16,
    pub discriminator: u16,
    pub passcode: u32,
    pub storage_path: PathBuf,
}

#[derive(Debug, Deserialize)]
pub struct Mqtt {
    pub host: String,
    pub port: u16,
    pub client_id: String,
    pub base_topic: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)] 
pub enum Device {
    OnOffSwitch,
    Thermostat,
}

impl Config {
    pub fn load(path: &PathBuf) -> Result<Config> {

        anyhow::bail!("welpwelp");
    }
}
