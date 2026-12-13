//! A headless server holding only the server functions in `lib.rs`.

use dioxus::server::axum;
use dioxus::server::{DioxusRouterExt, FullstackState};

// Link the library so its server functions are registered.
use dioxus_path_params_repro as _;

#[tokio::main]
async fn main() {
    let port = std::env::var("REPRO_PORT").unwrap_or_else(|_| "38917".to_string());
    let router = axum::Router::new()
        .register_server_functions()
        .with_state(FullstackState::headless());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    println!("listening on 127.0.0.1:{port}");
    axum::serve(listener, router).await.unwrap();
}
