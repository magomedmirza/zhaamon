//! Pengaman request lokal dan penanaman tenggat kerja.

use std::net::IpAddr;
use std::time::Duration;

use axum::extract::Request;
use axum::http::{header, uri::Authority};
use tokio::time::sleep;

use crate::config::RequestDeadline;

/// Batasi Host dan Origin agar situs eksternal tidak bisa mengirim perintah
/// ke server lokal.
pub fn local_request(req: &Request, port: u16) -> bool {
    let Some(host) = req
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Ok(authority) = host.parse::<Authority>() else {
        return false;
    };
    if req
        .uri()
        .authority()
        .is_some_and(|value| !value.as_str().eq_ignore_ascii_case(host))
        || authority.port_u16().unwrap_or(80) != port
    {
        return false;
    }
    let name = authority.host();
    if !name.eq_ignore_ascii_case("localhost")
        && !name
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
    {
        return false;
    }
    req.headers().get(header::ORIGIN).is_none_or(|origin| {
        origin
            .to_str()
            .is_ok_and(|origin| origin.eq_ignore_ascii_case(&format!("http://{host}")))
    })
}

/// Sisakan waktu untuk mengirim hasil parsial sebelum timeout HTTP.
pub fn insert_deadline(req: &mut Request, request_timeout: Duration) {
    let work_time = request_timeout.saturating_sub(Duration::from_millis(50));
    req.extensions_mut()
        .insert(RequestDeadline(sleep(work_time).deadline()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    #[test]
    fn host_dan_origin_harus_lokal() {
        for host in ["localhost:8788", "127.0.0.1:8788", "[::1]:8788"] {
            let req = Request::builder()
                .header(header::HOST, host)
                .header(header::ORIGIN, format!("http://{host}"))
                .body(Body::empty())
                .unwrap();
            assert!(local_request(&req, 8788));
        }
        for (host, origin) in [
            ("contoh.test:8788", "http://contoh.test:8788"),
            ("localhost:8788", "http://contoh.test:8788"),
            ("localhost:8788", "http://localhost:8080"),
            ("localhost:8788", "null"),
        ] {
            let req = Request::builder()
                .header(header::HOST, host)
                .header(header::ORIGIN, origin)
                .body(Body::empty())
                .unwrap();
            assert!(!local_request(&req, 8788));
        }
    }

    #[tokio::test]
    async fn tenggat_kerja_ditanam_di_request() {
        let mut req = Request::builder()
            .header(header::HOST, "localhost:8788")
            .body(Body::empty())
            .unwrap();
        assert!(req.extensions().get::<RequestDeadline>().is_none());
        insert_deadline(&mut req, Duration::from_secs(5));
        assert!(req.extensions().get::<RequestDeadline>().is_some());
    }
}
