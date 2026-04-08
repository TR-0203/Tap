use std::net::SocketAddr;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

mod routes;
mod business;
mod entities;

#[tokio::main]
async fn main() {
    let app = routes::create_routes()
        .layer(CorsLayer::permissive());

    let addr: SocketAddr = ([127, 0, 0, 1], 8080).into();
    let listener = TcpListener::bind(addr).await.unwrap();
    println!("🚀 Server listening on http://{}", addr);

    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}
