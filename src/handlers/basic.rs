use axum::body::Bytes;
use axum::http::header::CONTENT_TYPE;
use axum::{response::IntoResponse, Json};
use serde_json::{json, Value};

// ── Endpoint: info dasar ──────────────────────────────────────────────────────

pub async fn index() -> axum::response::Html<&'static str> {
    axum::response::Html(include_str!("../../static/index.html"))
}

pub async fn app_css() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../static/app.css"),
    )
}

/// Modul ES frontend (static/js). Daftar tegas — aset tetap di-embed ke
/// biner, jadi tidak ada berkas yang perlu ada di sisi pengguna.
macro_rules! js_modul {
    ($($nama:literal => $berkas:literal),* $(,)?) => {
        fn sumber_js(nama: &str) -> Option<&'static str> {
            match nama {
                $($nama => Some(include_str!($berkas)),)*
                _ => None,
            }
        }
    };
}

js_modul! {
    "app.js" => "../../static/js/app.js",
    "api.js" => "../../static/js/api.js",
    "dom.js" => "../../static/js/dom.js",
    "format.js" => "../../static/js/format.js",
    "i18n/en.js" => "../../static/js/i18n/en.js",
    "i18n/id.js" => "../../static/js/i18n/id.js",
    "i18n/index.js" => "../../static/js/i18n/index.js",
    "locale.js" => "../../static/js/locale.js",
    "nav.js" => "../../static/js/nav.js",
    "native.js" => "../../static/js/native.js",
    "routers.js" => "../../static/js/routers.js",
    "routes.js" => "../../static/js/routes.js",
    "state.js" => "../../static/js/state.js",
    "theme.js" => "../../static/js/theme.js",
    "ui/bits.js" => "../../static/js/ui/bits.js",
    "ui/cards.js" => "../../static/js/ui/cards.js",
    "ui/components/button.js" => "../../static/js/ui/components/button.js",
    "ui/components/cards.js" => "../../static/js/ui/components/cards.js",
    "ui/components/collection.js" => "../../static/js/ui/components/collection.js",
    "ui/components/navigation.js" => "../../static/js/ui/components/navigation.js",
    "ui/components/page.js" => "../../static/js/ui/components/page.js",
    "ui/components/table.js" => "../../static/js/ui/components/table.js",
    "ui/dialog.js" => "../../static/js/ui/dialog.js",
    "ui/components/mobile-select.js" => "../../static/js/ui/components/mobile-select.js",
    "ui/field.js" => "../../static/js/ui/field.js",
    "ui/list.js" => "../../static/js/ui/list.js",
    "ui/logic/collection-logic.js" => "../../static/js/ui/logic/collection-logic.js",
    "ui/logic/field-logic.js" => "../../static/js/ui/logic/field-logic.js",
    "ui/logic/i18n-logic.js" => "../../static/js/ui/logic/i18n-logic.js",
    "ui/logic/navigation-logic.js" => "../../static/js/ui/logic/navigation-logic.js",
    "ui/table.js" => "../../static/js/ui/table.js",
    "ui/toast.js" => "../../static/js/ui/toast.js",
    "ui/zhaamon-setup.js" => "../../static/js/ui/zhaamon-setup.js",
    "pages/about.js" => "../../static/js/pages/about.js",
    "pages/active.js" => "../../static/js/pages/active.js",
    "pages/binding.js" => "../../static/js/pages/binding.js",
    "pages/common.js" => "../../static/js/pages/common.js",
    "pages/dashboard.js" => "../../static/js/pages/dashboard.js",
    "pages/log.js" => "../../static/js/pages/log.js",
    "pages/ntp-client.js" => "../../static/js/pages/ntp-client.js",
    "pages/print.js" => "../../static/js/pages/print.js",
    "pages/profiles.js" => "../../static/js/pages/profiles.js",
    "pages/queues.js" => "../../static/js/pages/queues.js",
    "pages/routers.js" => "../../static/js/pages/routers.js",
    "pages/scheduler.js" => "../../static/js/pages/scheduler.js",
    "pages/scripts.js" => "../../static/js/pages/scripts.js",
    "pages/users.js" => "../../static/js/pages/users.js",
    "pages/vouchers.js" => "../../static/js/pages/vouchers.js",
}

/// `/js/<path>` — modul ES frontend.
pub async fn js_asset(axum::extract::Path(path): axum::extract::Path<String>) -> impl IntoResponse {
    match sumber_js(&path) {
        Some(src) => (
            [(CONTENT_TYPE, "application/javascript; charset=utf-8")],
            src,
        )
            .into_response(),
        None => (axum::http::StatusCode::NOT_FOUND, "Modul tidak ditemukan").into_response(),
    }
}

/// Jembatan UI web ↔ aplikasi Android (fallback no-op di browser).
pub async fn bridge_js() -> impl IntoResponse {
    (
        [(CONTENT_TYPE, "application/javascript; charset=utf-8")],
        include_str!("../../static/bridge.js"),
    )
}

// ── Endpoint: aset brand (di-generate oleh scripts/gen-icons.sh) ──────────────

fn png(data: &'static [u8]) -> impl IntoResponse {
    ([(CONTENT_TYPE, "image/png")], Bytes::from_static(data))
}

pub async fn favicon() -> impl IntoResponse {
    png(include_bytes!("../../static/favicon.png"))
}

pub async fn apple_touch_icon() -> impl IntoResponse {
    png(include_bytes!("../../static/apple-touch-icon.png"))
}

pub async fn icon_192() -> impl IntoResponse {
    png(include_bytes!("../../static/icon-192.png"))
}

pub async fn icon_512() -> impl IntoResponse {
    png(include_bytes!("../../static/icon-512.png"))
}

/// Logo header UI untuk tema gelap (turunan dari `assets/brand/logo.png`).
pub async fn brand_logo() -> impl IntoResponse {
    png(include_bytes!("../../static/logo.png"))
}

/// Logo header UI untuk tema terang (turunan dari `assets/brand/logo-light.png`).
pub async fn brand_logo_light() -> impl IntoResponse {
    png(include_bytes!("../../static/logo-light.png"))
}

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

pub async fn info() -> Json<Value> {
    Json(json!({
        "name": "zhaamon-server",
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    }))
}
