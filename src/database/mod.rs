use crate::data::crate_info::{CrateBaseInfo, CrateMetaData, CratesVersions};
use palumbus_crate_parser::configs::ConfigV1;
use std::{collections::BTreeMap, ops::Deref};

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

    pub fn base_info_with_keywords_paginated(
        &self,
        keyword: String,
        offset: usize,
        amount: usize,
    ) -> Vec<CrateBaseInfo> {
        self.values()
            .filter(|c| {
                c.iter()
                    .any(|v| v.info.manifest.package().keywords().contains(&keyword))
            })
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
                    versions.push(CrateMetaData {
                        info: root,
                        file_path: path_str,
                    });
                }
                None => {
                    valid_documents.insert(
                        root.root.name.to_string(),
                        vec![CrateMetaData {
                            info: root,
                            file_path: path_str,
                        }]
                        .into(),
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
