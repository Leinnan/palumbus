use envconfig::Envconfig;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "version")]
pub enum Config {
    #[serde(rename = "1")]
    V1(ConfigV1),
}

#[derive(Debug, Serialize, Deserialize, Clone, Envconfig)]
pub struct ConfigV1 {
    #[envconfig(from = "PALUMBUS_TARGET_URL", default = "http://127.0.0.1:8090/")]
    pub target_url: Url,
    #[envconfig(from = "PALUMBUS_HOST", default = "0.0.0.0")]
    pub db_host: String,

    /// Port at which application would be available
    #[envconfig(from = "PALUMBUS_PORT", default = "8090")]
    pub db_port: u16,

    #[serde(default)]
    #[envconfig(from = "PALUMBUS_AUTH_REQUIRED", default = "false")]
    pub auth_required: bool,

    #[serde(default)]
    #[envconfig(from = "PALUMBUS_REGISTRY_NAME", default = "My Registry")]
    pub registry_name: String,

    #[envconfig(from = "PALUMBUS_CRATES_DIR", default = "./stored_crates")]
    pub crates_dir: String,
}
