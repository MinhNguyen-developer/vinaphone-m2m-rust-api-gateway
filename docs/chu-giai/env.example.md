# Chú giải .env.example

Mẫu tên biến môi trường để chạy local và bật từng tích hợp.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../.env.example)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code># The example targets local development.</code> | Chú thích hướng dẫn đọc file. Trình nạp bỏ qua dòng này. |
| 2 | <code>NODE_ENV=development</code> | Biến môi trường `NODE_ENV` cấu hình môi trường chạy và chế độ hiển thị Swagger. |
| 3 | <code>APP_ENV=</code> | Biến môi trường `APP_ENV` cấu hình môi trường ứng dụng, có thể chi phối dữ liệu chẩn đoán AI. Điền giá trị phù hợp với môi trường. |
| 4 | <code>HOST=127.0.0.1</code> | Biến môi trường `HOST` cấu hình địa chỉ mạng server listen. |
| 5 | <code>PORT=3000</code> | Biến môi trường `PORT` cấu hình cổng HTTP. |
| 6 | <code>API_PREFIX=api/v1</code> | Biến môi trường `API_PREFIX` cấu hình đoạn tiền tố cho các route API. |
| 7 | <code>FRONTEND_URL=http://localhost:5173</code> | Biến môi trường `FRONTEND_URL` cấu hình origin CORS của dashboard. |
| 8 | <code>RUST_LOG=info</code> | Biến môi trường `RUST_LOG` cấu hình tham số của module có cùng tên. |
| 9 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 10 | <code>DATABASE_URL=postgresql://postgres:postgres@localhost:5432/vinaphone_dev</code> | Biến môi trường `DATABASE_URL` cấu hình kết nối tới PostgreSQL. |
| 11 | <code>DATABASE_MAX_CONNECTIONS=10</code> | Biến môi trường `DATABASE_MAX_CONNECTIONS` cấu hình giới hạn connection trong SQLx pool. |
| 12 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 13 | <code># Generate separate keys for each environment. Keep both existing keys during a migration.</code> | Chú thích hướng dẫn đọc file. Trình nạp bỏ qua dòng này. |
| 14 | <code>JWT_SECRET=change_me_to_a_long_random_string</code> | Biến môi trường `JWT_SECRET` cấu hình khóa ký và xác minh JWT nội bộ. |
| 15 | <code>VINAPHONE_TOKEN_ENCRYPTION_KEY=</code> | Biến môi trường `VINAPHONE_TOKEN_ENCRYPTION_KEY` cấu hình khóa 32 byte của AES-GCM. Điền giá trị phù hợp với môi trường. |
| 16 | <code>VINAPHONE_API_BASE_URL=https://api-m2m.vinaphone.com.vn/api</code> | Biến môi trường `VINAPHONE_API_BASE_URL` cấu hình base URL dịch vụ upstream. |
| 17 | <code>VINAPHONE_API_EMAIL=</code> | Biến môi trường `VINAPHONE_API_EMAIL` cấu hình email được ánh xạ vào tài khoản kế thừa. Điền giá trị phù hợp với môi trường. |
| 18 | <code>VINAPHONE_API_TIMEOUT_MS=10000</code> | Biến môi trường `VINAPHONE_API_TIMEOUT_MS` cấu hình tham số của module có cùng tên. |
| 19 | <code>VINAPHONE_API_DATA_TIMEOUT_MS=120000</code> | Biến môi trường `VINAPHONE_API_DATA_TIMEOUT_MS` cấu hình tham số của module có cùng tên. |
| 20 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 21 | <code># External cron calls /api/v1/sync/trigger with Authorization: Bearer &lt;CRON_SECRET&gt;.</code> | Chú thích hướng dẫn đọc file. Trình nạp bỏ qua dòng này. |
| 22 | <code>CRON_SECRET=</code> | Biến môi trường `CRON_SECRET` cấu hình khóa Bearer cho lịch đồng bộ từ bên ngoài. Điền giá trị phù hợp với môi trường. |
| 23 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 24 | <code># Optional assistant.</code> | Chú thích hướng dẫn đọc file. Trình nạp bỏ qua dòng này. |
| 25 | <code>OPENAI_API_KEY=</code> | Biến môi trường `OPENAI_API_KEY` cấu hình credential từ server tới OpenAI. Điền giá trị phù hợp với môi trường. |
| 26 | <code>OPENAI_MODEL=</code> | Biến môi trường `OPENAI_MODEL` cấu hình model nhận tool call. Điền giá trị phù hợp với môi trường. |
| 27 | <code>JOBS_ENABLED=true</code> | Biến môi trường `JOBS_ENABLED` cấu hình cờ bật lịch nền. |
| 28 | <code>&nbsp;</code> | Dòng trống giúp tách nhóm thiết lập. |
| 29 | <code># Optional encrypted SMTP backup. Set both BACKUP_EMAIL_TO and SMTP_HOST to enable it.</code> | Chú thích hướng dẫn đọc file. Trình nạp bỏ qua dòng này. |
| 30 | <code>BACKUP_CRON=0 18 * * 1-6</code> | Biến môi trường `BACKUP_CRON` cấu hình lịch chạy tác vụ sao lưu. |
| 31 | <code>BACKUP_TIMEZONE=Asia/Bangkok</code> | Biến môi trường `BACKUP_TIMEZONE` cấu hình múi giờ IANA để xét thời điểm backup. |
| 32 | <code>BACKUP_EMAIL_TO=</code> | Biến môi trường `BACKUP_EMAIL_TO` cấu hình địa chỉ nhận bản sao lưu. Điền giá trị phù hợp với môi trường. |
| 33 | <code>BACKUP_ARTIFACT_PREFIX=vinaphone-backup</code> | Biến môi trường `BACKUP_ARTIFACT_PREFIX` cấu hình tham số của module có cùng tên. |
| 34 | <code>BACKUP_TEMP_DIRECTORY=</code> | Biến môi trường `BACKUP_TEMP_DIRECTORY` cấu hình tham số của module có cùng tên. Điền giá trị phù hợp với môi trường. |
| 35 | <code>SMTP_HOST=</code> | Biến môi trường `SMTP_HOST` cấu hình tham số của module có cùng tên. Điền giá trị phù hợp với môi trường. |
| 36 | <code>SMTP_PORT=587</code> | Biến môi trường `SMTP_PORT` cấu hình tham số của module có cùng tên. |
| 37 | <code>SMTP_SECURE=false</code> | Biến môi trường `SMTP_SECURE` cấu hình chọn TLS ngầm định hay nâng qua STARTTLS. |
| 38 | <code>SMTP_USER=</code> | Biến môi trường `SMTP_USER` cấu hình tham số của module có cùng tên. Điền giá trị phù hợp với môi trường. |
| 39 | <code>SMTP_PASS=</code> | Biến môi trường `SMTP_PASS` cấu hình tham số của module có cùng tên. Điền giá trị phù hợp với môi trường. |
| 40 | <code>SMTP_FROM=</code> | Biến môi trường `SMTP_FROM` cấu hình tham số của module có cùng tên. Điền giá trị phù hợp với môi trường. |
