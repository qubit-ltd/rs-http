// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use http::Method;
    use qubit_http::HttpClient;
    use qubit_http::HttpClientOptions;
    use qubit_http::HttpLogger;
    use qubit_redact::RedactionPolicy;
    use qubit_redact::Sensitivity;
    use serde_json::json;

    let mut options = HttpClientOptions::new();
    options.logging.enabled = true;
    options.logging.log_request_header = true;
    options.logging.log_request_body = true;
    options.logging.log_response_body = true;
    let builder = RedactionPolicy::default().to_builder().http(|http| {
        let _ = http.header().raise("x-api-key", Sensitivity::High);
        let _ = http.query().raise("access_token", Sensitivity::High);
        let _ = http.body().raise("password", Sensitivity::Secret);
    })?;
    options.log_redaction_policy = builder.build()?;

    let client = HttpClient::builder().options(options).build()?;
    let request = client
        .request(Method::POST, "https://api.example.com/login")
        .query_param("access_token", "secret-token")
        .header("x-api-key", "secret-key")?
        .json_body(&json!({
            "username": "alice",
            "password": "secret-password",
        }))?
        .build();

    let mut response = client.execute(request).await?;
    let _ = response.bytes().await?;
    let logger = HttpLogger::new(client.options());
    logger.log_response(&mut response).await?;
    Ok(())
}
