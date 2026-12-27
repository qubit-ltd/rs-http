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

fn check_url_join_paths() -> Result<(), Box<dyn std::error::Error>> {
    for (base, path, expected) in [
        (
            "https://api.example.com/v1/",
            "events",
            "https://api.example.com/v1/events",
        ),
        (
            "https://api.example.com/v1/",
            "/events",
            "https://api.example.com/events",
        ),
        ("https://api.example.com/v1", "events", "https://api.example.com/events"),
        (
            "https://api.example.com/v1",
            "/events",
            "https://api.example.com/events",
        ),
    ] {
        let mut options = HttpClientOptions::default();
        options.set_base_url(base)?;
        let client = HttpClient::builder().options(options).build()?;
        assert_eq!(
            client.request(Method::GET, path).build().resolved_url()?.as_str(),
            expected
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    check_url_join_paths()
}

#[test]
fn test_url_join_paths() {
    check_url_join_paths().expect("URL join scenarios should resolve");
}
