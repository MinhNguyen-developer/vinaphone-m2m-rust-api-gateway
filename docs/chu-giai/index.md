# Chú giải từng dòng

Mỗi file có một hàng cho mỗi dòng vật lý. Mở file nguồn ở đầu bài để đối chiếu khi gặp một biểu thức trải qua nhiều dòng. Đọc theo thứ tự bên dưới hoặc chọn tính năng bạn đang tìm hiểu.

[Quay lại README](../../README.md) · [Lộ trình Rust](../hoc-rust.md)

## Khởi động và cấu hình

- [src/main.rs](src--main.rs.md) · 90 dòng. Điểm chạy binary. Đọc cấu hình, tạo pool PostgreSQL, chọn lệnh CLI hoặc mở HTTP server và chờ tín hiệu dừng.
- [src/lib.rs](src--lib.rs.md) · 132 dòng. Ghép shared state và router, chọn nhóm route công khai hoặc qua JWT, áp CORS và chuẩn hóa lỗi HTTP.
- [src/config.rs](src--config.rs.md) · 235 dòng. Đọc biến môi trường với mặc định có chủ đích và kiểm tra giá trị ngay khi bắt đầu.
- [src/body.rs](src--body.rs.md) · 46 dòng. Đọc body ở biên HTTP và chuyển lỗi đọc hoặc lỗi deserialize thành lỗi API.
- [src/query.rs](src--query.rs.md) · 37 dòng. Đọc các cặp query URL theo thứ tự và giữ được khóa lặp để các bộ lọc có thể nhận nhiều giá trị.
- [src/error.rs](src--error.rs.md) · 123 dòng. Chuyển lỗi Rust và SQLx thành HTTP status lẫn JSON kiểu NestJS.
- [src/openapi.rs](src--openapi.rs.md) · 85 dòng. Phục vụ hợp đồng OpenAPI và Swagger UI từ tài nguyên cục bộ trong môi trường phát triển.

## Xác thực và dữ liệu

- [src/auth.rs](src--auth.rs.md) · 249 dòng. Đăng nhập qua VinaPhone, lưu thông tin đã bảo vệ, ký JWT và chuyển JWT hợp lệ thành định danh tenant.
- [src/auth/crypto.rs](src--auth--crypto.rs.md) · 151 dòng. Giữ định dạng scrypt và AES-GCM tương thích với token đã được Node mã hóa.
- [src/database.rs](src--database.rs.md) · 242 dòng. Quản lý kết nối, chạy lại lịch sử Prisma bằng checksum và nạp fixture an toàn trong giao dịch.
- [fixtures/seed.sql](fixtures--seed.sql.md) · 73 dòng. Nạp dữ liệu giả giống bộ seed cũ bằng SQL có khóa ổn định và có thể chạy lại.

## Nghiệp vụ SIM

- [src/operations/alerts.rs](src--operations--alerts.rs.md) · 454 dòng. Quản lý điều kiện cảnh báo, ghép SIM phù hợp và ghi trạng thái đã kiểm tra.
- [src/operations/catalogs.rs](src--operations--catalogs.rs.md) · 443 dòng. Đọc danh mục gói cước, nhóm VinaPhone, hợp đồng, cấu trúc SIM chủ và lịch sử dùng data.
- [src/operations/common.rs](src--operations--common.rs.md) · 372 dòng. Chia sẻ parsing, sort, phân trang, điều kiện query và phép chiếu JSON cho nhóm nghiệp vụ.
- [src/operations/groups.rs](src--operations--groups.rs.md) · 279 dòng. Thay đổi nhóm người dùng và thành viên trong giao dịch có kiểm tra tenant.
- [src/operations/sim_codes.rs](src--operations--sim_codes.rs.md) · 286 dòng. Quản lý mã SIM, đồng bộ tham chiếu liên quan và đọc SIM theo mã.
- [src/operations/sims.rs](src--operations--sims.rs.md) · 681 dòng. Truy vấn và chỉnh sửa SIM. Giữ trạng thái nội bộ, thông tin nhà mạng và trường quản lý riêng.
- [src/operations/views.rs](src--operations--views.rs.md) · 263 dòng. Chuyển hàng PostgreSQL thành tên khóa và kiểu ngày tháng dashboard đọc được.
- [src/operations.rs](src--operations.rs.md) · 23 dòng. Ghép các route nghiệp vụ và công khai helper hợp nhất dùng chung với sync.

## Đồng bộ

