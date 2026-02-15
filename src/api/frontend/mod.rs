use crate::api::frontend::info::CratePageInfo;
use crate::{api::frontend::pagination::CratesListQuery, data::app_state::AppState};
use actix_web::{HttpRequest, HttpResponse, Responder, get, web};

pub mod info;
mod pagination;

async fn main_page(state: web::Data<AppState>) -> impl Responder {
    let mut ctx = state.create_tera();
    if state.crates.len() > 0 {
        let crates = state.crates.base_info_limit(5);
        ctx.insert("available_crates", &crates.len());
        ctx.insert("crates_info", &crates);
    }
    let Ok(template) = state.template.try_read() else {
        return HttpResponse::InternalServerError().finish();
    };
    let s = template
        .render("base.html", &ctx)
        .map_err(|e| actix_web::error::ErrorInternalServerError(format!("Template error: {}", e)));
    match s {
        Ok(body) => HttpResponse::Ok().content_type("text/html").body(body),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

#[get("/crates")]
async fn browse_all(
    page: Option<web::Query<CratesListQuery>>,
    state: web::Data<AppState>,
) -> impl Responder {
    let query = CratesListQuery::build(page);
    let offset = query.get_offset();
    let pages_amount = query.pages_amount(state.crates.len());
    let mut ctx = state.create_tera();
    let crates = state
        .crates
        .base_info_paginated(offset, query.items_per_page());
    let pagination = query.get_pagination(pages_amount);

    ctx.insert("available_crates", &crates.len());
    ctx.insert("pagination", &pagination);
    ctx.insert("crates_info", &crates);

    let Ok(template) = state.template.try_read() else {
        return HttpResponse::InternalServerError().finish();
    };
    let s = template.render("browse_all.html", &ctx).map_err(|e| {
        tracing::error!("Template error: {}, {:?}", e, e.kind);
        actix_web::error::ErrorInternalServerError(format!("Template error: {}", e))
    });
    match s {
        Ok(body) => HttpResponse::Ok().content_type("text/html").body(body),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}
#[get("/crates/keywords/{keyword}")]
async fn browse_by_keyword(
    keyword: web::Path<String>,
    page: Option<web::Query<CratesListQuery>>,
    state: web::Data<AppState>,
) -> impl Responder {
    let query = CratesListQuery::build(page);
    let offset = query.get_offset();
    let pages_amount = query.pages_amount(state.crates.len());
    let mut ctx = state.create_tera();
    let crates = state.crates.base_info_with_keywords_paginated(
        keyword.to_string(),
        offset,
        query.items_per_page(),
    );
    let pagination = query.get_pagination(pages_amount);

    ctx.insert("available_crates", &crates.len());
    ctx.insert("pagination", &pagination);
    ctx.insert("crates_info", &crates);

    let Ok(template) = state.template.try_read() else {
        return HttpResponse::InternalServerError().finish();
    };
    let s = template.render("browse_all.html", &ctx).map_err(|e| {
        tracing::error!("Template error: {}, {:?}", e, e.kind);
        actix_web::error::ErrorInternalServerError(format!("Template error: {}", e))
    });
    match s {
        Ok(body) => HttpResponse::Ok().content_type("text/html").body(body),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}
#[get("/crates/{crate_name}/{version}")]
async fn crates_get_readme_versioned(
    path: web::Path<(String, String)>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (crate_name, version) = path.into_inner();
    let Some(crate_infos) = state.crates.get(&crate_name) else {
        return HttpResponse::NotFound().finish();
    };
    let Some(crate_info) = CratePageInfo::build(crate_infos, Some(version.as_str())) else {
        return HttpResponse::NotFound().finish();
    };
    let mut ctx = state.create_tera();
    ctx.insert("crate", &crate_info);
    let Ok(template) = state.template.try_read() else {
        return HttpResponse::InternalServerError().finish();
    };
    let s = template
        .render("crate_readme.html", &ctx)
        .map_err(|e| actix_web::error::ErrorInternalServerError(format!("Template error: {}", e)));
    match s {
        Ok(body) => HttpResponse::Ok().content_type("text/html").body(body),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[get("/crates/{crate_name}")]
async fn crates_get_readme(
    path: web::Path<String>,
    state: web::Data<AppState>,
    req: HttpRequest,
) -> impl Responder {
    tracing::info!("{:?}", req.headers());
    let crate_name = path.into_inner();
    let Some(crate_infos) = state.crates.get(&crate_name) else {
        return HttpResponse::NotFound().finish();
    };
    let Some(crate_info) = CratePageInfo::build(crate_infos, None) else {
        return HttpResponse::NotFound().finish();
    };
    let mut ctx = state.create_tera();
    ctx.insert("crate", &crate_info);
    let Ok(template) = state.template.try_read() else {
        return HttpResponse::InternalServerError().finish();
    };
    let s = template
        .render("crate_readme.html", &ctx)
        .map_err(|e| actix_web::error::ErrorInternalServerError(format!("Template error: {}", e)));
    match s {
        Ok(body) => HttpResponse::Ok().content_type("text/html").body(body),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[get("/crates/{crate_name}/versions")]
async fn crates_list_versions(
    path: web::Path<String>,
    state: web::Data<AppState>,
    req: HttpRequest,
) -> impl Responder {
    tracing::info!("{:?}", req.headers());
    let crate_name = path.into_inner();
    let Some(crate_infos) = state.crates.get(&crate_name) else {
        return HttpResponse::NotFound().finish();
    };
    let mut crates_infos = crate_infos.clone();

    crates_infos.sort_by(|a, b| b.info.root.vers.cmp(&a.info.root.vers));

    let Some(crate_info) = CratePageInfo::build(crate_infos, None) else {
        return HttpResponse::NotFound().finish();
    };
    let mut ctx = state.create_tera();
    ctx.insert("crate", &crate_info);

    let Ok(template) = state.template.try_read() else {
        return HttpResponse::InternalServerError().finish();
    };
    let s = template
        .render("crate_versions.html", &ctx)
        .map_err(|e| actix_web::error::ErrorInternalServerError(format!("Template error: {}", e)));
    match s {
        Ok(body) => HttpResponse::Ok().content_type("text/html").body(body),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub(super) fn setup(cfg: &mut web::ServiceConfig) {
    cfg.route("/", web::get().to(main_page))
        .service(browse_all)
        .service(browse_by_keyword)
        .service(crates_list_versions)
        .service(crates_get_readme)
        .service(crates_get_readme_versioned);
}
