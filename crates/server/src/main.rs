//! Axum server: renders the Leptos app and serves the API.

use std::io::IsTerminal;

use app::{App, shell};
use axum::{Router, body::Body, http::Request, routing::get};
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;
use tracing_subscriber::EnvFilter;

/// Builds the HTTP routes. Kept apart from `main` so tests can call it without a network socket.
fn router(options: LeptosOptions) -> Router {
    let routes = generate_route_list(App);

    Router::new()
        // Not `/healthz`: Cloud Run reserves some paths ending in `z` (docs/10).
        .route("/health", get(health))
        .leptos_routes(&options, routes, {
            let options = options.clone();
            move || shell(options.clone())
        })
        // Serves the browser bundle (`/pkg/…`) and renders a 404 page for anything else.
        .fallback(leptos_axum::file_and_error_handler(shell))
        .layer(
            TraceLayer::new_for_http()
                // Path only, never the query string: it can carry tokens (docs/17 §1).
                .make_span_with(|request: &Request<Body>| {
                    tracing::info_span!(
                        "request",
                        method = %request.method(),
                        path = %request.uri().path(),
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(options)
}

/// Liveness check for uptime probes.
async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Log level comes from `RUST_LOG` (docs/16 §4); `info` when it is not set.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        // Colours only in a terminal; Cloud Run gets plain lines.
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    // cargo-leptos sets the `LEPTOS_*` variables locally; the container sets them on Cloud Run.
    let options = get_configuration(None)?.leptos_options;
    let addr = options.site_addr;

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");
    axum::serve(listener, router(options)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use leptos::prelude::LeptosOptions;
    use tower::ServiceExt;

    fn test_options() -> LeptosOptions {
        LeptosOptions::builder().output_name("rustacean-3d").build()
    }

    async fn get(path: &str) -> (StatusCode, String) {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = router(test_options()).oneshot(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// AC-001-2: `GET /health` returns 200 with body `ok`.
    #[tokio::test]
    async fn health_ok() {
        let (status, body) = get("/health").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "ok");
    }

    /// AC-001-1, server part: `GET /` returns the rendered app and the script that hydrates it.
    #[tokio::test]
    async fn root_serves_rendered_app_with_hydration_script() {
        let (status, html) = get("/").await;

        assert_eq!(status, StatusCode::OK);
        assert!(html.contains("<h1>rustacean-3d</h1>"), "{html}");
        assert!(html.contains("/pkg/rustacean-3d.js"), "{html}");
    }

    /// AC-001-5, server part: `GET /spike/ownership` is routed and renders the scene's canvas.
    #[tokio::test]
    async fn spike_route_serves_the_scene_page() {
        let (status, html) = get("/spike/ownership").await;

        assert_eq!(status, StatusCode::OK);
        assert!(html.contains(r#"<canvas id="scene""#), "{html}");
    }
}
