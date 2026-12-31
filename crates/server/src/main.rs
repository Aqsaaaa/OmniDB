mod routes;

use std::net::SocketAddr;

use axum::http::{HeaderValue, Method};
use omnidb_core::AppState;
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("OMNIDB_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(7878);

    let state = AppState::default_persistent();
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:5173".parse::<HeaderValue>().unwrap(),
            "http://127.0.0.1:5173".parse::<HeaderValue>().unwrap(),
        ])
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any);

    let app = routes::router(state.clone()).layer(cors);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("OmniDB server v{} listening on http://{addr}", omnidb_core::VERSION);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind local server port");

    let shutdown_state = state.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            println!("\nShutting down managed database services...");
            shutdown_state.process_manager.shutdown_all().await;
        })
        .await
        .expect("server exited with error");
}
