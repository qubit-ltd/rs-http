#!/usr/bin/env python3
"""Generate checked-in Cargo targets from the user-guide Rust examples."""

from __future__ import annotations

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
GUIDES = {
    "en": ROOT / "doc/user_guide.en.md",
    "zh_CN": ROOT / "doc/user_guide.zh_CN.md",
}
QUICK_STARTS = {
    "quick-start-en": ROOT / "doc/user_guide.en.md",
    "quick-start-zh_CN": ROOT / "doc/user_guide.zh_CN.md",
}
SCENARIOS = (
    "configuration",
    "async-upload",
    "redaction",
    "sse-reconnect",
    "token-refresh",
    "tls-roots",
    "url-join",
)
FENCE = re.compile(r"```rust\s*\n(.*?)\n```", re.DOTALL)
TOKEN_REFRESH_DECLARATION = "async fn refresh_access_token() -> HttpResult<String> {"
RUST_HEADER = """// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

"""


def extract(markdown: str, scenario: str) -> str:
    start = f"<!-- guide-check:{scenario}:start -->"
    end = f"<!-- guide-check:{scenario}:end -->"
    if markdown.count(start) != 1 or markdown.count(end) != 1:
        raise ValueError(f"{scenario}: expected exactly one start and end marker")
    section = markdown.split(start, 1)[1].split(end, 1)[0]
    if "<!-- guide-check:" in section:
        raise ValueError(f"{scenario}: nested or mismatched marker")
    snippets = [match.group(1).strip() for match in FENCE.finditer(section)]
    if not snippets or any(not code for code in snippets):
        raise ValueError(f"{scenario}: expected non-empty complete Rust fence(s)")
    return "\n\n".join(snippets)


def replace_refresh_declaration(source: str) -> str:
    """Rename only the guide's refresh implementation for the regression harness."""
    if source.count(TOKEN_REFRESH_DECLARATION) != 1:
        raise ValueError("token-refresh: expected exactly one refresh declaration")
    renamed = TOKEN_REFRESH_DECLARATION.replace(
        "refresh_access_token", "example_refresh_access_token"
    )
    return source.replace(TOKEN_REFRESH_DECLARATION, "#[allow(dead_code)]\n" + renamed, 1)


def generate_quick_starts(destination: pathlib.Path) -> list[pathlib.Path]:
    generated = []
    for name, path in QUICK_STARTS.items():
        source = destination / f"{name}.rs"
        code = extract(path.read_text(encoding="utf-8"), "quick-start")
        source.write_text(RUST_HEADER + code + "\n", encoding="utf-8")
        generated.append(source)
    return generated


def generate() -> list[pathlib.Path]:
    """Refresh the fixture's Cargo targets; this is not a CI validation gate."""
    destination = ROOT / "tests/fixtures/guide_examples/src/bin"
    destination.mkdir(parents=True, exist_ok=True)
    generated = generate_quick_starts(destination)
    for scenario in SCENARIOS:
        for language, path in GUIDES.items():
            code = extract(path.read_text(encoding="utf-8"), scenario)
            source = destination / f"{scenario}-{language}.rs"
            if scenario == "url-join":
                signature = "fn main() -> Result<(), Box<dyn std::error::Error>> {"
                if code.count(signature) != 1:
                    raise ValueError("url-join: expected exactly one complete main function")
                helper = code.replace(signature, "fn check_url_join_paths() -> Result<(), Box<dyn std::error::Error>> {", 1)
                helper += (
                    "\n\nfn main() -> Result<(), Box<dyn std::error::Error>> {\n"
                    "    check_url_join_paths()\n"
                    "}\n\n"
                    "#[test]\n"
                    "fn test_url_join_paths() {\n"
                    "    check_url_join_paths().expect(\"URL join scenarios should resolve\");\n"
                    "}\n"
                )
                source.write_text(RUST_HEADER + helper, encoding="utf-8")
                generated.append(source)
                continue
            if scenario == "token-refresh":
                source.write_text(RUST_HEADER + code + "\n", encoding="utf-8")
                generated.append(source)
                regression = destination / f"token-refresh-regression-{language}.rs"
                renamed = replace_refresh_declaration(code)
                harness = (
                    ROOT / "tests/fixtures/guide_examples/token_refresh_tests.rs"
                ).read_text(encoding="utf-8")
                regression.write_text(
                    RUST_HEADER + renamed + "\n\n" + harness.removeprefix(RUST_HEADER),
                    encoding="utf-8",
                )
                generated.append(regression)
                continue

            context = "#[tokio::main]\nasync fn main() -> Result<(), Box<dyn std::error::Error>> {\n"
            if scenario in ("async-upload", "sse-reconnect"):
                context = "use qubit_http::HttpClient;\n\n" + context
                mutable = "mut " if scenario == "async-upload" else ""
                context += f"    let {mutable}client = HttpClient::builder().build()?;\n"
            context += "\n".join(f"    {line}" if line else "" for line in code.splitlines())
            if scenario == "configuration":
                context += "\n    let _ = client;"
            context += "\n    Ok(())\n}\n"
            source.write_text(RUST_HEADER + context, encoding="utf-8")
            generated.append(source)
    return generated


if __name__ == "__main__":
    generated = generate()
    print(f"generated {len(generated)} guide example Cargo targets")
