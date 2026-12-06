# Chú giải Dockerfile

Biên dịch Rust ở một stage rồi chép binary và SQL sang image chạy quyền hạn thấp.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../Dockerfile)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>FROM rust:1-bookworm AS build</code> | Chọn image cơ sở hoặc build stage và các công cụ có sẵn. |
| 2 | <code>WORKDIR /source</code> | Chọn thư mục hiện tại cho các lệnh và file về sau. |
| 3 | <code>COPY Cargo.toml Cargo.lock ./</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 4 | <code>COPY src ./src</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 5 | <code>COPY fixtures ./fixtures</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 6 | <code>COPY docs/openapi.json ./docs/openapi.json</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 7 | <code>COPY docs/swagger-ui ./docs/swagger-ui</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 8 | <code>RUN cargo build --release --locked</code> | Chạy lệnh trong lúc dựng image và ghi thay đổi thành layer. |
| 9 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 10 | <code>FROM debian:trixie-slim</code> | Chọn image cơ sở hoặc build stage và các công cụ có sẵn. |
| 11 | <code>WORKDIR /app</code> | Chọn thư mục hiện tại cho các lệnh và file về sau. |
| 12 | <code>RUN apt-get update \</code> | Chạy lệnh trong lúc dựng image và ghi thay đổi thành layer. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; apt-get install -y --no-install-recommends ca-certificates postgresql-client-17 \</code> | Tiếp tục lệnh shell của layer đang build. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; rm -rf /var/lib/apt/lists/* \</code> | Tiếp tục lệnh shell của layer đang build. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; useradd --system --no-create-home gateway</code> | Tiếp tục lệnh shell của layer đang build. |
| 16 | <code>COPY --from=build /source/target/release/vinaphone-m2m-rust-api-gateway /usr/local/bin/gateway</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 17 | <code>COPY migrations ./migrations</code> | Chép tài nguyên từ build context hoặc từ stage biên dịch sang image. |
| 18 | <code>USER gateway</code> | Chuyển tiến trình runtime sang user không đặc quyền. |
| 19 | <code>ENV NODE_ENV=production HOST=0.0.0.0 PORT=3000</code> | Đặt mặc định biến môi trường trong image. |
| 20 | <code>EXPOSE 3000</code> | Khai báo cổng container dùng để nghe HTTP. |
| 21 | <code>ENTRYPOINT ["gateway"]</code> | Chọn binary Docker thực thi cho container. |
| 22 | <code>CMD ["serve"]</code> | Chọn đối số mặc định cho entrypoint. |
