//! Klien RouterOS API: koneksi, login, dan transaksi perintah.

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::codec::{decode_len, encode_sentence, parse_attrs};
use super::error::MtError;
use super::record::Record;
use super::stream::{parse_tls_fingerprint, PinnedCertificate, Stream, Timeouts};

pub struct Client {
    pub(super) stream: Stream,
    pub(super) timeouts: Timeouts,
}

impl Client {
    /// Koneksi + login (auth plain RouterOS 6.43+/7.x).
    /// Sidik jari sertifikat diperlukan saat memakai api-ssl (port 8729).
    pub async fn connect(
        host: &str,
        port: u16,
        user: &str,
        password: &str,
        timeout: Duration,
        tls_fingerprint: Option<&str>,
    ) -> Result<Self, MtError> {
        let host = host.to_string();
        let user = user.to_string();
        let password = password.to_string();
        let fingerprint = tls_fingerprint
            .map(parse_tls_fingerprint)
            .transpose()
            .map_err(|message| MtError::Tls(message.into()))?;
        let fut = async move {
            let tcp = TcpStream::connect((host.as_str(), port)).await?;
            // API RouterOS mengirim banyak kalimat kecil. Tanpa TCP_NODELAY,
            // Nagle + delayed ACK menambah puluhan milidetik per transaksi.
            tcp.set_nodelay(true)?;
            let stream = if let Some(fingerprint) = fingerprint {
                let provider = rustls::crypto::ring::default_provider();
                let verifier = PinnedCertificate {
                    fingerprint,
                    algorithms: provider.signature_verification_algorithms,
                };
                let config = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
                    .with_safe_default_protocol_versions()
                    .map_err(|e| MtError::Tls(e.to_string()))?
                    .dangerous()
                    .with_custom_certificate_verifier(Arc::new(verifier))
                    .with_no_client_auth();
                let connector = tokio_rustls::TlsConnector::from(Arc::new(config));
                let server_name = rustls::pki_types::ServerName::try_from(host.clone())
                    .map_err(|_| MtError::Protocol(format!("nama host tidak valid: {host}")))?;
                let tls = connector
                    .connect(server_name, tcp)
                    .await
                    .map_err(|e| MtError::Tls(e.to_string()))?;
                Stream::Tls(Box::new(tls))
            } else {
                Stream::Plain(tcp)
            };
            let mut client = Client {
                stream,
                timeouts: Timeouts::default(),
            };
            client.login(&user, &password).await?;
            Ok::<Client, MtError>(client)
        };
        tokio::time::timeout(timeout, fut)
            .await
            .map_err(|_| MtError::Timeout)?
    }

    /// Ganti batas waktu per operasi (server memakai `ATTEMPT_TIMEOUT` /
    /// `WRITE_TIMEOUT`; test memakai nilai pendek).
    pub fn set_timeouts(&mut self, timeouts: Timeouts) {
        self.timeouts = timeouts;
    }

    async fn login(&mut self, user: &str, password: &str) -> Result<(), MtError> {
        let words = vec![
            "/login".to_string(),
            format!("=name={user}"),
            format!("=password={password}"),
        ];
        let (rows, done) = self.transact(&words).await?;
        if done.contains_key("ret") || rows.iter().any(|r| r.contains_key("ret")) {
            return Err(MtError::Auth(
                "router memakai auth lama pre-6.43 (challenge MD5) \u{2014} belum didukung".into(),
            ));
        }
        Ok(())
    }

