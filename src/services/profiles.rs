use crate::{
    error::{AppError, AppResult},
    mikrotik::Record,
    services::{routers::detect_router_family, RouterOps},
    state::AppState,
    store,
};

use crate::handlers::profiles::ProfileReq;

const TEMPLATE_HEADER: &str = "# ZhaaMon profile v1 ";
const EXPIRY_PREFIX: &str = r#":do { :local now [:timestamp]; :local u [/ip hotspot user find where name=$user]; :if ([:len $u] > 0) do={ :if ([:len [/ip hotspot user get $u comment]] = 0) do={ /ip hotspot user set $u comment=("ZHAAEXP=" . [:tostr ($now + "#;
pub(crate) const LEGACY_EXPIRY_PREFIX: &str = r#":do { :local now [:timestamp]; :local u [/ip hotspot user find where name=$user]; :if ([:len $u] > 0) do={ :if ([/ip hotspot user get $u comment] = "") do={ /ip hotspot user set $u comment=("ZHAAEXP=" . [:tostr ($now + "#;
pub(crate) const CLOCK_V6: &str = crate::routeros::CLOCK_V6;

/// Potongan pengganti `:local now [:timestamp]` untuk RouterOS 6.
fn clock_v6_line() -> String {
    static LINE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    LINE.get_or_init(|| {
        // One managed line so profile edits can preserve custom on-login code verbatim.
        let clock = CLOCK_V6.lines().collect::<Vec<_>>().join(" ");
        format!(":local zClock do={{ {clock} }}; :local now [$zClock]")
    })
    .clone()
}

pub(crate) fn expiry_prefix_v6() -> &'static str {
    static PREFIX: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PREFIX.get_or_init(|| EXPIRY_PREFIX.replace(":local now [:timestamp]", &clock_v6_line()))
}

pub(crate) const EXPIRY_SUFFIX: &str =
    r#")]) } } } on-error={ :log warning "ZhaaMon on-login gagal untuk $user" }"#;

/// Adaptasi skrip `on-login` kanonik (gaya ROS7) ke keluarga target.
/// Demo menyimpan satu salinan kanonik, jadi tampilan ROS6 perlu versi jam
/// yang tidak memakai `:timestamp`. Penggantian dilakukan pada potongan jam,
/// bukan seluruh prefix, supaya skrip demo yang lebih ringkas ikut teradaptasi.
pub(crate) fn adapt_on_login(source: &str, family: &str) -> String {
    if family == "ros6" {
        source.replace(":local now [:timestamp]", &clock_v6_line())
    } else {
        source.replace(&clock_v6_line(), ":local now [:timestamp]")
    }
}

pub(crate) fn split_on_login(source: &str) -> AppResult<(Option<store::ProfileMeta>, &str)> {
    let (first, rest) = source.split_once('\n').unwrap_or((source, ""));
    let Some(json) = first.strip_prefix(TEMPLATE_HEADER) else {
        return Ok((None, source));
    };
    let meta = serde_json::from_str(json)
        .map_err(|_| AppError::validation("Template voucher di on-login MikroTik rusak"))?;
    Ok((Some(meta), rest))
}

pub(crate) fn has_expiry_script(source: &str) -> bool {
    source
        .lines()
        .map(str::trim_start)
        .any(|line| !line.starts_with('#') && line.contains("ZHAAEXP="))
}

pub(crate) fn expiry_from_script(line: &str) -> Option<&str> {
    let line = line.trim();
    let duration = line
        .strip_prefix(EXPIRY_PREFIX)
        .or_else(|| line.strip_prefix(LEGACY_EXPIRY_PREFIX))
        .or_else(|| line.strip_prefix(expiry_prefix_v6()))?
        .strip_suffix(EXPIRY_SUFFIX)?;
    duration_seconds(duration)?;
    Some(duration)
}

pub(crate) fn template_for_row(
    state: &AppState,
    router_id: &str,
    row: &Record,
    legacy: &mut Option<std::collections::HashMap<String, store::ProfileMeta>>,
) -> AppResult<(store::ProfileMeta, bool)> {
    let (stored, script) = split_on_login(row.get_or("on-login", ""))?;
    let script_expiry = script.lines().find_map(expiry_from_script);
    if let Some(mut stored) = stored {
        if let Some(duration) = script_expiry {
            if stored.expiry.as_deref().and_then(duration_seconds) != duration_seconds(duration) {
                stored.expiry = Some(duration.into());
            }
        } else if !has_expiry_script(script) {
            stored.expiry = None;
        }
        return Ok((stored, false));
    }
    if legacy.is_none() {
        *legacy = Some(state.store.load_profile_meta(router_id)?);
    }
    let fallback = legacy
        .as_ref()
        .and_then(|meta| meta.get(row.get_or("name", "")));
    let mut template = fallback.cloned().unwrap_or_default();
    if let Some(duration) = script_expiry {
        template.expiry = Some(duration.into());
    }
    Ok((template, fallback.is_none()))
}

