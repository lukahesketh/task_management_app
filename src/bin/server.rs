// Server side operations, e.g: create a task
use axum::{Router, routing::get, routing::post};

async fn fetch_tasks() {}

async fn post_task() {}

fn server_router() -> Router {
    Router::new()
        .route("/fetch_tasks", get(fetch_tasks))
        .route("/post_tasks", post(post_task))
}

#[tokio::main]
async fn main() {
    let app = server_router();

    let server = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();

    axum::serve(server, app).await.unwrap();
}
