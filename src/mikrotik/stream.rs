//! Stream koneksi RouterOS: polos (8728) atau TLS (api-ssl, 8729).

use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

/// Batas waktu satu perintah BACA ke router.
///
/// Router kelas kecil (mis. hAP lite RB941) dengan CPU 100% kadang menjawab
/// lebih dari 10 detik - dulu itu membuat aplikasi langsung bilang "timeout".
pub const READ_TIMEOUT: Duration = Duration::from_secs(20);

/// Batas waktu satu perintah TULIS ke router (add/set/remove).
///
/// Dulu operasi tulis **tidak** punya batas waktu sama sekali: kalau router
/// diam, permintaan dari WebView menggantung tanpa ujung (di Android berujung
/// ANR). Nilainya sama dengan `READ_TIMEOUT` karena router yang sama juga
/// lambat saat menyimpan.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(20);

/// Batas waktu per operasi yang dipakai satu koneksi.
///
/// Dipisah dari `const` supaya server bisa menggantinya (dari pengaturan)
/// dan supaya test bisa memakai nilai pendek.
#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    pub read: Duration,
    pub write: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Timeouts {
            read: READ_TIMEOUT,
            write: WRITE_TIMEOUT,
        }
    }
}

/// Stream koneksi: polos (8728) atau TLS (api-ssl, 8729).
/// Sertifikat RouterOS umumnya self-signed -> verifikasi sengaja di-skip
/// (pemakaian lokal management, bukan transaksi publik).
pub enum Stream {
    Plain(TcpStream),
    /// Dialokasikan terpisah: `TlsStream` jauh lebih besar dari `TcpStream`
    /// (clippy::large_enum_variant), sehingga `Stream` tetap ringan.
    Tls(Box<tokio_rustls::client::TlsStream<TcpStream>>),
}

impl AsyncRead for Stream {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        match &mut *self {
            Stream::Plain(s) => std::pin::Pin::new(s).poll_read(cx, buf),
            Stream::Tls(s) => std::pin::Pin::new(s.as_mut()).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        match &mut *self {
            Stream::Plain(s) => std::pin::Pin::new(s).poll_write(cx, buf),
            Stream::Tls(s) => std::pin::Pin::new(s.as_mut()).poll_write(cx, buf),
        }
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        match &mut *self {
            Stream::Plain(s) => std::pin::Pin::new(s).poll_flush(cx),
            Stream::Tls(s) => std::pin::Pin::new(s.as_mut()).poll_flush(cx),
        }
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        match &mut *self {
            Stream::Plain(s) => std::pin::Pin::new(s).poll_shutdown(cx),
            Stream::Tls(s) => std::pin::Pin::new(s.as_mut()).poll_shutdown(cx),
        }
    }
}

pub(crate) fn parse_tls_fingerprint(value: &str) -> Result<[u8; 32], &'static str> {
    let hex = value.trim().replace(':', "");
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Isi sidik jari SHA-256 sertifikat api-ssl (64 digit heksadesimal).");
    }
    let mut fingerprint = [0; 32];
    for (index, byte) in fingerprint.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16)
            .expect("sidik jari sudah divalidasi");
    }
    Ok(fingerprint)
}

#[derive(Debug)]
pub(super) struct PinnedCertificate {
    pub(super) fingerprint: [u8; 32],
    pub(super) algorithms: rustls::crypto::WebPkiSupportedAlgorithms,
}

impl rustls::client::danger::ServerCertVerifier for PinnedCertificate {
    fn verify_server_cert(
        &self,
        certificate: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        let digest = ring::digest::digest(&ring::digest::SHA256, certificate.as_ref());
        if digest.as_ref() != self.fingerprint {
            return Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            ));
        }
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &rustls::pki_types::CertificateDer<'_>,
        signature: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, certificate, signature, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &rustls::pki_types::CertificateDer<'_>,
        signature: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, certificate, signature, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}