- [src/sync/coordinator.rs](src--sync--coordinator.rs.md) · 1102 dòng. Nhận yêu cầu sync, điều phối tác vụ theo tenant, tính tiến độ và retry có giới hạn.
- [src/sync/mod.rs](src--sync--mod.rs.md) · 406 dòng. Định nghĩa endpoint đồng bộ, phân trang run và phát trạng thái SSE có giới hạn theo tài khoản.
- [src/sync/model.rs](src--sync--model.rs.md) · 688 dòng. Mô hình dữ liệu sync, thứ tự các bước, phân loại đối tượng thử lại và quy đổi byte sang MB.
- [src/sync/store.rs](src--sync--store.rs.md) · 580 dòng. Ghi và đọc sync run, issue và trạng thái qua PostgreSQL; khôi phục kết quả đã lưu.
- [src/sync/worker/mod.rs](src--sync--worker--mod.rs.md) · 983 dòng. Thành phần của quy trình đồng bộ. Đọc cùng model và coordinator để thấy khi nào bước này được gọi.
- [src/sync/worker/persist.rs](src--sync--worker--persist.rs.md) · 248 dòng. Thành phần của quy trình đồng bộ. Đọc cùng model và coordinator để thấy khi nào bước này được gọi.
- [src/sync/worker/provider.rs](src--sync--worker--provider.rs.md) · 214 dòng. Thành phần của quy trình đồng bộ. Đọc cùng model và coordinator để thấy khi nào bước này được gọi.

## Trợ lý AI

- [src/ai/actions.rs](src--ai--actions.rs.md) · 348 dòng. Tạo và xác nhận action. Kiểm tra hạn, trạng thái và dữ liệu liên quan trước khi ghi.
- [src/ai/agent.rs](src--ai--agent.rs.md) · 967 dòng. Nói chuyện với OpenAI, nhận tool call có cấu trúc và giới hạn vòng lặp của mô hình.
- [src/ai/domain.rs](src--ai--domain.rs.md) · 1481 dòng. Định nghĩa lệnh nghiệp vụ cho AI, phân giải mục tiêu và tính preview hoặc thực hiện thay đổi.
- [src/ai/imports.rs](src--ai--imports.rs.md) · 382 dòng. Kiểm tra và lưu đợt import có khóa request, theo giới hạn hội thoại và tài khoản.
- [src/ai/query.rs](src--ai--query.rs.md) · 1456 dòng. Chuẩn hóa câu hỏi thống kê thành filter đã định nghĩa, truy vấn SQL và trả kết quả có phân trang.
- [src/ai/resources.rs](src--ai--resources.rs.md) · 460 dòng. Phân giải nhóm, mã, gói cước và SIM từ bằng chứng trong yêu cầu.
- [src/ai/tests.rs](src--ai--tests.rs.md) · 103 dòng. Thành phần trợ lý AI. Theo dấu từ request của hội thoại qua module này để hiểu dữ liệu gửi vào, biến đổi và trả ra.
- [src/ai.rs](src--ai.rs.md) · 1280 dòng. Ghép route hội thoại, lưu message theo lượt, điều khiển stream, giới hạn yêu cầu và dọn dữ liệu hết hạn.

## Sao lưu

- [src/backup.rs](src--backup.rs.md) · 258 dòng. Tạo bản dump, gửi tệp đính kèm qua SMTP có TLS, chạy đúng khung giờ và dọn thư mục tạm.
- [src/schedule.rs](src--schedule.rs.md) · 153 dòng. Chuyển ngày trong tuần của cron cũ sang quy ước crate Rust và kiểm lịch với mốc giờ cụ thể.

## Kiểm thử

- [src/tests.rs](src--tests.rs.md) · 137 dòng. Dùng router thật trong bộ nhớ để kiểm hợp đồng đường dẫn, JWT và CORS.
- [tests/ai_http.rs](tests--ai_http.rs.md) · 622 dòng. Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.
- [tests/gateway_integration.rs](tests--gateway_integration.rs.md) · 153 dòng. Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.
- [tests/operations_http.rs](tests--operations_http.rs.md) · 860 dòng. Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.
- [tests/sync_contract.rs](tests--sync_contract.rs.md) · 579 dòng. Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.
- [tests/sync_model.rs](tests--sync_model.rs.md) · 117 dòng. Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.

## Cargo, biến môi trường và Docker

- [Cargo.toml](Cargo.toml.md) · 45 dòng. Khai báo package, Rust edition, dependency và feature được biên dịch.
- [.env.example](env.example.md) · 40 dòng. Mẫu tên biến môi trường để chạy local và bật từng tích hợp.
- [.gitignore](gitignore.md) · 6 dòng. Giữ khóa bí mật, dữ liệu dump và sản phẩm biên dịch bên ngoài mã theo dõi bằng Git.
- [.dockerignore](dockerignore.md) · 6 dòng. Giảm nội dung gửi vào Docker build và loại file môi trường khỏi build context.
- [Dockerfile](Dockerfile.md) · 22 dòng. Biên dịch Rust ở một stage rồi chép binary và SQL sang image chạy quyền hạn thấp.
- [migrations/migration_lock.toml](migrations--migration_lock.toml.md) · 3 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `migration_lock.toml` xác định thứ tự và khóa trong ledger.

