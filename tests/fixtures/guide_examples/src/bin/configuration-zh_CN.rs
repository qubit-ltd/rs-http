// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::Duration;

    use qubit_config::Config;
    use qubit_http::HttpClient;

    let mut config = Config::new();
    config.set("http.base_url", "https://api.example.com".to_string())?;
    config.set("http.timeouts.connect_timeout", Duration::from_secs(3))?;
    config.set("http.retry.enabled", true)?;
    config.set("http.retry.delay_strategy", "FIXED".to_string())?;
    config.set("http.retry.fixed_delay", Duration::from_millis(250))?;

    let client = HttpClient::from_config(&config.section("http")?)?;
    let _ = client;
    Ok(())
}
