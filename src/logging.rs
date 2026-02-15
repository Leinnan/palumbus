use tracing::Subscriber;
use tracing::subscriber::set_global_default;
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_log::LogTracer;
use tracing_subscriber::{EnvFilter, Registry, fmt, layer::SubscriberExt};

#[doc = "Ensure the default RUST_LOG is present before initializing logging."]
pub fn set_default_log_filter(default_filter: &str) {
    if std::env::var_os("RUST_LOG").is_none() {
        unsafe {
            std::env::set_var("RUST_LOG", default_filter);
        }
    }
}

#[doc = "Create a logging subscriber for the application"]
pub fn create_logging_subscriber(
    name: String,
    default_env_filter: String,
) -> impl Subscriber + Send + Sync {
    // 1. Create the formatting layer for stdout (Pretty)
    let stdout_layer = fmt::layer()
        .pretty() // or .compact() / .full()
        .with_writer(std::io::stdout);
    let file_appender = tracing_appender::rolling::daily("./logs", "app.log");
    // Non-blocking writer improves performance by logging on a dedicated thread
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    #[expect(clippy::mem_forget)]
    std::mem::forget(guard);

    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_env_filter));
    let formatting_layer = BunyanFormattingLayer::new(name, non_blocking);

    Registry::default()
        .with(env_filter)
        .with(JsonStorageLayer)
        .with(formatting_layer)
        .with(stdout_layer)
}

#[doc = "Initialize the application subscriber"]
pub fn init_sub(subscriber: impl Subscriber + Send + Sync) {
    LogTracer::init().expect("Failed to set logger");
    set_global_default(subscriber).expect("Failed to set subscriber");
}
