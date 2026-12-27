use crate::{
    domain::ics::{self, ExternalEvent},
    error::AppError,
    state::AppState,
};
use chrono::{Duration, NaiveTime, Utc};
use reqwest::{
    dns::{Addrs, Name, Resolve, Resolving},
    redirect, Client, Url,
};
use sqlx::Row;
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::{Arc, OnceLock},
};
use uuid::Uuid;

const MAX_BYTES: usize = 5 * 1024 * 1024;

/// Users choose the URL, so hosts resolving to internal addresses must never be contacted.
struct PublicOnly;
impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addresses: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|address| is_public(address.ip()))
                .collect();
            if addresses.is_empty() {
                return Err("host has no public address".into());
            }
            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => ip
            .to_ipv4_mapped()
            .map_or_else(|| is_public_v6(ip), is_public_v4),
    }
}
fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || a == 0
        || a >= 224
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (18..20).contains(&b)))
}
fn is_public_v6(ip: Ipv6Addr) -> bool {
    let [a, b, ..] = ip.segments();
    // Only global unicast, without Teredo, documentation and 6to4 ranges that can embed other hosts.
    (0x2000..0x4000).contains(&a) && !(a == 0x2001 && (b == 0 || b == 0xdb8)) && a != 0x2002
}

/// IP literals skip DNS resolution, so they are refused here instead.
fn is_allowed(url: &Url) -> bool {
    url.scheme() == "https" && url.domain().is_some()
}

fn client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .dns_resolver(Arc::new(PublicOnly))
            .no_proxy()
            .timeout(std::time::Duration::from_secs(15))
            .redirect(redirect::Policy::custom(|attempt| {
                if attempt.previous().len() > 5 || !is_allowed(attempt.url()) {
                    attempt.stop()
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .expect("static HTTP client configuration is valid")
    })
}

pub fn parse_url(value: &str) -> Result<Url, AppError> {
    let value = value.trim();
    let https = value
        .strip_prefix("webcal://")
        .map(|rest| format!("https://{rest}"));
    Url::parse(https.as_deref().unwrap_or(value))
        .ok()
        .filter(|url| is_allowed(url) && url.as_str().len() <= 2000)
        .ok_or(AppError::BadRequest(
            "Liên kết lịch phải bắt đầu bằng https:// hoặc webcal://",
        ))
}

pub async fn fetch_events(url: Url) -> Result<Vec<ExternalEvent>, AppError> {
    const UNREACHABLE: AppError =
        AppError::BadRequest("Không tải được lịch từ liên kết này. Hãy kiểm tra lại địa chỉ");
    let mut response = client().get(url).send().await.map_err(|_| UNREACHABLE)?;
    if !response.status().is_success() {
        return Err(UNREACHABLE);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| UNREACHABLE)? {
        body.extend_from_slice(&chunk);
        if body.len() > MAX_BYTES {
            return Err(AppError::BadRequest("Lịch quá lớn, tối đa 5 MB"));
        }
    }
    let today = (Utc::now() + Duration::hours(7)).date_naive();
    tokio::task::spawn_blocking(move || {
        ics::parse_events(
            &String::from_utf8_lossy(&body),
            today - Duration::days(60),
            today + Duration::days(366),
        )
    })
    .await
    .map_err(|_| AppError::Internal)?
    .ok_or(AppError::BadRequest(
        "Liên kết này không phải lịch iCal. Hãy dùng địa chỉ kết thúc bằng .ics",
    ))
}

/// Replaces the stored events of a feed. Does nothing if the feed was removed meanwhile.
pub async fn store_events(
    state: &AppState,
    feed: Uuid,
    events: &[ExternalEvent],
) -> Result<(), AppError> {
    let time = |value: NaiveTime| value.format("%H:%M").to_string();
    let mut tx = state.db.begin().await?;
    let found =
        sqlx::query("UPDATE calendar_feeds SET last_synced_at=NOW(),last_error=NULL WHERE id=$1")
            .bind(feed)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    if found == 0 {
        return Ok(());
    }
    sqlx::query("DELETE FROM external_events WHERE feed_id=$1")
        .bind(feed)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO external_events(user_id,feed_id,title,location,date,end_date,start_time,end_time) SELECT f.user_id,f.id,e.* FROM calendar_feeds f CROSS JOIN UNNEST($2::text[],$3::text[],$4::text[],$5::text[],$6::text[],$7::text[]) AS e WHERE f.id=$1")
        .bind(feed)
        .bind(events.iter().map(|e| e.title.clone()).collect::<Vec<_>>())
        .bind(events.iter().map(|e| e.location.clone()).collect::<Vec<_>>())
        .bind(events.iter().map(|e| e.date.to_string()).collect::<Vec<_>>())
        .bind(events.iter().map(|e| e.end_date.to_string()).collect::<Vec<_>>())
        .bind(events.iter().map(|e| e.times.map(|(start, _)| time(start))).collect::<Vec<_>>())
        .bind(events.iter().map(|e| e.times.map(|(_, end)| time(end))).collect::<Vec<_>>())
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

/// Refreshes one feed. A failed refresh keeps the previous events and records the reason.
pub async fn sync_feed(state: &AppState, feed: Uuid, url: &str) -> Result<(), AppError> {
    let result = match parse_url(url) {
        Ok(url) => fetch_events(url).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(events) => store_events(state, feed, &events).await,
        Err(error) => {
            sqlx::query("UPDATE calendar_feeds SET last_error=$2 WHERE id=$1")
                .bind(feed)
                .bind(error.to_string())
                .execute(&state.db)
                .await?;
            Err(error)
        }
    }
}

/// shortcut: feeds sync one by one in a single process, use a job queue when running several backends.
pub async fn run_periodic_sync(state: AppState) {
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(30 * 60));
    loop {
        timer.tick().await;
        let feeds = match sqlx::query("SELECT id,url FROM calendar_feeds")
            .fetch_all(&state.db)
            .await
        {
            Ok(feeds) => feeds,
            Err(error) => {
                tracing::warn!(%error, "Could not list calendar feeds");
                continue;
            }
        };
        for feed in feeds {
            let (id, url): (Uuid, String) = (feed.get("id"), feed.get("url"));
            if let Err(error) = sync_feed(&state, id, &url).await {
                tracing::warn!(feed = %id, %error, "Calendar feed sync failed");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_public_addresses_are_contacted() {
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "172.17.0.2",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "::ffff:127.0.0.1",
            "fd00::1",
            "fe80::1",
            "2002:7f00:1::",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        assert!(is_public("142.250.1.1".parse().unwrap()));
        assert!(is_public("2404:6800:4005::1".parse().unwrap()));
    }
    #[test]
    fn feed_urls_need_https_and_a_host_name() {
        assert_eq!(
            parse_url("webcal://example.com/a.ics").unwrap().as_str(),
            "https://example.com/a.ics"
        );
        for url in [
            "http://example.com/a.ics",
            "https://127.0.0.1/a.ics",
            "https://2130706433/a.ics",
            "https://[::1]/a.ics",
            "file:///etc/passwd",
        ] {
            assert!(parse_url(url).is_err(), "{url}");
        }
    }
}