fn duration_seconds(mut value: &str) -> Option<u64> {
    if let Ok(bare) = value.parse::<u64>() {
        return Some(bare);
    }
    let mut seconds = 0u64;
    for (unit, scale) in [
        ('w', 604800),
        ('d', 86400),
        ('h', 3600),
        ('m', 60),
        ('s', 1),
    ] {
        if let Some((number, rest)) = value.split_once(unit) {
            seconds = seconds.checked_add(number.parse::<u64>().ok()?.checked_mul(scale)?)?;
            value = rest;
        }
    }
    if value.is_empty() {
        return Some(seconds);
    }
    let (hours, rest) = value.split_once(':')?;
    let (minutes, tail) = rest.split_once(':')?;
    let minutes = minutes.parse::<u64>().ok()?;
    let tail = tail.parse::<u64>().ok()?;
    if minutes >= 60 || tail >= 60 {
        return None;
    }
    seconds
        .checked_add(hours.parse::<u64>().ok()?.checked_mul(3600)?)?
        .checked_add(minutes * 60 + tail)
}

pub(crate) fn on_login_with_template(
    req: &ProfileReq,
    mut template: store::ProfileMeta,
    source: &str,
) -> AppResult<(String, store::ProfileMeta)> {
    let old_expiry = template.expiry.clone();
    for (stored, input) in [
        (&mut template.validity, req.validity.trim()),
        (&mut template.expiry, req.expiry.trim()),
        (&mut template.comment, req.comment.trim()),
    ] {
        if req.replace_template || !input.is_empty() {
            *stored = (!input.is_empty()).then(|| input.to_string());
        }
    }
    if req.replace_template {
        template.limit_bytes_total = req.limit_bytes_total;
        template.limit_bytes_down = req.limit_bytes_down;
        template.limit_bytes_up = req.limit_bytes_up;
    } else {
        template.limit_bytes_total = req.limit_bytes_total.or(template.limit_bytes_total);
        template.limit_bytes_down = req.limit_bytes_down.or(template.limit_bytes_down);
        template.limit_bytes_up = req.limit_bytes_up.or(template.limit_bytes_up);
    }
    template.expired_mode = req.expired_mode.clone().or(template.expired_mode);

    let (_, script) = split_on_login(req.on_login.as_deref().unwrap_or(source))?;
    let mut script = script.to_string();
    if req.on_login.is_none() && (req.replace_template || !req.expiry.trim().is_empty()) {
        let seconds = |name: &str, value: Option<&str>| {
            value
                .map(|value| {
                    duration_seconds(value).ok_or_else(|| {
                        AppError::validation(format!(
                            "Format {name} tidak valid (contoh 6h, 1d, 02:00:00)"
                        ))
                    })
                })
                .transpose()
        };
        let uptime = seconds("limit uptime", template.validity.as_deref())?;
        let expiry = seconds("masa berlaku", template.expiry.as_deref())?;
        if matches!((uptime, expiry), (Some(up), Some(exp)) if exp < up) || expiry == Some(0) {
            return Err(AppError::validation(
                "Masa berlaku harus lebih dari nol dan minimal sama dengan limit uptime",
            ));
        }
        script = script
            .split_inclusive('\n')
            .filter(|line| expiry_from_script(line).is_none())
            .collect();
        if has_expiry_script(&script) {
            if template.expiry != old_expiry {
                return Err(AppError::validation(
                    "Ubah masa berlaku pada skrip on-login khusus yang mengatur ZHAAEXP",
                ));
            }
        } else if let Some(expiry) = expiry {
            if !script.is_empty() && !script.ends_with('\n') {
                script.push('\n');
            }
            script.push_str(&format!("{EXPIRY_PREFIX}{expiry}s{EXPIRY_SUFFIX}"));
        }
    }
    let json = serde_json::to_string(&template)?;
    Ok((format!("{TEMPLATE_HEADER}{json}\n{script}"), template))
}

pub(crate) async fn adapt_generated_expiry(
    client: &mut impl RouterOps,
    script: String,
) -> AppResult<String> {
    if !script
        .lines()
        .any(|line| expiry_from_script(line).is_some())
    {
        return Ok(script);
    }
    let family = detect_router_family(client).await?;
    let prefix = if family == "ros6" {
        expiry_prefix_v6()
    } else {
        EXPIRY_PREFIX
    };
    let mut result = String::new();
    for line in script.split_inclusive('\n') {
        if let Some(duration) = expiry_from_script(line) {
            result.push_str(prefix);
            result.push_str(duration);
            result.push_str(EXPIRY_SUFFIX);
            if line.ends_with('\n') {
                result.push('\n');
            }
        } else {
            result.push_str(line);
        }
    }
    Ok(result)
}
