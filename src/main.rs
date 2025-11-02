use actix_web::{App, HttpServer, web};
use dotenvy::dotenv;
use tracing_actix_web::TracingLogger;

use crate::{
    data::app_state::AppState,
    logging::{create_logging_subscriber, init_sub},
};

pub mod api;
pub mod data;
pub mod logging;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let subscriber = create_logging_subscriber("api".into(), "info".into());
    init_sub(subscriber);

    unsafe {
        if std::env::var_os("RUST_LOG").is_none() {
            std::env::set_var("RUST_LOG", "actix_web=info");
        }
    }
    dotenv().ok();
    let data_state = AppState::build();
    let config = data_state.config.clone();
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
