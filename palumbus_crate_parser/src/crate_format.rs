use ascii::{AsciiChar, AsciiStr, AsciiString};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize, de::Error};
use snafu::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::{
    borrow::Cow,
    fmt, ops,
    path::{Path, PathBuf},
    str::FromStr,
};
use url::Url;

use crate::configs::ConfigV1;

const CRATES_IO_INDEX_URL: &str = "https://github.com/rust-lang/crates.io-index";

#[inline]
pub fn crates_io_index_url() -> Url {
    CRATES_IO_INDEX_URL.parse().expect("msg")
}

/// Contains only alphanumeric, `-`, or `_` characters.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct CrateName(AsciiString);

impl CrateName {
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn to_directory_path(&self) -> PathBuf {
        let mut path = PathBuf::new();
        self.append_prefix_directories(&mut path);
        path.push(self.as_str());
        path
    }

    pub fn append_prefix_directories(&self, index_path: &mut PathBuf) {
        match self.len() {
            0 => unreachable!(),
            1 => index_path.push("1"),
            2 => index_path.push("2"),
            3 => {
                let a = &self[0..1];

                index_path.push("3");
                index_path.push(a.as_str());
            }
            _ => {
                let ab = &self[0..2];
                let cd = &self[2..4];

                index_path.push(ab.as_str());
                index_path.push(cd.as_str());
            }
        };
    }
}

impl fmt::Display for CrateName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for CrateName {
    type Err = CrateNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.try_into()
    }
}

impl TryFrom<&str> for CrateName {
    type Error = CrateNameError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.to_owned().try_into()
    }
}

impl TryFrom<String> for CrateName {
    type Error = CrateNameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        AsciiString::from_ascii(value)
            .map_err(|e| e.ascii_error())?
            .try_into()
    }
}

impl TryFrom<AsciiString> for CrateName {
    type Error = CrateNameError;

    fn try_from(value: AsciiString) -> Result<Self, Self::Error> {
        use crate_name_error::*;

        let first = value.first().context(EmptySnafu)?;
        ensure!(first.is_alphabetic(), InitialAlphaSnafu);

        if let Some(chr) = value.chars().find(|&chr| !valid_crate_name_char(chr)) {
            return ContainsInvalidCharSnafu { chr }.fail();
        }

        Ok(Self(value))
    }
}

#[derive(Debug, Snafu)]
#[snafu(module)]
pub enum CrateNameError {
    #[snafu(display("The crate name cannot be empty"))]
    Empty,

    #[snafu(display("The crate name must start with an alphabetic character"))]
    InitialAlpha,

    #[snafu(display(
        "The crate name must only contain alphanumeric characters, hyphen (-) or underscore (_), not {chr}"
    ))]
    ContainsInvalidChar { chr: char },

    #[snafu(transparent)]
    NotAscii { source: ascii::AsAsciiStrError },
}

impl<'de> Deserialize<'de> for CrateName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let ascii: AsciiString = Deserialize::deserialize(deserializer)?;
        Self::try_from(ascii).map_err(D::Error::custom)
    }
}

impl ops::Index<ops::Range<usize>> for CrateName {
    type Output = AsciiStr;

    fn index(&self, index: ops::Range<usize>) -> &Self::Output {
        self.0.index(index)
    }
}

impl AsRef<Path> for CrateName {
    fn as_ref(&self) -> &Path {
        self.0.as_str().as_ref()
    }
}

fn valid_crate_name_char(chr: AsciiChar) -> bool {
    chr.is_alphanumeric() || chr == AsciiChar::UnderScore || chr == AsciiChar::Minus
}

#[derive(Debug, Clone)]
pub struct RustVersion(Version);

impl FromStr for RustVersion {
    type Err = RustVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use rust_version_error::*;

        let v: Version = match s.parse() {
            Ok(v) => v,
            Err(e) => {
                let version = [s, ".0"].concat();
                match version.parse() {
                    Ok(v) => v,
                    Err(_) => return Err(e)?,
                }
            }
        };

