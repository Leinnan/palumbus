use std::{
    ops::{Deref, DerefMut},
    path::PathBuf,
};

use palumbus_crate_parser::crate_reader::CrateInfo;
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

impl From<Vec<CrateMetaData>> for CratesVersions {
    fn from(value: Vec<CrateMetaData>) -> Self {
        Self(value)
    }
}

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
