use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json,
    Router,
};

use serde::{Deserialize, Serialize};

use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    FromRow,
    SqlitePool,
};

use tower_http::cors::CorsLayer;


// ----------------------------------
// 1. ITEM MODEL
// ----------------------------------

#[derive(Debug, Serialize, FromRow)]
struct Item {
    id: i64,
    name: String,
    description: Option<String>,
}


// ----------------------------------
// 2. REQUEST MODEL
// ----------------------------------

#[derive(Debug, Deserialize)]
struct CreateItem {
    name: String,
    description: Option<String>,
}


// ----------------------------------
// 3. GET /items
// ----------------------------------

async fn get_items(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<Item>>, StatusCode> {

    let items = sqlx::query_as::<_, Item>(
        "SELECT id, name, description FROM items"
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(items))
}


// ----------------------------------
// 4. POST /items
// ----------------------------------

async fn create_item(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), StatusCode> {

    if payload.name.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let result = sqlx::query(
        "INSERT INTO items (name, description) VALUES (?, ?)"
    )
    .bind(payload.name.trim())
    .bind(&payload.description)
    .execute(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let item_id = result.last_insert_rowid();

    let item = sqlx::query_as::<_, Item>(
        "SELECT id, name, description FROM items WHERE id = ?"
    )
    .bind(item_id)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(item)))
}


// ----------------------------------
// 5. MAIN FUNCTION
// ----------------------------------

#[tokio::main]
async fn main() {

    // Connect to SQLite database

   let options = SqliteConnectOptions::new()
    .filename("/Users/samhitha/rust-item-management/items.db")
    .create_if_missing(true);

let pool = SqlitePoolOptions::new()
    .max_connections(5)
    .connect_with(options)
    .await
    .expect("Database connection failed");


    // Create database table

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT
        )
        "
    )
    .execute(&pool)
    .await
    .expect("Table creation failed");


    // Create API routes

    let app = Router::new()
        .route("/items", get(get_items))
        .route("/items", post(create_item))
        .layer(CorsLayer::permissive())
        .with_state(pool);


    // Start server

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running at http://localhost:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}