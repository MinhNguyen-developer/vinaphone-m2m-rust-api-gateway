# Vinaphone M2M API Gateway bằng Rust

Gateway phục vụ dashboard quản lý SIM M2M. Axum nhận request, SQLx truy vấn PostgreSQL, Reqwest gọi VinaPhone. Trợ lý SIM dùng Rig để gọi OpenAI Responses API. Gateway điều phối bốn tool và tạo bản xem trước để người dùng xác nhận thay đổi. Cargo biên dịch ứng dụng thành một binary. Job sao lưu dùng chương trình `pg_dump` của PostgreSQL.

## Bắt đầu học

1. Đọc [Lộ trình Rust từ ngày đầu](docs/hoc-rust.md). Có ví dụ nhỏ, điểm in dấu bằng compiler và bài tập gắn với gateway.
2. Mở [Chú giải từng dòng](docs/chu-giai/index.md). Chọn `src/main.rs`, `src/lib.rs`, rồi `src/auth.rs` hoặc `src/operations/sims.rs`.
3. Dùng [OpenAPI](docs/openapi.json) để tra route, kiểu tham số và tên trường JSON khi so sánh với dashboard.

## Chạy với PostgreSQL cục bộ

Cài Rust stable từ 1.97.1, PostgreSQL 16 và PostgreSQL client. Tạo một DB thử nghiệm, ví dụ `createdb vinaphone_dev`. Chỉnh `DATABASE_URL` cho đúng user và mật khẩu của DB cục bộ.

~~~bash
cp -n .env.example .env
openssl rand -hex 32
openssl rand -hex 32
cargo run --locked -- migrate
cargo run --locked -- seed
cargo run --locked -- serve
~~~

