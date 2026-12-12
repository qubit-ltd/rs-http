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

async fn refresh_access_token() -> HttpResult<String> {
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
