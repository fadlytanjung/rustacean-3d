//! Axum server: renders the Leptos app and serves the API.

use axum::{Router, routing::get};

/// Builds the HTTP routes. Kept apart from `main` so tests can call it without a network socket.
fn router() -> Router {
    Router::new().route("/healthz", get(healthz))
}

/// Liveness check for Cloud Run and uptime probes.
async fn healthz() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Temporary address; T001-04 replaces it with the Leptos configuration.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, router()).await
}

#[cfg(test)]
mod tests {
    use super::router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    /// AC-001-2: `GET /healthz` returns 200 with body `ok`.
    #[tokio::test]
    async fn healthz_ok() {
        let request = Request::get("/healthz").body(Body::empty()).unwrap();

        let response = router().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(&body[..], b"ok");
    }
}
