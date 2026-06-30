use crate::error::FsError;
use crate::services::{buckets, objects, transfers};
use crate::web::WebState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete as axum_delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub ok: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn failure(message: String) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(message),
        }
    }
}
#[derive(Debug, Deserialize)]
pub struct PrefixQuery {
    pub prefix: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct ObjectKeyQuery {
    pub key: String,
}
#[derive(Debug, Deserialize)]
pub struct UploadPathRequest {
    pub local_path: String,
    pub object_name: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct DownloadPathRequest {
    pub object_name: String,
    pub local_path: String,
}
#[derive(Debug, Deserialize)]
pub struct CopyMoveRequest {
    pub source_key: String,
    pub dest_key: String,
}
#[derive(Debug, Deserialize)]
pub struct PrefixPathRequest {
    pub local_dir: String,
    pub prefix: String,
}

pub fn routes() -> Router<WebState> {
    Router::new()
        .route("/api/buckets", get(list_buckets))
        .route("/api/buckets/{bucket}", post(create_bucket))
        .route("/api/buckets/{bucket}", axum_delete(delete_bucket))
        .route("/api/objects", get(list_objects))
        .route("/api/objects/browse", get(browse_objects))
        .route("/api/objects/stat", get(stat_object))
        .route("/api/objects/upload-path", post(upload_path))
        .route("/api/objects/download-path", post(download_path))
        .route("/api/objects", axum_delete(delete_object))
        .route("/api/objects/copy", post(copy_object))
        .route("/api/objects/move", post(move_object))
        .route("/api/objects/upload-dir", post(upload_dir))
        .route("/api/objects/sync", post(sync_dir))
}

pub fn ok<T: Serialize>(data: T) -> Json<ApiResponse<T>> {
    Json(ApiResponse::success(data))
}

pub fn fail(message: String) -> (StatusCode, Json<ApiResponse<()>>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiResponse::failure(message)),
    )
}

fn result_response<T: Serialize>(result: Result<T, FsError>) -> Response {
    match result {
        Ok(data) => ok(data).into_response(),
        Err(err) => fail(err.to_string()).into_response(),
    }
}

async fn list_buckets(State(state): State<WebState>) -> Response {
    result_response(buckets::list_buckets(&state.client).await)
}

async fn create_bucket(State(state): State<WebState>, Path(bucket): Path<String>) -> Response {
    result_response(
        buckets::create_bucket(&state.client, &bucket)
            .await
            .map(|_| transfers::TransferResult {
                message: format!("bucket 创建成功: {bucket}"),
            }),
    )
}

async fn delete_bucket(State(state): State<WebState>, Path(bucket): Path<String>) -> Response {
    result_response(
        buckets::delete_bucket(&state.client, &bucket)
            .await
            .map(|_| transfers::TransferResult {
                message: format!("bucket 删除成功: {bucket}"),
            }),
    )
}

async fn list_objects(State(state): State<WebState>, Query(query): Query<PrefixQuery>) -> Response {
    let config = state.config().await;
    result_response(objects::list_objects(&state.client, &config, query.prefix.as_deref()).await)
}

async fn browse_objects(
    State(state): State<WebState>,
    Query(query): Query<PrefixQuery>,
) -> Response {
    let config = state.config().await;
    result_response(objects::browse_objects(&state.client, &config, query.prefix.as_deref()).await)
}

async fn stat_object(
    State(state): State<WebState>,
    Query(query): Query<ObjectKeyQuery>,
) -> Response {
    let config = state.config().await;
    result_response(objects::stat_object(&state.client, &config, &query.key).await)
}

async fn upload_path(
    State(state): State<WebState>,
    Json(request): Json<UploadPathRequest>,
) -> Response {
    let config = state.config().await;
    let object_name =
        match transfers::resolve_object_name(&request.local_path, request.object_name.as_deref()) {
            Ok(value) => value,
            Err(err) => return fail(err.to_string()).into_response(),
        };
    result_response(
        transfers::upload_file(&state.client, &config, &request.local_path, &object_name).await,
    )
}

async fn download_path(
    State(state): State<WebState>,
    Json(request): Json<DownloadPathRequest>,
) -> Response {
    let config = state.config().await;
    result_response(
        transfers::download_to_path(
            &state.client,
            &config,
            &request.object_name,
            &request.local_path,
        )
        .await,
    )
}

async fn delete_object(
    State(state): State<WebState>,
    Query(query): Query<ObjectKeyQuery>,
) -> Response {
    let config = state.config().await;
    result_response(
        objects::delete_object(&state.client, &config, &query.key)
            .await
            .map(|_| transfers::TransferResult {
                message: format!("删除成功: {}", query.key),
            }),
    )
}

async fn copy_object(
    State(state): State<WebState>,
    Json(request): Json<CopyMoveRequest>,
) -> Response {
    let config = state.config().await;
    result_response(
        objects::copy_object(
            &state.client,
            &config,
            &request.source_key,
            &request.dest_key,
        )
        .await
        .map(|_| transfers::TransferResult {
            message: format!("复制成功: {} -> {}", request.source_key, request.dest_key),
        }),
    )
}

async fn move_object(
    State(state): State<WebState>,
    Json(request): Json<CopyMoveRequest>,
) -> Response {
    let config = state.config().await;
    result_response(
        objects::move_object(
            &state.client,
            &config,
            &request.source_key,
            &request.dest_key,
        )
        .await
        .map(|_| transfers::TransferResult {
            message: format!("移动成功: {} -> {}", request.source_key, request.dest_key),
        }),
    )
}

async fn upload_dir(
    State(state): State<WebState>,
    Json(request): Json<PrefixPathRequest>,
) -> Response {
    let config = state.config().await;
    result_response(
        transfers::upload_dir(&state.client, &config, &request.local_dir, &request.prefix).await,
    )
}

async fn sync_dir(
    State(state): State<WebState>,
    Json(request): Json<PrefixPathRequest>,
) -> Response {
    let config = state.config().await;
    result_response(
        transfers::sync_dir(&state.client, &config, &request.local_dir, &request.prefix).await,
    )
}

#[cfg(test)]
#[path = "api_tests.rs"]
mod tests;
