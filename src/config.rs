use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub matter: Matter,
    pub mqtt: Mqtt,
    pub device: Device,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
    pub fn load(path: &Path) -> Result<Config> {
        let config_str = fs::read_to_string(path)
            .with_context(|| format!("failed to read file from {}", path.display()))?;
        let config: Config = toml::from_str(&config_str).context("failed to parse config")?;
        config.validate()?;

        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        // Validate Matter config.
        anyhow::ensure!(!self.matter.name.is_empty(), "matter name cannot be empty");
        anyhow::ensure!(
            !self.matter.serial_number.is_empty(),
            "matter serial number cannot be empty"
        );
        anyhow::ensure!(
            self.matter.vendor_id != 0,
            "matter vendor ID cannot be zero"
        );
        anyhow::ensure!(
            self.matter.product_id != 0,
            "matter product ID cannot be zero"
        );
        anyhow::ensure!(self.matter.port != 0, "matter port cannot be zero");
        anyhow::ensure!(
            self.matter.discriminator <= 4095,
            "matter discriminator must be less than 4095"
        );

        const INVALID_PASSCODES: &[u32] = &[
            11_111_111, 22_222_222, 33_333_333, 44_444_444, 55_555_555, 66_666_666, 77_777_777,
            88_888_888, 12_345_678, 87_654_321,
        ];
        anyhow::ensure!(
            (1..=99_999_998).contains(&self.matter.passcode)
                && !INVALID_PASSCODES.contains(&self.matter.passcode),
            "matter passcode {} is invalid (must be 1..=99999998 and not a Matter-reserved PIN)",
            self.matter.passcode
        );

        anyhow::ensure!(
            !self.matter.storage_path.as_os_str().is_empty(),
            "matter storage path cannot be empty"
        );

        // Validate MQTT config.
        anyhow::ensure!(!self.mqtt.host.is_empty(), "mqtt host cannot be empty");
        anyhow::ensure!(self.mqtt.port != 0, "mqtt port cannot be zero");
        anyhow::ensure!(
            !self.mqtt.client_id.is_empty(),
            "mqtt client ID cannot be empty"
        );
        anyhow::ensure!(
            self.mqtt.base_topic.split('/').all(|seg| {
                !seg.is_empty()
                    && seg
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            }),
            "mqtt base_topic '{}' must be '/'-separated alphanumeric, '-' or '_' segments",
            self.mqtt.base_topic
        );

        // Validate Device config.
        match &self.device {
            Device::OnOffSwitch => {}
            Device::Thermostat => {}
        }

        Ok(())
    }
}
