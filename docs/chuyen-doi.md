# Chuyển đổi và kiểm tra tương thích

Mốc đối chiếu là NestJS commit `07bb1ab`. Gateway Rust triển khai đăng nhập, nghiệp vụ SIM và danh mục, thống kê, đồng bộ theo run, SSE, trợ lý AI và sao lưu theo lịch. PostgreSQL tiếp tục dùng 39 migration SQL đã có cùng ledger `_prisma_migrations`.

## Trước khi đổi backend

1. Tạo dump và một DB kiểm thử độc lập. Khôi phục dump vào DB kiểm thử có version PostgreSQL phù hợp với môi trường triển khai.
2. Cho `DATABASE_URL` của Rust trỏ tới bản sao. Chạy `cargo run --locked -- migrate`. Nếu bản sao đã ở lược đồ mới nhất, kết quả là `Applied 0 database migration(s)`. Với DB trắng, chạy đủ 39 bước. Runner dừng nếu checksum bị đổi hoặc ledger còn migration chưa hoàn tất.
3. Cấu hình `JWT_SECRET`, `VINAPHONE_TOKEN_ENCRYPTION_KEY` và `VINAPHONE_API_EMAIL` tương ứng với môi trường đang kiểm tra. Đặt `JOBS_ENABLED=false` trong DB thử nghiệm và dùng URL upstream giả lập cho các phép thử có gọi mạng.
4. Kiểm một phiên đã ký từ NestJS, đọc danh sách SIM và kiểm account B trên bản sao dữ liệu. Chạy thử sync, phép ghi bulk, bật/tắt cảnh báo, hội thoại, import, xác nhận action và SSE với dữ liệu giả.
5. Khi chuyển traffic, đợi các lượt sync đang chạy kết thúc trước khi dừng NestJS. Chạy một instance Rust chịu trách nhiệm ghi và recovery. Đổi upstream của reverse proxy sau khi API Rust kết nối thành công. Lịch cron bên ngoài dùng cùng `CRON_SECRET`.

## Quay về NestJS

Giữ bản triển khai NestJS mới nhất đã dùng cùng lược đồ. Dừng việc nhận sync mới, chờ lượt đang chạy hoặc ghi nhận lượt cần thử lại, rồi trả traffic về NestJS sau khi dừng tiến trình Rust. Cấu hình khóa và PostgreSQL tương ứng cho NestJS để nó xác minh phiên và đọc token hiện có. Kiểm danh sách SIM và ranh giới tài khoản trước khi bật lịch trở lại.

Cơ chế khóa sync nằm trong mỗi process. Chỉ một process chịu trách nhiệm ghi và chạy sync trong thời điểm chuyển giao. Mở hai process trên cùng DB có thể để startup recovery của instance mới đánh dấu lượt đang chạy ở instance khác.

## Chạy kiểm thử PostgreSQL

Dùng DB cục bộ có tên kết thúc bằng `_test`. Các test tạo hàng dữ liệu riêng và có thể dùng SQL ghi. Các test AI và sync mở server HTTP giả lập chỉ lắng nghe localhost.

~~~bash
export DATABASE_URL=postgresql://postgres:postgres@localhost:5432/vinaphone_test
export JWT_SECRET=fixture-signing-key-for-local-tests
export GATEWAY_TEST_DATABASE_URL="$DATABASE_URL"
export OPERATIONS_TEST_DATABASE_URL="$DATABASE_URL"
export SYNC_TEST_DATABASE_URL="$DATABASE_URL"
export AI_TEST_DATABASE_URL="$DATABASE_URL"
export JOBS_ENABLED=false
cargo run --locked -- migrate
cargo test --locked
cargo test --locked --tests -- --ignored --test-threads=1
~~~

| Test | Điều kiện được kiểm |
| --- | --- |
| `src/tests.rs` | 74 thao tác HTTP theo OpenAPI có route, kiểm JWT và hỗ trợ CORS. Hai method cron kiểm bí mật riêng. |
| `tests/gateway_integration.rs` | Đăng nhập qua upstream giả lập, chọn đúng account kế thừa, tương thích token mã hóa và đọc catalog bản dump bằng pg_restore. |
| `tests/operations_http.rs` | Cô lập tenant khi khóa nghiệp vụ trùng, dung lượng lẻ, filter, cập nhật trạng thái và transaction nhóm, cảnh báo và form lặp. |
| `tests/sync_contract.rs` | Đọc tiến độ SSE, ghi theo trang, retry, recovery, phạm vi SIM, cập nhật dung lượng tháng và giữ account. |
| `tests/ai_http.rs` | Streaming tool call, import, preview và confirm, xử lý stale, hydrate kết quả và cô lập hội thoại. |

## Kết quả trên localhost

- 33 ca kiểm thử Rust qua, gồm 8 ca tích hợp PostgreSQL 16 với upstream giả lập. Login xác nhận JWT và token mã hóa. Bản sao lưu đọc được bằng pg_restore.
- 29 phản hồi đọc được đối chiếu với NestJS trên cùng dữ liệu mẫu. Timestamp động của sync được kiểm riêng về định dạng millisecond và thời điểm. Rust xác nhận thành công một đề xuất AI đang chờ do NestJS tạo.
- Rust áp đủ 39 mục trên DB trắng và áp 0 mục trên DB đã được Prisma migrate. Bản seed chạy hai lần với cùng số hàng.

## Quyết định trong bản Rust

- Axum và SQLx giữ contract HTTP và SQL trong code Rust dễ theo dấu. Các giá trị do client gửi đi qua bind. Danh sách cột động dùng mapping xác định trong mã.
- `GET /sync/trigger` dùng cùng guard như `POST` để nhận lịch cron Vercel. Lịch sync do cron bên ngoài kích hoạt.
- `VINAPHONE_ONEIOT_BASE_URL` và `SYNC_CRON` được đọc cho cấu hình cũ. Commit NestJS dùng VinaPhone cho các upstream call và cron ngoài để dispatch.
- `usage-history` áp cả `fromMonth` và `toMonth` trong cùng truy vấn. Đổi mã SIM kèm danh sách thành viên áp dụng việc thay danh sách sau khi đổi mã trong cùng giao dịch.
- Seed dùng ID fixture ổn định và chỉ chèn dữ liệu còn thiếu. Lệnh chạy được lặp lại trên DB `_dev` hoặc `_test`.
- Một số gợi ý AI có cùng điểm gần đúng có thể đổi thứ tự do cách sắp xếp Unicode.
- SMTP dùng TLS và địa chỉ nhận cấu hình tường minh. Kiểm thử cục bộ xác minh khung giờ và file dump. Gửi và nhận email với SMTP thật cần được xác minh trong chính môi trường triển khai.

Tham khảo [Lịch sử migration Prisma](https://docs.prisma.io/docs/orm/v7/prisma-migrate/understanding-prisma-migrate/migration-histories), [pg_dump](https://www.postgresql.org/docs/17/app-pgdump.html) và [Lettre SMTP](https://docs.rs/lettre/0.11.25/lettre/transport/smtp/struct.AsyncSmtpTransport.html).

