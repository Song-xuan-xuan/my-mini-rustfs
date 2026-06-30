pub mod api;
mod assets;
pub mod config_api;

use crate::client::build_s3_client;
use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use axum::{Router, routing::get};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

#[derive(Clone)]
pub struct WebState {
    config: Arc<RwLock<FsConfig>>,
    pub client: S3Client,
}

impl WebState {
    pub fn new(config: FsConfig, client: S3Client) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            client,
        }
    }

    pub async fn config(&self) -> FsConfig {
        self.config.read().await.clone()
    }

    pub async fn set_bucket(&self, bucket: String) -> FsConfig {
        let mut config = self.config.write().await;
        config.bucket = bucket;
        config.clone()
    }
}

pub async fn serve(config: FsConfig, host: &str, port: u16) -> Result<(), FsError> {
    let client = build_s3_client(&config).await;
    let state = WebState::new(config, client);
    let app = router(state);
    let address = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .map_err(|err| FsError::Other(format!("GUI 监听失败 {address}: {err}")))?;

    println!("GUI 已启动: http://{address}");
    axum::serve(listener, app)
        .await
        .map_err(|err| FsError::Other(format!("GUI 服务异常: {err}")))
}

pub fn router(state: WebState) -> Router {
    Router::new()
        .route("/", get(assets::index))
        .route("/app.css", get(assets::css))
        .route("/browser.css", get(assets::browser_css))
        .route("/app.js", get(assets::js))
        .route("/browser.js", get(assets::browser_js))
        .merge(config_api::routes())
        .merge(api::routes())
        .with_state(state)
        .layer(CorsLayer::permissive())
}
