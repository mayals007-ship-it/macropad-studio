use std::path::Path;

use tracing_subscriber::EnvFilter;

pub fn init(root: &Path) {
    let logs = root.join("logs");
    let _ = std::fs::create_dir_all(&logs);

    let file_appender = tracing_appender::rolling::daily(&logs, "app.log");
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let _ = tracing_subscriber::fmt()
        .with_writer(file_appender)
        .with_env_filter(filter)
        .try_init();

    tracing::info!("MacroPad Studio starting");
}
