use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Serialize, Deserialize, Debug)]
pub struct ModManifest {
    pub name: String,
    pub files: Vec<String>,
}

pub fn delete_mod(manifest_path: &str, dest_dir: &str) -> Result<(), Box<dyn Error>> {
    let manifest_file = Path::new(manifest_path);
    let content = fs::read_to_string(manifest_file)?;
    let manifest: ModManifest = serde_json::from_str(&content)?;

    let dest = Path::new(dest_dir);

    for rel_path in manifest.files {
        let full_path = dest.join(&rel_path);
        if full_path.exists() {
            fs::remove_file(&full_path)?;
        }
    }

    fs::remove_file(manifest_file)?;
    Ok(())
}

pub fn save_mod(mod_path: &str, tree_dir: Option<&str>) -> Result<PathBuf, Box<dyn Error>> {
    let archive_path = Path::new(mod_path);
    let mod_name = archive_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Impossible d'extraire le nom du mod depuis le chemin")?
        .to_string();

    let file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut files = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        if entry.is_file() {
            files.push(entry.name().to_string());
        }
    }

    let manifest = ModManifest {
        name: mod_name.clone(),
        files,
    };

    let target_dir = Path::new(tree_dir.unwrap_or("tree"));
    fs::create_dir_all(target_dir)?;

    let output_path = target_dir.join(format!("{mod_name}.json"));
    let json = serde_json::to_string_pretty(&manifest)?;
    fs::write(&output_path, json)?;

    Ok(output_path)
}

pub fn extract_to(archive_path: &str, dest_dir: &str) -> Result<(), Box<dyn Error>> {
    let file = File::open(Path::new(archive_path))?;
    let mut archive = ZipArchive::new(file)?;
    let dest = Path::new(dest_dir);

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let out_path = match entry.enclosed_name() {
            Some(path) => dest.join(path),
            None => continue,
        };

        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            io::copy(&mut entry, &mut out_file)?;
        }
    }

    Ok(())
}