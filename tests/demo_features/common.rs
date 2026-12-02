use axum::{
    body::{to_bytes, Body},
    http::{Method, Request, StatusCode},
    Router,
};
use serde_json::Value;
use tower::ServiceExt;

pub struct Ctx<'a> {
    pub id: &'a str,
    pub family: &'a str,
    pub major: &'a str,
}

pub async fn call(
    app: &Router,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "localhost:8788")
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |v| Body::from(v.to_string())))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

pub async fn ok(app: &Router, method: Method, path: &str, body: Option<Value>) -> Value {
    let (status, value) = call(app, method, path, body).await;
    assert!(status.is_success(), "{path}: {status} {value}");
    value
}

pub fn id_of(value: &Value) -> &str {
    value["id"]
        .as_str()
        .unwrap_or_else(|| panic!("id tidak ada: {value}"))
}

pub fn item<'a>(list: &'a Value, name: &str) -> &'a Value {
    list.as_array()
        .and_then(|rows| rows.iter().find(|row| row["name"] == name))
        .unwrap_or_else(|| panic!("{name} tidak ada di {list}"))
}

pub async fn hapus_pertama(app: &Router, ctx: &Ctx<'_>, list_path: &str) {
    let list = ok(
        app,
        Method::GET,
        &format!("/api/routers/{}/{}", ctx.id, list_path),
        None,
    )
    .await;
    if let Some(pertama) = list.as_array().and_then(|rows| rows.first()) {
        let item_id = pertama["id"].as_str().unwrap_or_default().to_string();
        if !item_id.is_empty() {
            ok(
                app,
                Method::DELETE,
                &format!("/api/routers/{}/{}/{}", ctx.id, list_path, item_id),
                None,
            )
            .await;
        }
    }
}
