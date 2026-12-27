use starwars_server::{build_router, create_state, ServerConfig};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3001);
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "./data/starwars_outer_rim.sqlite".to_string());
    let server_name = std::env::var("SERVER_NAME")
        .unwrap_or_else(|_| "Star Wars: Outer Rim Dedicated Server".to_string());

    let state = create_state(&ServerConfig {
        db_path: db_path.clone(),
        server_name: server_name.clone(),
    })
    .expect("Failed to initialize SQLite database");

    let app = build_router(state);
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("Invalid HOST:PORT bind address");

    tracing::info!("{server_name} v{} listening on http://{addr} (db: {db_path})", env!("CARGO_PKG_VERSION"));

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app).await.expect("Server error");
}
