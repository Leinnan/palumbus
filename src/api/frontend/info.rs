use crate::data::crate_info::{CrateVersionInfo, CratesVersions};
use markdown::{CompileOptions, ParseOptions};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CratePageInfo {
    pub name: String,
    pub versions_text: String,
    pub about_url: String,
    pub versions_url: String,
    pub short_description: String,
    pub version: String,
    pub versions: Vec<CrateVersionInfo>,
    pub keywords: Vec<String>,
    pub licence: String,
    pub author: String,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub docs: Option<String>,
    pub body: Option<String>,
}

impl CratePageInfo {
    pub fn build(versions: &CratesVersions, version: Option<&str>) -> Option<CratePageInfo> {
        let meta = match version {
            Some(v) => versions.specific(v),
            None => versions.newest(),
        }?;
        let versions_text = match versions.len() {
            1 => "1 Version".to_string(),
            n => format!("{} Versions", n),
        };
        let about_url = match version {
            Some(v) => format!("/crates/{}/{}", meta.info.root.name, v),
            None => format!("/crates/{}", meta.info.root.name),
        };
        let versions: Vec<CrateVersionInfo> = versions.iter().map(|c| c.into()).collect();

        Some(Self {
            name: meta.info.root.name.as_str().to_string(),
            versions_text,
            about_url,
            versions,
            versions_url: format!("/crates/{}/versions", meta.info.root.name),
            short_description: meta.info.short_description(),
            version: meta.info.root.vers.to_string(),
            keywords: meta.info.manifest.package().keywords().into(),
            licence: meta
                .info
                .manifest
                .package()
                .license()
                .unwrap_or("Unknown")
                .to_string(),
            author: meta
                .info
                .manifest
                .package
                .as_ref()
                .map(|p| p.authors().join(", "))
                .unwrap_or_default(),
            homepage: meta
                .info
                .manifest
                .package()
                .homepage()
                .map(|e| e.to_string()),
            repository: meta
                .info
                .manifest
                .package()
                .repository()
                .map(|e| e.to_string()),
            docs: meta
                .info
                .manifest
                .package()
                .documentation()
                .map(|e| e.to_string()),
            body: markdown::to_html_with_options(
                &meta.info.readme,
                &markdown::Options {
                    parse: ParseOptions::gfm(),
                    compile: CompileOptions {
                        allow_dangerous_html: true,
                        ..CompileOptions::gfm()
                    },
                },
            )
            .ok(),
        })
    }
}
