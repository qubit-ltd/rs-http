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
    let mut client = HttpClient::builder().build()?;
    use http::HeaderMap;
    use http::HeaderName;
    use http::HeaderValue;
    use qubit_http::AsyncHttpHeaderInjector;
    use qubit_http::HttpHeaderInjector;

    client.add_header("x-client", "default")?;

    client.add_header_injector(HttpHeaderInjector::new(|headers: &mut HeaderMap| {
        headers.insert(
            HeaderName::from_static("x-sync-token"),
            HeaderValue::from_static("sync-value"),
        );
        Ok(())
    }));

    client.add_async_header_injector(AsyncHttpHeaderInjector::new(|headers| {
        Box::pin(async move {
            headers.insert(
                HeaderName::from_static("x-async-token"),
                HeaderValue::from_static("async-value"),
            );
            Ok(())
        })
    }));

    let upload = client
        .request(http::Method::POST, "https://api.example.com/upload")
        .try_streaming_body(|| {
            Box::pin(async move {
                // 在这里打开或准备上传；`?`
                // 会将准备错误直接返回给本次请求尝试。
                Ok(Box::pin(futures_util::stream::iter(vec![Ok(bytes::Bytes::from_static(
                    b"chunk",
                ))])) as qubit_http::HttpRequestBodyByteStream)
            })
        })
        .build();
    let _ = upload;
    Ok(())
}
