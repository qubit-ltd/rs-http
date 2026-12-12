// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

use http::header::AUTHORIZATION;
use http::header::HeaderValue;
use qubit_http::AsyncHttpHeaderInjector;
use qubit_http::HttpClient;
use qubit_http::HttpError;
use qubit_http::HttpResult;
use tokio::sync::Mutex;
use tokio::sync::RwLock;

struct CachedToken {
    value: String,
    expires_at: Instant,
}

struct TokenProvider {
    cached: RwLock<Option<CachedToken>>,
    refresh_lock: Mutex<()>,
}

impl TokenProvider {
    fn new() -> Self {
        Self {
            cached: RwLock::new(None),
            refresh_lock: Mutex::new(()),
        }
    }

    async fn bearer_token(&self) -> HttpResult<String> {
        {
            let cached = self.cached.read().await;
            if let Some(token) = cached.as_ref() {
                if token.expires_at > Instant::now() + Duration::from_secs(30) {
                    return Ok(token.value.clone());
                }
            }
        }
        let _refresh_guard = self.refresh_lock.lock().await;
        {
            let cached = self.cached.read().await;
            if let Some(token) = cached.as_ref() {
                if token.expires_at > Instant::now() + Duration::from_secs(30) {
                    return Ok(token.value.clone());
                }
            }
        }
        let value = refresh_access_token().await?;
        let expires_at = Instant::now() + Duration::from_secs(3600);
        *self.cached.write().await = Some(CachedToken {
            value: value.clone(),
            expires_at,
        });
        Ok(value)
    }
}

#[allow(dead_code)]
async fn example_refresh_access_token() -> HttpResult<String> {
    // Call your auth service, read secure storage, or run any other async refresh
    // flow.
    Ok("fresh-token".to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = HttpClient::builder().build()?;
    let provider = Arc::new(TokenProvider::new());
    client.add_async_header_injector(AsyncHttpHeaderInjector::new(move |headers| {
        let provider = Arc::clone(&provider);
        Box::pin(async move {
            let token = provider.bearer_token().await?;
            let value = HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|error| HttpError::other(format!("invalid authorization header: {error}")))?;
            headers.insert(AUTHORIZATION, value);
            Ok(())
        })
    }));
    Ok(())
}

#[cfg(test)]
use std::future::Future;
#[cfg(test)]
use std::pin::pin;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
#[cfg(test)]
use std::task::Poll;

use tokio::sync::Semaphore;

static CALLS: AtomicUsize = AtomicUsize::new(0);
static BLOCK: AtomicBool = AtomicBool::new(false);
static FAIL_NEXT: AtomicBool = AtomicBool::new(false);
static STARTED: Semaphore = Semaphore::const_new(0);
static RELEASE: Semaphore = Semaphore::const_new(0);
static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn refresh_access_token() -> HttpResult<String> {
    CALLS.fetch_add(1, Ordering::SeqCst);
    STARTED.add_permits(1);
    if BLOCK.load(Ordering::SeqCst) {
        RELEASE.acquire().await.unwrap().forget();
    }
    if FAIL_NEXT.swap(false, Ordering::SeqCst) {
        return Err(HttpError::other("controlled refresh failure"));
    }
    Ok("test-token".to_owned())
}

#[cfg(test)]
fn reset() {
    let _ = example_refresh_access_token;
    CALLS.store(0, Ordering::SeqCst);
    BLOCK.store(false, Ordering::SeqCst);
    FAIL_NEXT.store(false, Ordering::SeqCst);
    while let Ok(permit) = STARTED.try_acquire() {
        permit.forget();
    }
    while let Ok(permit) = RELEASE.try_acquire() {
        permit.forget();
    }
}

#[tokio::test]
async fn test_concurrent_cold_cache_requests_share_one_refresh() {
    let _test_guard = TEST_LOCK.lock().await;
    reset();
    BLOCK.store(true, Ordering::SeqCst);
    let provider = std::sync::Arc::new(TokenProvider::new());
    let first_provider = std::sync::Arc::clone(&provider);
    let first = tokio::spawn(async move { first_provider.bearer_token().await });
    STARTED.acquire().await.unwrap().forget();

    let second = provider.bearer_token();
    let mut second = pin!(second);
    futures_util::future::poll_fn(|cx| {
        let _ = Future::poll(second.as_mut(), cx);
        Poll::Ready(())
    })
    .await;
    RELEASE.add_permits(2);

    assert_eq!(first.await.unwrap().unwrap(), "test-token");
    assert_eq!(second.await.unwrap(), "test-token");
    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_fresh_cache_does_not_refresh() {
    let _test_guard = TEST_LOCK.lock().await;
    reset();
    let provider = TokenProvider::new();
    *provider.cached.write().await = Some(CachedToken {
        value: "cached".to_owned(),
        expires_at: Instant::now() + Duration::from_secs(60),
    });
    assert_eq!(provider.bearer_token().await.unwrap(), "cached");
    assert_eq!(CALLS.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn test_expired_cache_refreshes_once() {
    let _test_guard = TEST_LOCK.lock().await;
    reset();
    let provider = TokenProvider::new();
    *provider.cached.write().await = Some(CachedToken {
        value: "expired".to_owned(),
        expires_at: Instant::now() - Duration::from_secs(1),
    });
    assert_eq!(provider.bearer_token().await.unwrap(), "test-token");
    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_failed_refresh_is_not_cached_and_a_later_call_recovers() {
    let _test_guard = TEST_LOCK.lock().await;
    reset();
    FAIL_NEXT.store(true, Ordering::SeqCst);
    let provider = TokenProvider::new();
    assert!(provider.bearer_token().await.is_err());
    assert!(provider.cached.read().await.is_none());
    assert_eq!(provider.bearer_token().await.unwrap(), "test-token");
    assert_eq!(CALLS.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn test_cancelled_refresh_releases_refresh_lock() {
    let _test_guard = TEST_LOCK.lock().await;
    reset();
    BLOCK.store(true, Ordering::SeqCst);
    let provider = std::sync::Arc::new(TokenProvider::new());
    let pending_provider = std::sync::Arc::clone(&provider);
    let pending = tokio::spawn(async move { pending_provider.bearer_token().await });
    STARTED.acquire().await.unwrap().forget();
    pending.abort();
    assert!(pending.await.unwrap_err().is_cancelled());

    BLOCK.store(false, Ordering::SeqCst);
    assert_eq!(provider.bearer_token().await.unwrap(), "test-token");
    assert_eq!(CALLS.load(Ordering::SeqCst), 2);
}
