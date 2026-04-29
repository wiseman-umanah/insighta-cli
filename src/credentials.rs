use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credentials {
    pub access_token: String,
    pub refresh_token: String,
}

pub fn path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not find home directory")?;
    Ok(home.join(".insighta").join("credentials.json"))
}

pub fn load() -> Result<Credentials> {
    let path = path()?;
    let contents = fs::read_to_string(&path).with_context(|| {
        format!(
            "Not logged in. Run `insighta login` first. Missing {}",
            path.display()
        )
    })?;
    serde_json::from_str(&contents).context("Invalid credentials file")
}

pub fn save(credentials: &Credentials) -> Result<()> {
    let path = path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(credentials)?)?;
    Ok(())
}

pub fn clear() -> Result<()> {
    let path = path()?;
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}