Điền hai kết quả ngẫu nhiên vào `JWT_SECRET` và `VINAPHONE_TOKEN_ENCRYPTION_KEY`. Khi mở Swagger ở [localhost:3000/api/docs](http://localhost:3000/api/docs), dùng `POST /api/v1/auth/login` với tài khoản VinaPhone của chính bạn rồi chọn **Authorize** bằng `access_token`. Các SIM mẫu thuộc tài khoản kế thừa. Để thấy chúng sau khi đăng nhập, `VINAPHONE_API_EMAIL` cần khớp với email đăng nhập. `seed` chỉ ghi dữ liệu mẫu vào DB có tên kết thúc bằng `_dev` hoặc `_test`.

~~~bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
~~~

Các ca tích hợp cần PostgreSQL thử nghiệm và được đánh dấu `#[ignore]` để `cargo test` vẫn chạy được trên máy chưa có DB. Xem [kiểm thử và chuyển đổi](docs/chuyen-doi.md) để biết biến môi trường của từng bộ test.

## Luồng của ứng dụng

~~~mermaid
flowchart LR
    dashboard[Dashboard] --> router[Axum Router]
    router --> auth[JWT và Account]
    router --> login[Đăng nhập]
    login --> vinaphone[API VinaPhone]
    auth --> operations[SIM, nhóm, cảnh báo]
    auth --> sync[Đồng bộ và SSE]
    auth --> assistant[Trợ lý AI]
    operations --> postgres[(PostgreSQL)]
    sync --> vinaphone
    sync --> postgres
    assistant --> postgres
    assistant --> openai[OpenAI]
    cron[Backup theo lịch] --> postgres
    cron --> smtp[SMTP có TLS]
~~~

| Phần | Vị trí |
| --- | --- |
| Khởi động, router, CORS, giới hạn 10 MiB | `src/main.rs`, `src/lib.rs` |
| Xác thực, JWT, scrypt, AES-GCM | `src/auth.rs`, `src/auth/crypto.rs` |
| SIM, SIM chủ, nhật ký sử dụng, nhóm, cảnh báo và danh mục | `src/operations/` |
| Đồng bộ, chọn phạm vi, tiến độ SSE, retry và lưu run | `src/sync/` |
| Hội thoại, import, tra cứu, yêu cầu xác nhận và kết quả | `src/ai/` |
| Kết nối, lịch sử migration và dữ liệu mẫu | `src/database.rs`, `migrations/`, `fixtures/` |
| Lịch sao lưu, lệnh pg_dump, tệp đính kèm và SMTP | `src/backup.rs`, `src/schedule.rs` |

## Cấu hình triển khai

Khi deploy trên EC2, tạo network ngoài `vinaphone-edge` cho Nginx và Rust.
PostgreSQL chạy riêng trên network `vinaphone-postgres` dưới tên service `postgres`.
Khôi phục DB `vinaphone_m2m_rust` trước khi deploy. Workflow lấy mật khẩu user
`vinaphone_rust` từ `POSTGRES_PASSWORD` trong `~/vinaphone-m2m-postgres/.env` trên EC2.
Nginx chuyển `/api/v1/` vào Rust, còn cổng `3001` trên EC2 phục vụ loopback.
Đặt khóa JWT và khóa mã hóa trong secret `ENV_FILE`. Compose mặc định dùng
origin `https://vinaphone-m2m.vercel.app`. Đặt `PRODUCTION_FRONTEND_URL`
trong `ENV_FILE` khi cần dùng domain production khác. Để `JOBS_ENABLED=false`
trong lúc kiểm tra chuyển giao.

| Biến | Vai trò |
| --- | --- |
| `DATABASE_URL` | Kết nối PostgreSQL. Giữ nguyên DB khi đổi backend và kiểm tra trên bản sao trước khi chuyển traffic. |
| `JWT_SECRET` | Khóa ký JWT nội bộ. Dùng cùng giá trị với NestJS nếu muốn giữ các phiên còn hạn. |
| `VINAPHONE_TOKEN_ENCRYPTION_KEY` | Khóa AES 32 byte dạng hex hoặc Base64. Dùng cùng khóa cũ để các token VinaPhone đã lưu tiếp tục đọc được. |
| `VINAPHONE_API_EMAIL` | Ánh xạ email kế thừa về tài khoản đang chứa dữ liệu cũ. |
| `HOST`, `PORT`, `API_PREFIX`, `FRONTEND_URL` | Địa chỉ listen, prefix HTTP và origin của dashboard. |
| `CRON_SECRET` | Xác thực cron từ bên ngoài tới `/api/v1/sync/trigger`. |
| `OPENAI_API_KEY`, `OPENAI_MODEL` | Bật cuộc gọi mô hình từ server. Các API nghiệp vụ chạy khi bỏ trống hai biến. |
| `JOBS_ENABLED` | Bật lịch sao lưu và dọn hội thoại. Đặt `false` cho môi trường thử nghiệm. |
| `BACKUP_EMAIL_TO`, `SMTP_HOST` | Bật gửi sao lưu khi cấu hình địa chỉ nhận và SMTP. |
| `SMTP_SECURE` | `true` dùng TLS ngay khi kết nối. `false` yêu cầu nâng cấp STARTTLS. |
| `RUST_LOG` | Chọn mức log, ví dụ `info` hoặc `gateway=debug`. |

Swagger phục vụ ở `/api/docs` trong môi trường phát triển. SSE dùng kết nối HTTP thường. Nếu dùng reverse proxy, tắt proxy buffering cho luồng SSE và đặt giới hạn kích thước body tương ứng khi cần import lớn.

~~~bash
docker build -t vinaphone-m2m-rust-api-gateway .
docker run --rm --env-file .env vinaphone-m2m-rust-api-gateway migrate
docker run --rm --env-file .env -e HOST=0.0.0.0 -p 3000:3000 vinaphone-m2m-rust-api-gateway
~~~

Đặt `DATABASE_URL` thành địa chỉ container truy cập tới được qua mạng Docker. Binary `serve` kết nối với lược đồ đã được migration. Chạy `migrate` riêng cho DB mới hoặc khi nâng lược đồ.