        ensure!(v.pre.is_empty(), PrereleaseSnafu);
        ensure!(v.build.is_empty(), BuildSnafu);

        Ok(Self(v))
    }
}

#[derive(Debug, Snafu)]
#[snafu(module)]
pub enum RustVersionError {
    #[snafu(transparent)]
    Semver { source: semver::Error },

    #[snafu(display("May not specify a prerelease version"))]
    Prerelease,

    #[snafu(display("May not specify a version with build metadata"))]
    Build,
}

impl From<RustVersion> for Version {
    fn from(value: RustVersion) -> Self {
        value.0
    }
}

impl<'de> serde::Deserialize<'de> for RustVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let version = Cow::<str>::deserialize(deserializer)?;
        version.parse().map_err(D::Error::custom)
    }
}

impl serde::Serialize for RustVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Root {
    /// The name of the package.
    pub name: CrateName,

    /// The version of the package this row is describing.
    ///
    /// This must be a valid version number according to the
    /// Semantic Versioning 2.0.0 spec at https://semver.org/.
    pub vers: Version,

    /// Direct dependencies of the package.
    pub deps: Vec<Dependency>,

    /// A SHA256 checksum of the `.crate` file.
    pub cksum: String,

    /// Set of features defined for the package.
    ///
    /// Each feature maps to features or dependencies it enables.
    pub features: BTreeMap<String, Vec<String>>,

    /// Boolean of whether or not this version has been yanked.
    pub yanked: bool,

    /// The `links` value from the package's manifest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<String>,

    /// The schema version of this entry.
    //
    /// If this not specified, it should be interpreted as the default of 1.
    //
    /// Cargo (starting with version 1.51) will ignore versions it does not
    /// recognize. This provides a method to safely introduce changes to index
    /// entries and allow older versions of cargo to ignore newer entries it
    /// doesn't understand. Versions older than 1.51 ignore this field, and
    /// thus may misinterpret the meaning of the index entry.
    //
    /// The current values are:
    //
    /// * 1: The schema as documented here, not including newer additions.
    ///   This is honored in Rust version 1.51 and newer.
    /// * 2: The addition of the `features2` field.
    ///   This is honored in Rust version 1.60 and newer.
    pub v: u32,

    /// Features with new, extended syntax, such as namespaced
    /// features (`dep:`) and weak dependencies (`pkg?/feat`).
    //
    /// This is separated from `features` because versions older than 1.19
    /// will fail to load due to not being able to parse the new syntax, even
    /// with a `Cargo.lock` file.
    //
    /// Cargo will merge any values listed here with the "features" field.
    //
    /// If this field is included, the "v" field should be set to at least 2.
    //
    /// Registries are not required to use this field for extended feature
    /// syntax, they are allowed to include those in the "features" field.
    /// Using this is only necessary if the registry wants to support cargo
    /// versions older than 1.19, which in practice is only crates.io since
    /// those older versions do not support other registries.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub features2: BTreeMap<String, Vec<String>>,

    /// The minimal supported Rust version
    ///
    /// This must be a valid version requirement without an operator (e.g. no `=`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rust_version: Option<RustVersion>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Dependency {
    /// Name of the dependency.
    ///
    /// If the dependency is renamed from the original package
    /// name, this is the new name. The original package name is
    /// stored in the `package` field.
    pub name: String,

    /// The SemVer requirement for this dependency.
    ///
    /// This must be a valid version requirement defined at
    /// https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html.
    pub req: VersionReq,

    /// Features enabled for this dependency.
    pub features: Vec<String>,

    /// Whether or not this is an optional dependency.
    pub optional: bool,

    /// Whether or not default features are enabled.
    // pub default_features: bool,

    /// The target platform for the dependency.
    ///
    /// A string such as `cfg(windows)`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,

    /// The dependency kind.
    ///
    /// Note: this is a required field, but a small number of entries
    /// exist in the crates.io index with either a missing or null
    /// `kind` field due to implementation bugs.
    pub kind: DependencyKind,

