use std::{
    collections::BTreeMap,
    ops::{Deref, DerefMut},
    path::PathBuf,
};

use palumbus_crate_parser::{configs::ConfigV1, crate_reader::CrateInfo};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrateVersionInfo {
    pub version: String,
    pub size: String,
    pub licence: String,
}

impl From<&CrateMetaData> for CrateVersionInfo {
    fn from(meta: &CrateMetaData) -> Self {
        Self {
            version: meta.info.root.vers.to_string(),
            licence: meta
                .info
                .manifest
                .package()
                .license()
                .unwrap_or_default()
                .to_string(),
            size: meta.info.formatted_size(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CrateBaseInfo {
    pub name: String,
    pub description: String,
    pub latest_version: String,
    pub versions: u64,
}

impl From<&CratesVersions> for CrateBaseInfo {
    fn from(root: &CratesVersions) -> Self {
        let Some(latest) = root.newest() else {
            return Self::default();
        };
        Self {
            name: latest.info.root.name.to_string(),
            latest_version: latest.info.root.vers.to_string(),
            description: latest.info.short_description(),
            versions: root.len() as u64,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CrateMetaData {
    pub info: CrateInfo,
    pub file_path: String,
}
impl CrateMetaData {
    #[inline]
    pub fn paths_match(&self, path: &PathBuf) -> bool {
        self.info.root.name.to_directory_path().eq(path)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CratesVersions(Vec<CrateMetaData>);

impl Deref for CratesVersions {
    type Target = Vec<CrateMetaData>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for CratesVersions {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl CratesVersions {
    /// Returns the newest version of the crate.
    pub fn newest(&self) -> Option<&CrateMetaData> {
        self.0.iter().max_by_key(|info| info.info.root.vers.clone())
    }

    /// Returns the specific version of the crate.
    pub fn specific(&self, version: &str) -> Option<&CrateMetaData> {
        self.0
            .iter()
            .find(|info| info.info.root.vers.to_string().eq(version))
    }

    #[inline]
    pub fn json_info(&self) -> String {
        let mut string = String::new();
        for crate_info in self
            .iter()
            .filter_map(|f| serde_json::to_string(&f.info.root).ok())
        {
            string.push_str(&crate_info);
            string.push('\n');
        }
        string
    }
}

#[derive(Debug, Clone, Default)]
pub struct CratesDatabase(BTreeMap<String, CratesVersions>);

impl CratesDatabase {
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }

    pub fn get_in_version(&self, name: &str, version: &str) -> Option<&CrateMetaData> {
        let crate_infos = self.get(name)?;
        crate_infos.specific(version)
    }

    pub fn base_info_paginated(&self, offset: usize, amount: usize) -> Vec<CrateBaseInfo> {
        self.values()
            .skip(offset)
            .take(amount)
            .map(|c| c.into())
            .collect()
    }

    pub fn base_info_limit(&self, amount: usize) -> Vec<CrateBaseInfo> {
        self.values().take(amount).map(|c| c.into()).collect()
    }

    pub fn base_info_all(&self) -> Vec<CrateBaseInfo> {
        self.values().map(|c| c.into()).collect()
    }

    pub fn load_from_dir(config: &ConfigV1) -> Self {
        let Ok(dir) = std::fs::read_dir(&config.crates_dir) else {
            return Self::new();
        };
        let mut valid_documents: BTreeMap<String, CratesVersions> = BTreeMap::new();
        for entry in dir.filter_map(|e| e.ok()) {
            let path = entry.path();
            let root = palumbus_crate_parser::crate_reader::read(path.as_path(), config);
            let path_str = path.to_string_lossy().to_string();
            match valid_documents.get_mut(root.root.name.as_str()) {
                Some(versions) => {
                    versions.0.push(CrateMetaData {
                        info: root,
                        file_path: path_str,
                    });
                }
                None => {
                    valid_documents.insert(
                        root.root.name.to_string(),
                        CratesVersions(vec![CrateMetaData {
                            info: root,
                            file_path: path_str,
                        }]),
                    );
                }
            }
        }
        Self(valid_documents)
    }
}

impl Deref for CratesDatabase {
    type Target = BTreeMap<String, CratesVersions>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
