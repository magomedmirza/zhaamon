//! Tabel rute HTTP dan layer yang melindunginya.

use std::time::Duration;

use axum::{
    error_handling::HandleErrorLayer,
    extract::Request,
    http::StatusCode,
    middleware::{self, Next},
    response::IntoResponse,
    routing::{delete, get, post, put},
    BoxError, Router,
};
use tower::{timeout::TimeoutLayer, ServiceBuilder};

use crate::error::AppError;
use crate::handlers::{basic::*, devices::*, ntp::*, profiles::*, routers::*, system::*, users::*};
use crate::middleware::{insert_deadline, local_request};
use crate::state::AppState;

pub fn build_router(state: AppState, port: u16, request_timeout: Duration) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/app.css", get(app_css))
        .route("/js/{*path}", get(js_asset))
        .route("/bridge.js", get(bridge_js))
        .route("/favicon.png", get(favicon))
        .route("/apple-touch-icon.png", get(apple_touch_icon))
        .route("/icon-192.png", get(icon_192))
        .route("/icon-512.png", get(icon_512))
        .route("/logo.png", get(brand_logo))
        .route("/logo-light.png", get(brand_logo_light))
        .route("/api/health", get(health))
        .route("/api/info", get(info))
        .route(
            "/api/system/voucher-expiry-template",
            get(voucher_expiry_template),
        )
        .route(
            "/api/routers/{id}/system/voucher-expiry-template",
            get(router_voucher_expiry_template),
        )
        .route("/api/routers", get(list_routers).post(create_router))
        .route("/api/routers/test", post(test_router))
        .route(
            "/api/routers/{id}",
            put(update_router).delete(delete_router),
        )
        .route("/api/routers/{id}/status", post(router_status))
        .route(
            "/api/routers/{id}/profile-metadata/link",
            post(link_router_profiles),
        )
        .route(
            "/api/routers/{id}/hotspot/profiles",
            get(hotspot_profiles).post(create_profile),
        )
        .route(
            "/api/routers/{id}/hotspot/profiles/{pid}",
            post(update_profile).delete(delete_profile),
        )
        .route(
            "/api/routers/{id}/hotspot/users",
            get(hotspot_users)
                .post(create_hotspot_user)
                .delete(delete_all_hotspot_users),
        )
        .route("/api/routers/{id}/hotspot/active", get(hotspot_active))
        .route(
            "/api/routers/{id}/hotspot/active/{aid}",
            delete(kick_active),
        )
        .route("/api/routers/{id}/hotspot/vouchers", post(create_vouchers))
        .route(
            "/api/routers/{id}/hotspot/users/{uid}",
            post(update_hotspot_user).delete(delete_hotspot_user),
        )
        .route(
            "/api/routers/{id}/hotspot/users/{uid}/reset-counters",
            post(reset_user_counters),
        )
        .route("/api/routers/{id}/hotspot/hosts", get(hotspot_hosts))
        .route("/api/routers/{id}/hotspot/hosts/{hid}", delete(delete_host))
        .route("/api/routers/{id}/ip-pool", get(ip_pools))
        .route(
            "/api/routers/{id}/hotspot/cookies",
            get(hotspot_cookies).delete(delete_all_cookies),
        )
        .route(
            "/api/routers/{id}/hotspot/cookies/{cid}",
            delete(delete_cookie),
        )
        .route("/api/routers/{id}/hotspot/log", get(hotspot_log))
        .route(
            "/api/routers/{id}/hotspot/ip-bindings",
            get(ip_bindings).post(create_ip_binding),
        )
        // Didaftarkan sebelum `/{bid}` supaya `limit-sync` tidak terbaca sebagai id binding.
        .route(
            "/api/routers/{id}/hotspot/ip-bindings/limit-sync",
            get(status_limit_sync).post(pasang_limit_sync),
        )
        .route(
            "/api/routers/{id}/hotspot/ip-bindings/limit-sync/upgrade",
            post(upgrade_limit_sync),
        )
        .route(
            "/api/routers/{id}/hotspot/ip-bindings/{bid}",
            post(update_ip_binding).delete(delete_ip_binding),
        )
        .route(
            "/api/routers/{id}/hotspot/ip-bindings/{bid}/limit",
            get(get_binding_limit)
                .post(set_binding_limit)
                .delete(delete_binding_limit),
        )
        .route("/api/routers/{id}/queues", get(queues_monitor))
        .route(
            "/api/routers/{id}/system/ntp-client",
            get(get_ntp_client).put(update_ntp_client),
        )
        .route(
            "/api/routers/{id}/system/ntp-client/servers",
            post(add_ntp_server),
        )
        .route(
            "/api/routers/{id}/system/ntp-client/servers/{sid}",
            put(update_ntp_server).delete(delete_ntp_server),
        )
        .route(
            "/api/routers/{id}/system/scheduler",
            get(list_scheduler).post(create_scheduler),
        )
        .route(
            "/api/routers/{id}/system/scheduler/{sid}",
            post(update_scheduler).delete(delete_scheduler),
        )
        .route(
            "/api/routers/{id}/system/scripts",
            get(list_scripts).post(create_script),
        )
        .route(
            "/api/routers/{id}/system/scripts/{sid}",
            post(update_script).delete(delete_script),
        )
        // RouterOS tidak punya perintah run untuk scheduler. Hanya script yang bisa dijalankan manual.
        .route(
            "/api/routers/{id}/system/scripts/{sid}/run",
            post(run_script),
        )
        .route(
            "/api/routers/{id}/system/setup-zhaamon",
            get(status_zhaamon).post(setup_zhaamon),
        )
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(move |_: BoxError| async move {
                    AppError::router_timeout(format!(
                        "Permintaan melebihi batas waktu {} detik",
                        request_timeout.as_secs()
                    ))
                }))
                .layer(TimeoutLayer::new(request_timeout)),
        )
        .layer(middleware::from_fn(
            move |mut req: Request, next: Next| async move {
                if !local_request(&req, port) {
                    return StatusCode::FORBIDDEN.into_response();
                }
                insert_deadline(&mut req, request_timeout);
                next.run(req).await
            },
        ))
        .with_state(state)
}