    /// Susun kata perintah dari parameter - sama seperti `comm()` ZhaaMon:
    /// `?` jadi query (`?key=val`), `~` jadi pencocokan regex (`~key~val`),
    /// sisanya atribut (`=key=val`) **termasuk** `.id` -> `=.id=*1`.
    ///
    /// Catatan penting: kata tanpa awalan `=` (mis. `.id=*1`) **diabaikan**
    /// RouterOS, sehingga perintah aksi seperti reset-counters/make-static
    /// akan berlaku untuk SEMUA objek. Bentuk lama `.id=*1` itu bug dan
    /// diperbaiki di Langkah 4 (lihat `nyata_perilaku_routeros`).
    fn words_for(cmd: &str, params: &[(&str, &str)]) -> Vec<String> {
        let mut words = vec![cmd.to_string()];
        for (k, v) in params {
            if k.starts_with('?') {
                words.push(format!("{k}={v}"));
            } else if k.starts_with('~') {
                words.push(format!("{k}~{v}"));
            } else {
                words.push(format!("={k}={v}"));
            }
        }
        words
    }

    /// Kirim perintah dengan parameter, kembalikan baris `!re`.
    /// Lihat [`Self::words_for`] untuk aturan penulisan kata.
    /// Memakai batas waktu TULIS (perintah umum/aksi).
    pub async fn comm(
        &mut self,
        cmd: &str,
        params: &[(&str, &str)],
    ) -> Result<Vec<Record>, MtError> {
        let words = Self::words_for(cmd, params);
        let (rows, _done) = self.transact_write(&words).await?;
        Ok(rows)
    }

    /// Sama seperti `comm` tapi pasti operasi BACA (batas waktu baca).
    pub async fn comm_read(
        &mut self,
        cmd: &str,
        params: &[(&str, &str)],
    ) -> Result<Vec<Record>, MtError> {
        let words = Self::words_for(cmd, params);
        let (rows, _done) = self.transact_read(&words).await?;
        Ok(rows)
    }

    /// `transact` dengan batas waktu baca (untuk perintah baca mentah seperti
    /// `/log/print` yang memakai kata query `?topics~hotspot`).
    pub async fn transact_read(
        &mut self,
        words: &[String],
    ) -> Result<(Vec<Record>, Record), MtError> {
        self.transact_timeout(words, self.timeouts.read).await
    }

    /// `transact` dengan batas waktu tulis (add/set/remove dan aksi lain).
    pub async fn transact_write(
        &mut self,
        words: &[String],
    ) -> Result<(Vec<Record>, Record), MtError> {
        self.transact_timeout(words, self.timeouts.write).await
    }

    /// Bungkus `transact` dengan batas waktu: router yang diam (CPU penuh,
    /// kabel/WiFi putus) tidak boleh membuat UI menggantung tanpa ujung.
    async fn transact_timeout(
        &mut self,
        words: &[String],
        timeout: Duration,
    ) -> Result<(Vec<Record>, Record), MtError> {
        tokio::time::timeout(timeout, self.transact(words))
            .await
            .map_err(|_| MtError::Timeout)?
    }

    /// Tambah objek (mis. `/ip/hotspot/user/add`), kembalikan `.id` hasil (`!done` -> `ret`).
    pub async fn add(&mut self, cmd: &str, params: &[(&str, &str)]) -> Result<String, MtError> {
        let mut words = vec![cmd.to_string()];
        for (k, v) in params {
            words.push(format!("={k}={v}"));
        }
        let (_rows, done) = self.transact_write(&words).await?;
        Ok(done.get("ret").unwrap_or_default().to_string())
    }

    /// Set parameter objek berdasar `.id` (mis. `/ip/hotspot/user/profile/set`).
    pub async fn set(
        &mut self,
        cmd: &str,
        id: &str,
        params: &[(&str, &str)],
    ) -> Result<(), MtError> {
        let mut words = vec![cmd.to_string(), format!("=.id={id}")];
        for (k, v) in params {
            words.push(format!("={k}={v}"));
        }
        self.transact_write(&words).await?;
        Ok(())
    }

    /// Hapus objek berdasar `.id` (mis. `/ip/hotspot/user/remove`).
    pub async fn remove(&mut self, cmd: &str, id: &str) -> Result<(), MtError> {
        let words = vec![cmd.to_string(), format!("=.id={id}")];
        self.transact_write(&words).await?;
        Ok(())
    }

