use std::{
    collections::HashMap,
    io::Read,
    sync::{Arc, Mutex, OnceLock},
};

use axum::{
    Router,
    extract::Path,
    http::{
        HeaderMap, StatusCode,
        header::{self, ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_TYPE, VARY},
    },
    response::{IntoResponse, Response},
    routing::get,
};
use brotli_decompressor::Decompressor;
use include_dir::Dir;
use leptos::{config::LeptosOptions, context::provide_context};
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use mime_guess::from_path;
use tower_http::{CompressionLevel, compression::CompressionLayer, trace::TraceLayer};

use crate::{AppState, app::App, shell::shell};

include!(concat!(
    env!("OUT_DIR"),
    "/generated_kanlo-s3-playground_pkg.rs"
));

/// Returns the router for the Kanlo S3 Playground application.
pub(crate) fn playground_app(leptos_options: LeptosOptions, state: Arc<AppState>) -> Router {
    let routes = generate_route_list(App);

    let router = static_routes(
        &KANLO_S3_PLAYGROUND_ASSETS_DIR,
        &KANLO_S3_PLAYGROUND_PKG_DIR,
    );

    let compression: CompressionLayer =
        CompressionLayer::new().quality(CompressionLevel::Precise(4));
    let shell_options = leptos_options.clone();

    router
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            {
                let state = state.clone();
                move || {
                    provide_context(state.clone());
                }
            },
            move || shell(shell_options.clone()),
        )
        .fallback(file_and_error_handler(shell))
        .layer(TraceLayer::new_for_http())
        .layer(compression)
        .with_state(leptos_options)
}

pub(crate) fn static_routes(
    assets: &'static Dir<'static>,
    pkg: &'static Dir<'static>,
) -> Router<LeptosOptions> {
    Router::new()
        .route(
            "/favicon.ico",
            get(move || async move { serve_asset(assets, "favicon.ico") }),
        )
        .route(
            "/icons/{*path}",
            get(move |Path(path): Path<String>| async move {
                serve_asset(assets, &format!("icons/{path}"))
            }),
        )
        .route(
            "/pkg/{*file}",
            get(
                move |Path(file): Path<String>, headers: HeaderMap| async move {
                    serve_pkg_with_headers(pkg, &file, &headers)
                },
            ),
        )
}

pub(crate) fn serve_asset(asset_dir: &::include_dir::Dir, path: &str) -> Response {
    let Some(file) = asset_dir.get_file(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mime = if path.ends_with(".webmanifest") {
        "application/manifest+json".to_string()
    } else {
        mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string()
    };

    let body = file.contents().to_vec();

    (
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "public, max-age=86400".to_string()),
        ],
        body,
    )
        .into_response()
}

type DecompressedCache = Mutex<HashMap<String, Arc<[u8]>>>;

static DECOMPRESSED: OnceLock<DecompressedCache> = OnceLock::new();

fn decompress_cached(key: &str, compressed: &[u8]) -> Option<Arc<[u8]>> {
    let cache = DECOMPRESSED.get_or_init(Default::default);

    if let Some(hit) = cache.lock().ok()?.get(key) {
        return Some(Arc::clone(hit));
    }

    // Decompress outside the lock so other requests are not blocked.
    let mut out = Vec::new();
    Decompressor::new(compressed, 4096)
        .read_to_end(&mut out)
        .ok()?;
    let out: Arc<[u8]> = out.into();

    cache
        .lock()
        .ok()?
        .entry(key.to_string())
        .or_insert_with(|| Arc::clone(&out));

    Some(out)
}

pub(crate) fn serve_pkg_with_headers(
    pkg: &'static Dir<'static>,
    file: &str,
    headers: &HeaderMap,
) -> Response {
    let path = file.trim_start_matches('/');
    let accepts_brotli = headers
        .get(ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value
                .split(',')
                .any(|encoding| encoding.trim().eq_ignore_ascii_case("br"))
        });

    // .wasm files are only embedded as .br
    let is_wasm = path.ends_with(".wasm");
    let lookup_path = if is_wasm {
        format!("{path}.br")
    } else {
        path.to_string()
    };

    let Some(f) = pkg.get_file(&lookup_path) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };

    let mut response_headers = HeaderMap::new();
    if let Ok(value) = from_path(path).first_or_octet_stream().to_string().parse() {
        response_headers.insert(CONTENT_TYPE, value);
    }
    if let Ok(value) = "Accept-Encoding".parse() {
        response_headers.insert(VARY, value);
    }

    if is_wasm && accepts_brotli {
        if let Ok(value) = "br".parse() {
            response_headers.insert(CONTENT_ENCODING, value);
        }
        return (response_headers, f.contents()).into_response();
    }

    if is_wasm {
        return match decompress_cached(path, f.contents()) {
            Some(bytes) => (response_headers, bytes.to_vec()).into_response(),
            None => (StatusCode::INTERNAL_SERVER_ERROR, "Decompression failed").into_response(),
        };
    }

    (response_headers, f.contents()).into_response()
}
