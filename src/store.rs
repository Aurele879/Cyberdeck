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
    // Deletes the files listed in the JSON manifest, then deletes the manifest.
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

pub fn save_mod(mod_path: &str) -> Result<PathBuf, Box<dyn Error>> {
    // Saves the list of files from a ZIP archive into a JSON manifest under tree/.
    let archive_path = Path::new(mod_path);
    let mod_name = archive_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("[!] Failed to extract mod name from path")?
        .to_string();

    let file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut files = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        if entry.is_file() {
            if let Some(enclosed) = entry.enclosed_name() {
                files.push(enclosed.to_string_lossy().into_owned());
            }
        }
    }

    let manifest = ModManifest {
        name: mod_name.clone(),
        files,
    };

    let target_dir = Path::new("tree");
    fs::create_dir_all(target_dir)?;

    let output_path = target_dir.join(format!("{mod_name}.json"));
    let json = serde_json::to_string_pretty(&manifest)?;
    fs::write(&output_path, json)?;

    Ok(output_path)
}

pub fn extract_to(archive_path: &str, dest_dir: &str) -> Result<(), Box<dyn Error>> {
    // Extracts the contents of a ZIP archive into the specified destination folder.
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

pub fn get_mods_list() -> Vec<String> {
    // Returns the sorted list of mod names present in tree/ (without the .json extension).
    let mut mods = Vec::new();
    let entries = match fs::read_dir("tree") {
        Ok(entries) => entries,
        Err(_) => return mods,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                mods.push(stem.to_string());
            }
        }
    }

    mods.sort();
    mods
}