## Lịch sử SQL giữ từ PostgreSQL cũ

- [migrations/20260412180604_initial_migration/migration.sql](migrations--20260412180604_initial_migration--migration.sql.md) · 126 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260412180604_initial_migration` xác định thứ tự và khóa trong ledger.
- [migrations/20260416085322_add_sog_fields_and_group_members/migration.sql](migrations--20260416085322_add_sog_fields_and_group_members--migration.sql.md) · 20 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416085322_add_sog_fields_and_group_members` xác định thứ tự và khóa trong ledger.
- [migrations/20260416184439_add_customer_and_contract_info/migration.sql](migrations--20260416184439_add_customer_and_contract_info--migration.sql.md) · 5 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416184439_add_customer_and_contract_info` xác định thứ tự và khóa trong ledger.
- [migrations/20260416185241_sim_type/migration.sql](migrations--20260416185241_sim_type--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416185241_sim_type` xác định thứ tự và khóa trong ledger.
- [migrations/20260416194511_rating_plan/migration.sql](migrations--20260416194511_rating_plan--migration.sql.md) · 17 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416194511_rating_plan` xác định thứ tự và khóa trong ledger.
- [migrations/20260416194704_change_rating_plan_schema/migration.sql](migrations--20260416194704_change_rating_plan_schema--migration.sql.md) · 9 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416194704_change_rating_plan_schema` xác định thứ tự và khóa trong ledger.
- [migrations/20260416195306_unique_ratingplanid/migration.sql](migrations--20260416195306_unique_ratingplanid--migration.sql.md) · 8 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260416195306_unique_ratingplanid` xác định thứ tự và khóa trong ledger.
- [migrations/20260417172719_group_sim/migration.sql](migrations--20260417172719_group_sim--migration.sql.md) · 18 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260417172719_group_sim` xác định thứ tự và khóa trong ledger.
- [migrations/20260422164925/migration.sql](migrations--20260422164925--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422164925` xác định thứ tự và khóa trong ledger.
- [migrations/20260422165337_customer_model/migration.sql](migrations--20260422165337_customer_model--migration.sql.md) · 12 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422165337_customer_model` xác định thứ tự và khóa trong ledger.
- [migrations/20260422172850_contract_table/migration.sql](migrations--20260422172850_contract_table--migration.sql.md) · 30 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422172850_contract_table` xác định thứ tự và khóa trong ledger.
- [migrations/20260422174135_contract/migration.sql](migrations--20260422174135_contract--migration.sql.md) · 27 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422174135_contract` xác định thứ tự và khóa trong ledger.
- [migrations/20260426165535_status_to_int/migration.sql](migrations--20260426165535_status_to_int--migration.sql.md) · 13 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260426165535_status_to_int` xác định thứ tự và khóa trong ledger.
- [migrations/20260426165539_status_to_int/migration.sql](migrations--20260426165539_status_to_int--migration.sql.md) · 1 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260426165539_status_to_int` xác định thứ tự và khóa trong ledger.
- [migrations/20260428121039_monthly_data_usage/migration.sql](migrations--20260428121039_monthly_data_usage--migration.sql.md) · 22 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260428121039_monthly_data_usage` xác định thứ tự và khóa trong ledger.
- [migrations/20260501190019_alert_rating_plan_id/migration.sql](migrations--20260501190019_alert_rating_plan_id--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260501190019_alert_rating_plan_id` xác định thứ tự và khóa trong ledger.
- [migrations/20260501190532_relation_sim_rating_plan/migration.sql](migrations--20260501190532_relation_sim_rating_plan--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260501190532_relation_sim_rating_plan` xác định thứ tự và khóa trong ledger.
- [migrations/20260509171839_add_reset_date_vinaphone_activated_at/migration.sql](migrations--20260509171839_add_reset_date_vinaphone_activated_at--migration.sql.md) · 3 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260509171839_add_reset_date_vinaphone_activated_at` xác định thứ tự và khóa trong ledger.
- [migrations/20260515183704_sog_master/migration.sql](migrations--20260515183704_sog_master--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260515183704_sog_master` xác định thứ tự và khóa trong ledger.
- [migrations/20260523074010_add_sim_code_model/migration.sql](migrations--20260523074010_add_sim_code_model--migration.sql.md) · 16 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523074010_add_sim_code_model` xác định thứ tự và khóa trong ledger.
- [migrations/20260523075720_sim_code/migration.sql](migrations--20260523075720_sim_code--migration.sql.md) · 8 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523075720_sim_code` xác định thứ tự và khóa trong ledger.
- [migrations/20260523082649_add_simcode_description_createdat/migration.sql](migrations--20260523082649_add_simcode_description_createdat--migration.sql.md) · 3 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523082649_add_simcode_description_createdat` xác định thứ tự và khóa trong ledger.
- [migrations/20260523085222_add_simcodelabel_to_alert/migration.sql](migrations--20260523085222_add_simcodelabel_to_alert--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260523085222_add_simcodelabel_to_alert` xác định thứ tự và khóa trong ledger.
- [migrations/20260531160004_alert_config_status/migration.sql](migrations--20260531160004_alert_config_status--migration.sql.md) · 9 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260531160004_alert_config_status` xác định thứ tự và khóa trong ledger.
- [migrations/20260628090000_add_alert_check_triggered_at/migration.sql](migrations--20260628090000_add_alert_check_triggered_at--migration.sql.md) · 2 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260628090000_add_alert_check_triggered_at` xác định thứ tự và khóa trong ledger.
- [migrations/20260831090000_add_vinaphone_status/migration.sql](migrations--20260831090000_add_vinaphone_status--migration.sql.md) · 1 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260831090000_add_vinaphone_status` xác định thứ tự và khóa trong ledger.
- [migrations/20260930120000_add_internal_imsi/migration.sql](migrations--20260930120000_add_internal_imsi--migration.sql.md) · 18 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260930120000_add_internal_imsi` xác định thứ tự và khóa trong ledger.
- [migrations/20261020110000_add_account_auth/migration.sql](migrations--20261020110000_add_account_auth--migration.sql.md) · 24 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261020110000_add_account_auth` xác định thứ tự và khóa trong ledger.
- [migrations/20261020120000_add_sync_job_state/migration.sql](migrations--20261020120000_add_sync_job_state--migration.sql.md) · 14 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261020120000_add_sync_job_state` xác định thứ tự và khóa trong ledger.
- [migrations/20261021120000_add_account_data_isolation/migration.sql](migrations--20261021120000_add_account_data_isolation--migration.sql.md) · 195 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021120000_add_account_data_isolation` xác định thứ tự và khóa trong ledger.
- [migrations/20261021130000_contract_account_data_isolation/migration.sql](migrations--20261021130000_contract_account_data_isolation--migration.sql.md) · 37 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021130000_contract_account_data_isolation` xác định thứ tự và khóa trong ledger.
- [migrations/20261021140000_expand_sync_job_state_account_scope/migration.sql](migrations--20261021140000_expand_sync_job_state_account_scope--migration.sql.md) · 32 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021140000_expand_sync_job_state_account_scope` xác định thứ tự và khóa trong ledger.
- [migrations/20261021150000_contract_sync_job_state_account_scope/migration.sql](migrations--20261021150000_contract_sync_job_state_account_scope--migration.sql.md) · 25 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021150000_contract_sync_job_state_account_scope` xác định thứ tự và khóa trong ledger.
- [migrations/20261021160000_repair_sync_job_state_columns/migration.sql](migrations--20261021160000_repair_sync_job_state_columns--migration.sql.md) · 33 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261021160000_repair_sync_job_state_columns` xác định thứ tự và khóa trong ledger.
- [migrations/20261128090000_add_ai_assistant/migration.sql](migrations--20261128090000_add_ai_assistant--migration.sql.md) · 39 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261128090000_add_ai_assistant` xác định thứ tự và khóa trong ledger.
- [migrations/20261128100000_ai_assistant_phase2/migration.sql](migrations--20261128100000_ai_assistant_phase2--migration.sql.md) · 19 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261128100000_ai_assistant_phase2` xác định thứ tự và khóa trong ledger.
- [migrations/20261130090000_preserve_fractional_usage_mb/migration.sql](migrations--20261130090000_preserve_fractional_usage_mb--migration.sql.md) · 10 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261130090000_preserve_fractional_usage_mb` xác định thứ tự và khóa trong ledger.
- [migrations/20261130100000_add_sync_runs/migration.sql](migrations--20261130100000_add_sync_runs--migration.sql.md) · 73 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261130100000_add_sync_runs` xác định thứ tự và khóa trong ledger.
- [migrations/20261130150000_repair_sync_job_state_nullable_timestamp/migration.sql](migrations--20261130150000_repair_sync_job_state_nullable_timestamp--migration.sql.md) · 9 dòng. Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20261130150000_repair_sync_job_state_nullable_timestamp` xác định thứ tự và khóa trong ledger.

Đã chú giải 18,853 dòng trong 87 file mã, SQL và cấu hình. Cargo.lock, JSON OpenAPI và Swagger UI là tài nguyên sinh tự động hoặc thư viện đóng gói. Hợp đồng HTTP và vai trò của các tài nguyên này có trong README.
