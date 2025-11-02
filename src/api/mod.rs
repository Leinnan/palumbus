pub mod crate_download;
pub mod frontend;

pub fn api_cfg(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.configure(frontend::setup)
        .configure(crate_download::crate_downloader);
}
