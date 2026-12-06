# Chú giải Cargo.toml

Khai báo package, Rust edition, dependency và feature được biên dịch.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../Cargo.toml)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>[package]</code> | Khai báo bảng TOML `[package]` để nhóm các khóa phía dưới. |
| 2 | <code>name = "vinaphone-m2m-rust-api-gateway"</code> | Metadata Cargo `name` khai báo bằng cú pháp key = value của TOML. |
| 3 | <code>version = "0.1.0"</code> | Metadata Cargo `version` khai báo bằng cú pháp key = value của TOML. |
| 4 | <code>edition = "2024"</code> | Metadata Cargo `edition` khai báo bằng cú pháp key = value của TOML. |
| 5 | <code>rust-version = "1.88"</code> | Metadata Cargo `rust-version` khai báo bằng cú pháp key = value của TOML. |
| 6 | <code>publish = false</code> | Metadata Cargo `publish` khai báo bằng cú pháp key = value của TOML. |
| 7 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 8 | <code>[lib]</code> | Khai báo bảng TOML `[lib]` để nhóm các khóa phía dưới. |
| 9 | <code>name = "gateway"</code> | Metadata Cargo `name` khai báo bằng cú pháp key = value của TOML. |
| 10 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 11 | <code>[dependencies]</code> | Khai báo bảng TOML `[dependencies]` để nhóm các khóa phía dưới. |
| 12 | <code>anyhow = "1"</code> | Khai báo dependency `anyhow` và ràng buộc phiên bản. |
| 13 | <code>async-stream = "0.3"</code> | Khai báo dependency `async-stream` và ràng buộc phiên bản. |
| 14 | <code>axum = "0.8"</code> | Khai báo dependency `axum` và ràng buộc phiên bản. |
| 15 | <code>base64 = "0.22"</code> | Khai báo dependency `base64` và ràng buộc phiên bản. |
| 16 | <code>chrono = { version = "0.4", features = ["serde"] }</code> | Khai báo dependency `chrono` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 17 | <code>chrono-tz = "0.10"</code> | Khai báo dependency `chrono-tz` và ràng buộc phiên bản. |
| 18 | <code>cron = "0.15"</code> | Khai báo dependency `cron` và ràng buộc phiên bản. |
| 19 | <code>email_address = "0.2"</code> | Khai báo dependency `email_address` và ràng buộc phiên bản. |
| 20 | <code>futures-util = "0.3"</code> | Khai báo dependency `futures-util` và ràng buộc phiên bản. |
| 21 | <code>hex = "0.4"</code> | Khai báo dependency `hex` và ràng buộc phiên bản. |
| 22 | <code>jsonwebtoken = { version = "9", default-features = false }</code> | Khai báo dependency `jsonwebtoken` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 23 | <code>lettre = { version = "0.11", default-features = false, features = ["builder", "smtp-transport", "tokio1-rustls-tls", "pool", "hostname"] }</code> | Khai báo dependency `lettre` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 24 | <code>percent-encoding = "2"</code> | Khai báo dependency `percent-encoding` và ràng buộc phiên bản. |
| 25 | <code>regex = "1"</code> | Khai báo dependency `regex` và ràng buộc phiên bản. |
| 26 | <code>reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls", "stream"] }</code> | Khai báo dependency `reqwest` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 27 | <code>ring = "0.17"</code> | Khai báo dependency `ring` và ràng buộc phiên bản. |
| 28 | <code>scrypt = { version = "0.11", default-features = false }</code> | Khai báo dependency `scrypt` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 29 | <code>serde = { version = "1", features = ["derive"] }</code> | Khai báo dependency `serde` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 30 | <code>serde_json = { version = "1", features = ["preserve_order"] }</code> | Khai báo dependency `serde_json` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 31 | <code>serde_qs = "1.1"</code> | Khai báo dependency `serde_qs` và ràng buộc phiên bản. |
| 32 | <code>sha2 = "0.10"</code> | Khai báo dependency `sha2` và ràng buộc phiên bản. |
| 33 | <code>sqlx = { version = "0.8", default-features = false, features = ["runtime-tokio", "tls-rustls-ring", "postgres", "chrono", "uuid", "json"] }</code> | Khai báo dependency `sqlx` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 34 | <code>subtle = "2"</code> | Khai báo dependency `subtle` và ràng buộc phiên bản. |
| 35 | <code>tempfile = "3"</code> | Khai báo dependency `tempfile` và ràng buộc phiên bản. |
| 36 | <code>tokio = { version = "1", features = ["fs", "io-util", "macros", "net", "process", "rt-multi-thread", "signal", "sync", "time"] }</code> | Khai báo dependency `tokio` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 37 | <code>tower-http = { version = "0.6", features = ["cors", "trace"] }</code> | Khai báo dependency `tower-http` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 38 | <code>tracing = "0.1"</code> | Khai báo dependency `tracing` và ràng buộc phiên bản. |
| 39 | <code>tracing-subscriber = { version = "0.3", features = ["env-filter"] }</code> | Khai báo dependency `tracing-subscriber` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 40 | <code>url = "2"</code> | Khai báo dependency `url` và ràng buộc phiên bản. |
| 41 | <code>unicode-normalization = "0.1"</code> | Khai báo dependency `unicode-normalization` và ràng buộc phiên bản. |
| 42 | <code>uuid = { version = "1", features = ["serde", "v4"] }</code> | Khai báo dependency `uuid` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
| 43 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 44 | <code>[dev-dependencies]</code> | Khai báo bảng TOML `[dev-dependencies]` để nhóm các khóa phía dưới. |
| 45 | <code>tower = { version = "0.5", features = ["util"] }</code> | Khai báo dependency `tower` và ràng buộc phiên bản. Mục features chỉ bật nhóm khả năng đang dùng. |
