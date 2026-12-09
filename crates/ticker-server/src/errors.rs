use crate::api_response::ApiResponse;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use ticker_core::FetchError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Fetch(#[from] FetchError),
    #[error("시세가 없습니다: {0}")]
    NotFound(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            AppError::Fetch(FetchError::UnknownSymbol(..)) => {
                (StatusCode::NOT_FOUND, "UNKNOWN_SYMBOL")
            }
            AppError::Fetch(FetchError::UnsupportedSymbol(..)) => {
                (StatusCode::BAD_REQUEST, "UNSUPPORTED_SYMBOL")
            }
            AppError::Fetch(..) => (StatusCode::BAD_GATEWAY, "UPSTREAM_ERROR"),
            AppError::NotFound(..) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
        };

        if status.is_server_error() {
            eprintln!("{self:?}");
        }

        let body = ApiResponse::fail(code).message(self.to_string());

        (status, Json(body)).into_response()
    }
}
