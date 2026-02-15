use actix_web::{App, HttpServer, web};
use dotenvy::dotenv;
use tracing_actix_web::TracingLogger;

use crate::{
    data::app_state::AppState,
    logging::{create_logging_subscriber, init_sub, set_default_log_filter},
};

pub mod api;
pub mod data;
pub mod database;
pub mod logging;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    set_default_log_filter("info,actix_web=info,actix_server=info");
    let subscriber = create_logging_subscriber("api".into(), "info".into());
    init_sub(subscriber);

    dotenv().ok();
    let data_state = AppState::build();
    let config = data_state.config.clone();
    tracing::info!(
        host = %config.db_host,
        port = config.db_port,
        "Starting HTTP server"
    );
    HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .configure(crate::api::api_cfg)
            .service(actix_files::Files::new("/static", "./static"))
            .app_data(web::Data::new(data_state.clone()))
    })
    .bind((config.db_host.as_str(), config.db_port))?
    .run()
    .await
}
