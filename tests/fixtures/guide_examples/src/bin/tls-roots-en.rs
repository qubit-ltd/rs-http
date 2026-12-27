// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut options = qubit_http::HttpClientOptions::new();
    let certificate_der = std::fs::read("service-ca.der")?;
    options
        .extra_root_certificates_der
        .push(bytes::Bytes::from(certificate_der));
    let client = qubit_http::HttpClient::builder().options(options).build()?;
    let _ = client;
    Ok(())
}
