mod anilist;
mod error;
mod handlers;
mod models;
mod routes;

#[tokio::main]
async fn main() {
    println!("Server starting...");
    let app = routes::create_routes();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:9090").await.unwrap();
    println!("Listening on http://127.0.0.1:9090");

    axum::serve(listener, app)
        .await
        .unwrap();
}
