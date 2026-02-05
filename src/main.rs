mod anilist;
mod error;
mod handlers;
mod models;
mod routes;

use axum::Router;

#[tokio::main]
async fn main() {
    // TODO: Build the router using routes::create_routes()
    // TODO: Set the server address (e.g., "127.0.0.1:3000")
    // TODO: Create a TCP listener with tokio::net::TcpListener
    // TODO: Start the server with axum::serve()

    println!("Server starting...");
}
