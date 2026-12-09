mod api_response;
mod errors;
mod quote_response;

use crate::api_response::ApiResponse;
use crate::errors::AppError;
use crate::quote_response::QuoteResponse;
use axum::extract::Path;
use axum::routing::get;
use axum::{Json, Router};
use ticker_core::{QuoteSource, Upbit};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello))
        .route("/quotes/{symbol}", get(quote));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}

async fn hello() -> &'static str {
    "hello"
}

async fn quote(Path(symbol): Path<String>) -> Result<Json<ApiResponse<QuoteResponse>>, AppError> {
    let quotes = Upbit.fetch_quotes(&[&symbol]).await?;
    let quote = quotes
        .into_iter()
        .next()
        .ok_or(AppError::NotFound(symbol))?;

    Ok(Json(ApiResponse::ok(QuoteResponse::from(quote))))
}
