use crate::config::FsConfig;
use crate::error::FsError;
use crate::web::WebState;
use crate::web::api::{ApiResponse, ok};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ConfigInfo {
    pub endpoint: String,
    pub bucket: String,
}

impl ConfigInfo {
    fn from_config(config: &FsConfig) -> Self {
        Self {
            endpoint: config.endpoint.clone(),
            bucket: config.bucket.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct BucketSelectionRequest {
    pub bucket: String,
}

impl BucketSelectionRequest {
    pub fn bucket_name(&self) -> Result<String, FsError> {
        FsConfig::normalize_bucket_name(&self.bucket)
    }
}

pub fn routes() -> Router<WebState> {
    Router::new()
        .route("/api/config", get(get_config))
        .route("/api/config/bucket", post(select_bucket))
}

async fn get_config(State(state): State<WebState>) -> Json<ApiResponse<ConfigInfo>> {
    let config = state.config().await;
    ok(ConfigInfo::from_config(&config))
}

async fn select_bucket(
    State(state): State<WebState>,
    Json(request): Json<BucketSelectionRequest>,
) -> Response {
    let bucket = match request.bucket_name() {
        Ok(bucket) => bucket,
        Err(err) => return bad_request(err.to_string()),
    };

    match FsConfig::save_bucket(&bucket) {
        Ok(()) => {
            let config = state.set_bucket(bucket).await;
            ok(ConfigInfo::from_config(&config)).into_response()
        }
        Err(err) => server_error(err.to_string()),
    }
}

fn bad_request(message: String) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(ApiResponse::<()>::failure(message)),
    )
        .into_response()
}

fn server_error(message: String) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiResponse::<()>::failure(message)),
    )
        .into_response()
}

#[cfg(test)]
#[path = "config_api_tests.rs"]
mod tests;
