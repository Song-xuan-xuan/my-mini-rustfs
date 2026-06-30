use axum::http::header::CONTENT_TYPE;
use axum::response::{Html, IntoResponse, Response};

const INDEX_HTML: &str = include_str!("static/index.html");
const APP_CSS: &str = include_str!("static/app.css");
const BROWSER_CSS: &str = include_str!("static/browser.css");
const APP_JS: &str = include_str!("static/app.js");
const BROWSER_JS: &str = include_str!("static/browser.js");

pub async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

pub async fn css() -> Response {
    ([(CONTENT_TYPE, "text/css; charset=utf-8")], APP_CSS).into_response()
}

pub async fn browser_css() -> Response {
    ([(CONTENT_TYPE, "text/css; charset=utf-8")], BROWSER_CSS).into_response()
}

pub async fn js() -> Response {
    (
        [(CONTENT_TYPE, "application/javascript; charset=utf-8")],
        APP_JS,
    )
        .into_response()
}

pub async fn browser_js() -> Response {
    (
        [(CONTENT_TYPE, "application/javascript; charset=utf-8")],
        BROWSER_JS,
    )
        .into_response()
}
