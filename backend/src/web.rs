//! Serves the React build embedded into the binary (NF-8).

use axum::{
    body::Body,
    http::{HeaderValue, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use rust_embed::{EmbeddedFile, RustEmbed};

/// `frontend/dist`, built with `npm run build`. In debug builds the files
/// are read from disk at runtime; without a build, only the API is served.
#[derive(RustEmbed)]
#[folder = "../frontend/dist"]
#[allow_missing = true]
struct Assets;

/// Vite puts content-hashed files here, so they never change.
const IMMUTABLE_PREFIX: &str = "assets/";

/// Fallback for everything outside `/api`: a file from the build if one
/// matches, otherwise `index.html`, so the SPA's own routes work on reload.
pub async fn fallback(method: Method, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path == "api" || path.starts_with("api/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }

    if !path.is_empty()
        && let Some(file) = Assets::get(path)
    {
        let cache_control = if path.starts_with(IMMUTABLE_PREFIX) {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        return file_response(file, cache_control);
    }
    // Missing hashed assets are a stale page asking for an old build, not an
    // app route; answering with HTML would only produce confusing errors.
    if path.starts_with(IMMUTABLE_PREFIX) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match Assets::get("index.html") {
        Some(index) => file_response(index, "no-cache"),
        None => (
            StatusCode::NOT_FOUND,
            "frontend not built: run `npm run build` in frontend/",
        )
            .into_response(),
    }
}

fn file_response(file: EmbeddedFile, cache_control: &'static str) -> Response {
    let mime = file.metadata.mimetype();
    let content_type =
        HeaderValue::from_str(mime).unwrap_or(HeaderValue::from_static("application/octet-stream"));
    (
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static(cache_control),
            ),
        ],
        Body::from(file.data),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use sqlx::SqlitePool;

    use crate::test_util::TestApp;

    #[sqlx::test]
    async fn unknown_api_paths_are_not_answered_with_the_app(db: SqlitePool) {
        let app = TestApp::new(db);
        let response = app.raw(Method::GET, "/api/nope", None, None).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert!(
            response
                .headers()
                .get("content-type")
                .is_none_or(|value| { !value.to_str().unwrap().starts_with("text/html") })
        );
    }

    #[sqlx::test]
    async fn app_routes_fall_back_to_index_html(db: SqlitePool) {
        let built = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../frontend/dist/index.html")
            .exists();
        let app = TestApp::new(db);
        let response = app.raw(Method::GET, "/list/abc", None, None).await;
        if built {
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()["content-type"], "text/html");
            assert_eq!(response.headers()["cache-control"], "no-cache");
        } else {
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
        }
    }

    #[sqlx::test]
    async fn missing_hashed_assets_are_404(db: SqlitePool) {
        let app = TestApp::new(db);
        let response = app
            .raw(Method::GET, "/assets/old-1234.js", None, None)
            .await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
