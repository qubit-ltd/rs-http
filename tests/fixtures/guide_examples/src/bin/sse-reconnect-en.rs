// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_http::HttpClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HttpClient::builder().build()?;
    use futures_util::StreamExt;
    use http::Method;
    use qubit_http::sse::SseReconnectOptions;
    use qubit_retry::BackoffPolicy;
    use qubit_retry::RetryPolicy;

    let request = client.request(Method::GET, "/events").build();
    let mut events = client.execute_sse_with_reconnect(
        request,
        SseReconnectOptions {
            retry: RetryPolicy::builder()
                .max_attempts(6) // initial connect + 5 reconnects
                .backoff(BackoffPolicy::exponential(
                    std::time::Duration::from_secs(1),
                    2.0,
                    std::time::Duration::from_secs(30),
                )?)
                .build()?,
            reconnect_on_eof: true,
            honor_server_retry: true,
            server_retry_max_delay: None,
            apply_jitter_to_server_retry: true,
        },
    );

    while let Some(item) = events.next().await {
        let event = item?;
        println!("{}", event.data);
    }
    Ok(())
}
