use anyhow::{Context, Result};
use directories::ProjectDirs;
use oxigraph::store::Store;
use std::path::PathBuf;

pub fn data_dir() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("org", "phealth", "phealth")
        .context("could not determine XDG data directory")?;
    let path = dirs.data_dir().to_path_buf();
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn open_store() -> Result<Store> {
    let path = data_dir()?.join("store");
    Store::open(path).context("failed to open phealth store")
}

pub fn is_initialized() -> bool {
    data_dir()
        .map(|p| p.join("store").exists())
        .unwrap_or(false)
}
