use axum::{Json, Router, extract::Extension, http::StatusCode, routing::get};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres};
use tracing::{Level, info};
use tracing_subscriber;

#[derive(Serialize, Deserialize)]
struct Post {
    id: i32,
    title: String,
    body: String,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    // Initialize tracing for logging
    dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new().connect(&url).await?;
    info!("Connected to the database!");

    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let app = Router::new()
        // root
        .route("/", get(root))
        .route("/posts", get(get_posts))
        // Extension layer
        .layer(Extension(pool));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    info!("Server is running on http://0.0.0.0:5000");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}

async fn root() -> &'static str {
    "Hello, World!"
}
async fn get_posts(
    Extension(pool): Extension<Pool<Postgres>>,
) -> Result<Json<Vec<Post>>, StatusCode> {
    let posts = sqlx::query_as!(Post, "SELECT id, title, body FROM posts")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(posts))
}
