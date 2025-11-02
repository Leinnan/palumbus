use envconfig::Envconfig;
use palumbus_crate_parser::configs::ConfigV1;
use tera::Tera;

use super::crate_info::CratesDatabase;

#[derive(Clone)]
pub struct AppState {
    pub template: tera::Tera,
    pub config: ConfigV1,
    pub crates: CratesDatabase,
}
impl AppState {
    pub fn create_tera(&self) -> tera::Context {
        let mut ctx = tera::Context::new();
        ctx.insert("site_name", &self.config.registry_name);
        ctx.insert("site_base_url", self.config.target_url.as_str());
        ctx
    }
    pub fn build() -> Self {
        let template = Tera::new("templates/**").expect("Failed to read templates");
        let config = ConfigV1::init_from_env().expect("Failed to init config");
        let crates = CratesDatabase::load_from_dir(&config);
        AppState {
            template,
            config,
            crates,
        }
    }
}