    /// Hitung baris tanpa mengambil datanya (`=count-only=`). Ini operasi baca.
    pub async fn count(&mut self, cmd: &str) -> Result<u64, MtError> {
        let words = vec![cmd.to_string(), "=count-only=".to_string()];
        let (_rows, done) = self.transact_read(&words).await?;
        Ok(done.get("ret").and_then(|v| v.parse().ok()).unwrap_or(0))
    }

    /// Low-level: kirim kalimat, baca sampai `!done` - TANPA batas
    /// waktu. Jangan dipakai langsung dari handler: pakai [`Self::transact_read`]
    /// atau [`Self::transact_write`] supaya tidak menggantung.
    /// Kembalikan `(baris !re, atribut !done)`.
    ///
    /// Perhatikan: RouterOS mengirim `!trap` **lalu** `!done` (terverifikasi di
    /// RouterOS 7.24.5). Karena itu pesan trap disimpan dulu lalu aliran dibaca
    /// terus sampai `!done` - kalau tidak, balasan perintah berikutnya di
    /// koneksi yang sama akan tertukar (desync) dan hasil baca jadi salah tanpa
    /// ada tanda apa pun.
    pub(super) async fn transact(
        &mut self,
        words: &[String],
    ) -> Result<(Vec<Record>, Record), MtError> {
        let buf = encode_sentence(words);
        self.stream.write_all(&buf).await?;

        let mut rows = Vec::new();
        let mut trap: Option<String> = None;
        loop {
            let sentence = match self.read_sentence().await {
                Ok(s) => s,
                // Jangan sembunyikan trap yang sudah diketahui hanya karena
                // pembacaan berikutnya gagal (mis. koneksi ditutup).
                Err(e) => return Err(trap.map(MtError::Trap).unwrap_or(e)),
            };
            let Some(first) = sentence.first() else {
                continue;
            };
            match first.as_str() {
                "!re" => {
                    if trap.is_none() {
                        rows.push(parse_attrs(&sentence[1..]));
                    }
                }
                "!done" => {
                    return match trap {
                        Some(msg) => Err(MtError::Trap(msg)),
                        None => Ok((rows, parse_attrs(&sentence[1..]))),
                    };
                }
                "!fatal" => {
                    // `!fatal` menutup koneksi - tidak diikuti `!done`.
                    let attrs = parse_attrs(&sentence[1..]);
                    return Err(MtError::Trap(
                        trap.or_else(|| attrs.get("message").map(str::to_string))
                            .unwrap_or_else(|| "RouterOS !fatal".to_string()),
                    ));
                }
                // Simpan pesan trap pertama; `!done` menyusul (dibaca di atas).
                "!trap" if trap.is_none() => {
                    let attrs = parse_attrs(&sentence[1..]);
                    trap = Some(
                        attrs
                            .get("message")
                            .map(str::to_string)
                            .unwrap_or_else(|| "RouterOS !trap".to_string()),
                    );
                }
                _ => {} // kalimat lain diabaikan
            }
        }
    }

    async fn read_sentence(&mut self) -> Result<Vec<String>, MtError> {
        let mut words = Vec::new();
        loop {
            let w = self.read_word().await?;
            if w.is_empty() {
                // terminator = kata berpanjang 0
                return Ok(words);
            }
            words.push(w);
        }
    }

    async fn read_word(&mut self) -> Result<String, MtError> {
        let mut header = Vec::with_capacity(5);
        let mut byte = [0u8; 1];
        loop {
            self.stream.read_exact(&mut byte).await?;
            header.push(byte[0]);
            if let Some((len, _used)) = decode_len(&header) {
                let mut payload = vec![0u8; len];
                self.stream.read_exact(&mut payload).await?;
                return String::from_utf8(payload)
                    .map_err(|_| MtError::Protocol("kata bukan UTF-8 valid".into()));
            }
        }
    }
}
