use std::{fs, path::Path};

use cargo_toml::Manifest;
use serde::{Deserialize, Serialize};

use crate::{
    configs::ConfigV1,
    crate_format::{Root, adapt_cargo_toml_to_index_entry},
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CrateInfo {
    pub manifest: Manifest,
    pub readme: String,
    pub root: Root,
    pub size: u64,
}

impl CrateInfo {
    pub fn short_description(&self) -> String {
        self.manifest
            .package()
            .description()
            .unwrap_or_default()
            .to_string()
    }

    #[inline]
    pub fn formatted_size(&self) -> String {
        crate::formatting::format_bytes_simple(self.size)
    }
}

impl From<CrateInfo> for CrateVersionBaseInfo {
    fn from(info: CrateInfo) -> Self {
        let short_description = info.short_description();

        CrateVersionBaseInfo {
            name: info.manifest.package().name().to_string(),
            readme: info.readme,
            short_description,
            version: info.manifest.package().version().to_string(),
            license: info
                .manifest
                .package()
                .license()
                .unwrap_or_default()
                .to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CrateVersionBaseInfo {
    pub name: String,
    pub readme: String,
    pub short_description: String,
    pub version: String,
    pub license: String,
}

pub fn read(crate_path: impl AsRef<Path>, config: &ConfigV1) -> CrateInfo {
    let crate_file = fs::read(crate_path).expect("msg");

    use sha2::Digest;
    let checksum = sha2::Sha256::digest(&crate_file);
    let checksum_hex = hex::encode(checksum);
    let size = crate_file.len() as u64;
    let (cargo_toml, readme) = read_crate(crate_file.as_slice()).expect("msg");
    let cargo_toml = cargo_toml::Manifest::from_slice(cargo_toml.as_slice()).expect("msg");
    let root = adapt_cargo_toml_to_index_entry(config, &cargo_toml, checksum_hex);

    CrateInfo {
        manifest: cargo_toml.clone(),
        readme,
        root,
        size,
    }
}

fn read_crate(slice: &[u8]) -> Option<(Vec<u8>, String)> {
    let crate_data = flate2::read::GzDecoder::new(slice);
    let mut crate_data = tar::Archive::new(crate_data);

    let Ok(entries) = crate_data.entries() else {
        return None;
    };

    let mut data = vec![];
    let mut data2 = String::new();
    for mut entry in entries.filter_map(|e| e.ok()) {
        {
            let Ok(path) = entry.path() else {
                continue;
            };
            let count = path.components().count();

            if count != 2 {
                continue;
            }

            if path
                .file_name()
                .is_some_and(|f| f.eq_ignore_ascii_case("Cargo.toml"))
            {
                use std::io::Read;
                entry.read_to_end(&mut data).expect("msg");
                continue;
            }

            if path
                .file_name()
                .is_some_and(|f| f.eq_ignore_ascii_case("README.md"))
            {
                use std::io::Read;
                entry.read_to_string(&mut data2).expect("msg");
            }
        }
    }
    Some((data, data2))
}
