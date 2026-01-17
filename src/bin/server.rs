use axum::Json;
use axum::{Router, extract::State, routing::get, routing::post};
use dotenv::dotenv;
use serde::Deserialize;
use sqlx::PgPool;
use std::env;
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    db_pool: PgPool,
}

#[derive(Deserialize)]
struct NewTask {
    user_id: i32,
    task_name: String,
    description: Option<String>,
    status: String,
}

async fn fetch_tasks(State(state): State<Arc<AppState>>) {
    println!("Fetching tasks from pool");
    let app = sqlx::query("SELECT * FROM tasks")
        .fetch_one(&state.db_pool)
        .await
        .unwrap();
    println!("{:?}", app)
}

async fn post_task(State(state): State<Arc<AppState>>, Json(input): Json<NewTask>) {
    sqlx::query(
        "INSERT INTO tasks (user_id, task_name, description, status)
    VALUES ($1, $2, $3, $4)",
    )
    .bind(input.user_id)
    .bind(input.task_name)
    .bind(input.description)
    .bind(input.status)
    .execute(&state.db_pool)
    .await
    .unwrap();
}

fn server_router(app_state: Arc<AppState>) -> Router {
    Router::new()
        .route("/fetch_tasks", get(fetch_tasks))
        .route("/post_tasks", post(post_task))
        .with_state(app_state) // Share the state with all routes
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    let app_state = Arc::new(AppState { db_pool: pool });
    let app = server_router(app_state);

    let server = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(server, app).await.unwrap();
}
