// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use http::Method;
use qubit_http::HttpClient;
use qubit_http::HttpClientOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_url = std::env::var("HTTP_EXAMPLE_BASE_URL")?;
    let mut options = HttpClientOptions::new();
    options.set_base_url(&base_url)?;
    options.add_header("x-client-id", "demo")?;
    let client = HttpClient::builder().options(options).build()?;
    let request = client
        .request(Method::GET, "/anything")
        .query_param("from", "local-quick-start")
        .build();
    let mut response = client.execute(request).await?;
    println!("status = {}", response.status());
    println!("text = {}", response.text().await?);
    Ok(())
}
