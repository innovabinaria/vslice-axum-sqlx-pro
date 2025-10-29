use crate::infrastructure::db;
use crate::presentation;
use crate::shared::{config::Settings, types::AppState};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub async fn bootstrap() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer().compact())
        .init();

    let settings = Settings::from_env();
    let state = AppState::new(&settings.database_url).await?;
    db::run_migrations(&state.pool).await?;

    let app: axum::Router<()> = presentation::router(state);
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], settings.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