    /// The URL of the index of the registry where this dependency
    /// is from.
    ///
    /// If not specified or null, it is assumed the dependency is
    /// in the current registry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry: Option<Url>,

    /// If the dependency is renamed, this is the actual package
    /// name.
    ///
    /// If not specified or null, this dependency is not renamed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum DependencyKind {
    #[allow(unused)]
    // Stored in the index, but not actually used by Cargo
    Dev,
    Build,
    Normal,
}

pub fn adapt_cargo_toml_to_index_entry(
    config: &ConfigV1,
    cargo_toml: &cargo_toml::Manifest,
    checksum_hex: String,
) -> Root {
    // Remove features that refer to dev-dependencies as we don't
    // track those anyway.
    {
        // Ignore dependencies that also occur as a regular or build
        // dependency, as we *do* track those.
        let reg_dep_names = cargo_toml.dependencies.keys();
        let build_dep_names = cargo_toml.build_dependencies.keys();
        let mut only_dev_dep_names = cargo_toml.dev_dependencies.keys().collect::<BTreeSet<_>>();
        for name in reg_dep_names.chain(build_dep_names) {
            only_dev_dep_names.remove(name);
        }

        // for name in only_dev_dep_names {
        //     // We don't care about the official package name here as the
        //     // feature syntax has to match the user-specified dependency
        //     // name.
        //     let prefix = format!("{name}/");

        //     for enabled in cargo_toml.features.values_mut() {
        //         enabled.retain(|enable| !enable.starts_with(&prefix));
        //     }
        // }
    }

    let mut deps: Vec<_> = cargo_toml
        .dependencies
        .iter()
        .map(|(name, dep)| adapt_dependency(config, dep, name.as_str()))
        .collect();

    let build_deps = cargo_toml.build_dependencies.iter().map(|(name, dep)| {
        let mut dep = adapt_dependency(config, dep, name.as_str());
        dep.kind = DependencyKind::Build;
        dep
    });
    deps.extend(build_deps);

    for (target, defn) in &cargo_toml.target {
        let target_deps = defn.dependencies.iter().map(|(name, dep)| {
            let mut dep = adapt_dependency(config, dep, name.as_str());
            dep.target = Some(target.clone());
            dep
        });
        deps.extend(target_deps);
    }

    // FUTURE: Opt-in to checking that all dependencies already exist
    let package = cargo_toml.package.as_ref().unwrap();
    Root {
        name: package.name().try_into().unwrap(),
        vers: Version::from_str(package.version()).unwrap(),
        deps,
        cksum: checksum_hex,
        features: cargo_toml.features.clone(),
        yanked: false,
        links: package.links.clone(),
        v: 2,
        features2: Default::default(),
        rust_version: package
            .rust_version()
            .and_then(|rust_version| RustVersion::from_str(rust_version).ok()),
    }
}

fn adapt_dependency(config: &ConfigV1, dep: &cargo_toml::Dependency, name: &str) -> Dependency {
    let registry_index = dep.detail().and_then(|detail| {
        detail
            .registry_index
            .as_ref()
            .and_then(|i| Url::parse(i.as_str()).ok())
    });
    Dependency {
        name: name.to_string(),
        req: VersionReq::from_str(dep.req()).unwrap(),
        features: dep.req_features().iter().map(|s| s.to_string()).collect(),
        optional: dep.optional(),
        target: None,
        kind: DependencyKind::Normal,
        registry: adapt_index(config, registry_index),
        package: dep.package().map(|p| p.to_string()),
    }
}

#[inline]
fn adapt_index(config: &ConfigV1, registry_index: Option<Url>) -> Option<Url> {
    // The dependency is in...
    match registry_index {
        // ...crates.io
        None => Some(crates_io_index_url()),

        // ...this registry
        Some(url) if url == config.target_url => None,

        // ...another registry
        r => r,
    }
}
