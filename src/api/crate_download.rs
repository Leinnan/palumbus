use std::path::PathBuf;

use actix_files::NamedFile;
use actix_web::{
    HttpRequest, HttpResponse, Responder, get,
    web::{self},
};

use crate::{AppState, data::crate_info::CrateMetaData};

#[get("/{one}/{two}/{crate_name}/{version}.crate")]
async fn crates_get(
    path: web::Path<(String, String, String, String)>,
    state: web::Data<AppState>,
    req: HttpRequest,
) -> impl Responder {
    let (one, two, crate_name, version) = path.into_inner();
    let Some(crate_md) = state.crates.get_in_version(&crate_name, &version) else {
        return HttpResponse::NotFound().finish();
    };

    get_file(
        PathBuf::new().join(one).join(two).join(&crate_name),
        &req,
        crate_md,
    )
    .await
}
#[get("/{one}/{crate_name}/{version}.crate")]
async fn crates_get_short(
    path: web::Path<(String, String, String)>,
    state: web::Data<AppState>,
    req: HttpRequest,
) -> impl Responder {
    let (one, crate_name, version) = path.into_inner();
    let Some(crate_md) = state.crates.get_in_version(&crate_name, &version) else {
        return HttpResponse::NotFound().finish();
    };

    get_file(PathBuf::new().join(one).join(&crate_name), &req, crate_md).await
}

async fn get_file(
    request_path: PathBuf,
    req: &HttpRequest,
    crate_md: &CrateMetaData,
) -> HttpResponse {
    if !crate_md.paths_match(&request_path) {
        return HttpResponse::NotFound().finish();
    }

    let Ok(file) = NamedFile::open_async(&crate_md.file_path).await else {
        return HttpResponse::NotFound().finish();
    };
    file.into_response(req)
}

#[get("/config.json")]
async fn config_get(state: web::Data<AppState>) -> impl Responder {
    let mut url = format!("{}", &state.config.target_url);
    if !url.ends_with("/") {
        url.push('/');
    }
    url.push_str("crates_storage/{lowerprefix}/{crate}/{version}.crate");
    let json = serde_json::json!({
          "dl": url,
          "api": null,
          "auth-required": false
        }
    );
    HttpResponse::Ok().json(json)
}

#[get("/{one}/{two}/{crate_name}")]
async fn crates_metadata(
    path: web::Path<(String, String, String)>,
    state: web::Data<AppState>,
    req: HttpRequest,
) -> impl Responder {
    tracing::info!("{:?}", req.headers());
    let (_one, _two, crate_name) = path.into_inner();
    let Some(crate_infos) = state.crates.get(&crate_name) else {
        return HttpResponse::NotFound().finish();
    };
    let mut string = String::new();
    for crate_info in crate_infos.iter() {
        let json = serde_json::to_string(&crate_info.info.root).expect("msg");
        string.push_str(&json);
        string.push('\n');
    }
    HttpResponse::Ok().body(string)
}

pub(super) fn crate_downloader(cfg: &mut web::ServiceConfig) {
    cfg.service(crates_metadata).service(config_get).service(
        web::scope("/crates_storage")
            .service(crates_get_short)
            .service(crates_get),
    );
}
