# Chú giải src/operations/catalogs.rs

Đọc danh mục gói cước, nhóm VinaPhone, hợp đồng, cấu trúc SIM chủ và lịch sử dùng data.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/operations/catalogs.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use super::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::{self, Page},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;views,</code> | Đưa tên `views` từ nhóm use vào scope của file. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::Account,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query::Params,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 10 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 11 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{Path, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::StatusCode,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::{IntoResponse, Response},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::get,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 17 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 18 | <code>use chrono::{Duration, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 19 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 20 | <code>use sqlx::QueryBuilder;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 21 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 22 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/master-sims", get(master_sims))</code> | Gắn HTTP `GET` tại `/master-sims` với handler `master_sims`. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/master-sims/{code}/members", get(master_members))</code> | Gắn HTTP `GET` tại `/master-sims/{code}/members` với handler `master_members`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sims/{phoneNumber}/usage-history", get(usage_history))</code> | Gắn HTTP `GET` tại `/sims/{phoneNumber}/usage-history` với handler `usage_history`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/rating-plans", get(rating_plans))</code> | Gắn HTTP `GET` tại `/rating-plans` với handler `rating_plans`. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/rating-plans/{id}", get(rating_plan))</code> | Gắn HTTP `GET` tại `/rating-plans/{id}` với handler `rating_plan`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-group", get(sim_group_catalog))</code> | Gắn HTTP `GET` tại `/sim-group` với handler `sim_group_catalog`. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/contracts", get(contracts))</code> | Gắn HTTP `GET` tại `/contracts` với handler `contracts`. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/contracts/{id}", get(contract))</code> | Gắn HTTP `GET` tại `/contracts/{id}` với handler `contract`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/statistics/overview", get(overview))</code> | Gắn HTTP `GET` tại `/statistics/overview` với handler `overview`. |
| 33 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 34 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 35 | <code>async fn master_sims(</code> | Khai báo hàm `master_sims`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 39 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, Some(200))?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let month = common::query_string(&amp;query, "month")?</code> | `let` gắn tên `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(str::to_owned)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; {</code> | || mở closure không nhận đối số. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Utc::now() + Duration::hours(7))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.format("%Y-%m")</code> | Gọi phương thức `format` trên giá trị của dòng trước trong chuỗi xử lý. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_string()</code> | Tạo String từ dạng hiển thị của giá trị. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !common::month_valid(&amp;month) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("month must be in format YYYY-MM"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = QueryBuilder::new("WITH ordering_month AS (SELECT ");</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;matched.push_bind(month).push("::char(7) AS month), matched AS NOT MATERIALIZED (SELECT s.* FROM sims s WHERE s.account_id = ")</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(account.id).push(" AND s.sog_is_owner = true");</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(id) = common::query_int(&amp;query, "ratingPlanId")?.filter(&#124;id&#124; *id != 0) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.push(" AND s.rating_plan_id = ").push_bind(id);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (field, column) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("msisdn", "s.phone_number"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("imsi", "s.imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("contractCode", "s.contract_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(value) = common::query_string(&amp;query, field)?.filter(&#124;value&#124; !value.is_empty())</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(column)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(value));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(term) = common::query_string(&amp;query, "search")?.filter(&#124;value&#124; !value.is_empty()) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let term = common::like(term);</code> | `let` gắn tên `term` với kết quả biểu thức bên phải. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND (s.phone_number ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(term.clone())</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" OR s.imsi ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(term.clone())</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" OR s.internal_imsi ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(term)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(")");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_id = common::query_string(&amp;query, "groupId")?</code> | `let` gắn tên `group_id` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; common::uuid_v4(value, "groupId"))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()?;</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_name = common::query_string(&amp;query, "groupName")?.filter(&#124;value&#124; !value.is_empty());</code> | `let` gắn tên `group_name` với kết quả biểu thức bên phải. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if group_id.is_some() &#124;&#124; group_name.is_some() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.push(" AND EXISTS (SELECT 1 FROM sim_groups sg JOIN groups g ON g.account_id = sg.account_id AND g.id = sg.group_id</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = s.account_id AND sg.sim_id = s.id");</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(id) = group_id {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.push(" AND g.id = ").push_bind(id);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(name) = group_name {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND g.name ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(name));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.push(")");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Missing or invalid monthly usage/quota must sort after known values in both directions.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let valid_quota = "u.data_used_mb &gt;= 0 AND u.data_used_mb &lt; 'Infinity'::double precision AND u.total_data &gt;= 0";</code> | `let` gắn tên `valid_quota` với kết quả biểu thức bên phải. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let current_used = format!("CASE WHEN {valid_quota} THEN u.data_used_mb END");</code> | `let` gắn tên `current_used` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let remaining = format!(</code> | `let` gắn tên `remaining` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"CASE WHEN {valid_quota} THEN round((u.total_data - u.data_used_mb)::numeric, 2) END"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let fields = [</code> | `let` gắn tên `fields` (tập trường được đọc, kiểm tra hoặc serialize) với kết quả biểu thức bên phải. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("phoneNumber", "s.phone_number"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("imsi", "s.imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("internalImsi", "s.internal_imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanName", "s.rating_plan_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("usedMB", "s.used_mb"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("contractCode", "s.contract_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"simGroups",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"(SELECT count(*) FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id)",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("currentUsedMB", &amp;current_used),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("remainingMB", &amp;remaining),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut order = common::sort_parts(</code> | `let mut` gắn tên `order` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;common::query_string(&amp;query, "sort")?,</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;fields,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;["currentUsedMB", "remainingMB"],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;order.push("s.phone_number ASC, s.id ASC".to_owned());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim = views::raw_sim("s");</code> | `let` gắn tên `sim` với kết quả biểu thức bên phải. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let usage = views::usage_for_sim("s", true);</code> | `let` gắn tên `usage` với kết quả biểu thức bên phải. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let groups = views::sim_groups("s", true);</code> | `let` gắn tên `groups` với kết quả biểu thức bên phải. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection =</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("{sim} &#124;&#124; jsonb_build_object('monthlyDataUsages', {usage}, 'simGroups', {groups})");</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(&amp;state.db, matched, &amp;projection,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"s LEFT JOIN monthly_data_usage u ON u.account_id = s.account_id AND u.msisdn = s.phone_number AND u.month = (SELECT month FROM ordering_month)",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;order.join(", "), page, true).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 133 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 134 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 135 | <code>async fn master_members(</code> | Khai báo hàm `master_members`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(code): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 140 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let found = sqlx::query_scalar::&lt;_, bool&gt;(</code> | `let` gắn tên `found` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT EXISTS(SELECT 1 FROM master_sims m WHERE m.account_id = $1 AND m.code = $2)",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;state.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !found {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::not_found(format!("SIM chủ {code} không tồn tại")));</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, None)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("sims", "s", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;matched.push(" AND s.master_sim_code = ").push_bind(code);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;views::raw_sim("s"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"s",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"s.id ASC",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Đưa tên `page` từ nhóm use vào scope của file. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Đưa tên `true` từ nhóm use vào scope của file. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 164 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 165 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 166 | <code>async fn usage_history(</code> | Khai báo hàm `usage_history`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(phone): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 171 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Each boundary is optional and contributes its own comparison.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let from = common::query_string(&amp;query, "fromMonth")?.filter(&#124;value&#124; !value.is_empty());</code> | `let` gắn tên `from` với kết quả biểu thức bên phải. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let to = common::query_string(&amp;query, "toMonth")?.filter(&#124;value&#124; !value.is_empty());</code> | `let` gắn tên `to` với kết quả biểu thức bên phải. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let usage = views::usage("u", true);</code> | `let` gắn tên `usage` với kết quả biểu thức bên phải. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("SELECT jsonb_build_object('phoneNumber', s.phone_number, 'imsi', s.imsi,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'history', ARRAY(SELECT {usage} FROM monthly_data_usage u WHERE u.account_id = s.account_id AND u.msisdn = s.phone_number</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND ($3::text IS NULL OR u.month &gt;= $3) AND ($4::text IS NULL OR u.month &lt;= $4) ORDER BY u.month))</code> | Bổ sung điều kiện SQL phải đồng thời đúng. Ứng dụng bind `$3`, `$3`, `$4`, `$4` lúc thực thi. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM sims s WHERE s.account_id = $1 AND s.phone_number = $2");</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;phone)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(from)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(to)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(format!("SIM {phone} không tồn tại")))?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 189 | <code>}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 190 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 191 | <code>fn rating_plan_projection() -&gt; String {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;views::object(</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"p",</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanId", "rating_plan_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("code", "code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("name", "name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[("syncedAt", "synced_at")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 203 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 204 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 205 | <code>async fn rating_plans(</code> | Khai báo hàm `rating_plans`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 209 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, Some(1000))?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("rating_plans", "p", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(search) = common::query_string(&amp;query, "search")?.filter(&#124;value&#124; !value.is_empty())</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND p.name ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(search));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;rating_plan_projection(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"p",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"p.id ASC",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Đưa tên `page` từ nhóm use vào scope của file. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Đưa tên `true` từ nhóm use vào scope của file. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 228 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 229 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 230 | <code>async fn rating_plan(</code> | Khai báo hàm `rating_plan`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 234 | <code>) -&gt; ApiResult&lt;Response&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = id</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.parse::&lt;i32&gt;()</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("id must be an integer"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = rating_plan_projection();</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!(</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT {projection} FROM rating_plans p WHERE p.account_id = $1 AND p.rating_plan_id = $2"</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar::&lt;_, Value&gt;(&amp;sql)</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(match result {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(plan) =&gt; Json(plan).into_response(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; StatusCode::OK.into_response(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 251 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 252 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 253 | <code>async fn sim_group_catalog(</code> | Khai báo hàm `sim_group_catalog`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 257 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, Some(200))?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched(r#""GroupSim""#, "g", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(search) = common::query_string(&amp;query, "search")?.filter(&#124;value&#124; !value.is_empty())</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND g.name ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(search));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::object(</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"g",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("groupId", "group_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("name", "name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("groupKey", "group_key"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;projection,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"g",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"g.id ASC",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Đưa tên `page` từ nhóm use vào scope của file. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false,</code> | Đưa tên `false` từ nhóm use vào scope của file. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 287 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 288 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 289 | <code>const CONTRACT_FIELDS: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `CONTRACT_FIELDS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractId", "contract_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractCode", "contract_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractor", "contractor"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("customerName", "customer_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("centerCode", "center_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("customerCode", "customer_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contactPhone", "contact_phone"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contactAddress", "contact_address"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("paymentName", "payment_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("paymentAddress", "payment_address"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("routeCode", "route_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 303 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 304 | <code>const CONTRACT_DATES: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `CONTRACT_DATES` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractDate", "contract_date"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("syncedAt", "synced_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("birthday", "birthday"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 308 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 309 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 310 | <code>fn contract_projection(populate: &amp;[&amp;str]) -&gt; ApiResult&lt;String&gt; {</code> | Khai báo hàm `contract_projection`. Phần sau -> là kiểu kết quả `ApiResult<String>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if populate.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(views::object("c", CONTRACT_FIELDS, CONTRACT_DATES));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut expressions = Vec::new();</code> | `let mut` gắn tên `expressions` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for field in populate {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some((key, column)) = CONTRACT_FIELDS.iter().find(&#124;(key, _)&#124; key == field) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Tạo iterator mượn các phần tử. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expressions.push(format!("'{key}', c.{column}"));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if let Some((key, column)) = CONTRACT_DATES.iter().find(&#124;(key, _)&#124; key == field) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Tạo iterator mượn các phần tử. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expressions.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"'{key}', {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;views::utc_timestamp(&amp;format!("c.{column}"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match *field {</code> | Phân nhánh theo pattern của giá trị. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sims" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// This Prisma junction has no account_id column. Verify the tenant on both ends.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let sim = views::raw_sim("s");</code> | `let` gắn tên `sim` với kết quả biểu thức bên phải. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expressions.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;r#"'sims', ARRAY(SELECT {sim} FROM "_ContractSims" link</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;JOIN sims s ON s.id = link."B" AND s.account_id = c.account_id</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE link."A" = c.id ORDER BY s.id)"#</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"customer" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let customer = views::object(</code> | `let` gắn tên `customer` với kết quả biểu thức bên phải. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"customer",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("customerName", "customer_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("customerCode", "customer_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[("syncedAt", "synced_at")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expressions.push(format!("'customer', (SELECT {customer} FROM customers customer</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE customer.account_id = c.account_id AND customer.customer_code = c.customer_code)"));</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; return Err(ApiError::bad("Unknown contract populate field")),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(format!("jsonb_build_object({})", expressions.join(", ")))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 353 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 354 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 355 | <code>async fn contracts(</code> | Khai báo hàm `contracts`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 359 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, Some(200))?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("contracts", "c", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(code) = common::query_string(&amp;query, "contractCode")? {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND c.contract_code ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(code));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sort = common::query_string(&amp;query, "sort")?;</code> | `let` gắn tên `sort` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::check_sort_shape(sort, true)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut order = common::sort_parts(sort, &amp;[("contractCode", "c.contract_code")], &amp;[]);</code> | `let mut` gắn tên `order` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;order.push("c.id ASC".to_owned());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let populate: Vec&lt;_&gt; = query</code> | `let` gắn tên `populate` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.values("populate")</code> | Gọi phương thức `values` trên giá trị của dòng trước trong chuỗi xử lý. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chain(query.values("populate[]"))</code> | Gọi phương thức `chain` trên giá trị của dòng trước trong chuỗi xử lý. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;contract_projection(&amp;populate)?,</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"c",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;order.join(", "),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Đưa tên `page` từ nhóm use vào scope của file. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Đưa tên `true` từ nhóm use vào scope của file. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 385 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 386 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 387 | <code>async fn contract(</code> | Khai báo hàm `contract`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 391 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = contract_projection(&amp;[])?;</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("SELECT {projection} FROM contracts c WHERE c.account_id = $1 AND c.id = $2");</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar::&lt;_, Value&gt;(&amp;sql)</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({ "data": result })))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 400 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 401 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 402 | <code>async fn overview(State(state): State&lt;AppState&gt;, account: Account) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `overview`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Each target set is unique so overlapping rules cannot multiply SIMs in the counts.</code> | Chú thích nêu điều kiện để mỗi SIM xuất hiện tối đa một lần sau khi ghép, kể cả khi nhiều cảnh báo cùng khớp. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar::&lt;_, Value&gt;(</code> | Tạo truy vấn SQLx đọc cột duy nhất có kiểu Value, vì PostgreSQL sẽ trả về một object JSON. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;r"</code> | Mở raw string chứa SQL trên nhiều dòng. Rust đưa dấu nháy và khoảng trắng bên trong tới PostgreSQL. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WITH active_alerts AS (</code> | WITH khai báo active_alerts để các phần bên dưới dùng chung danh sách cảnh báo đang hoạt động. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT sim_id, group_id, product_code</code> | Giữ ba đích mà cảnh báo có thể nhắm tới, gồm SIM, nhóm và mã sản phẩm. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM alert_configs</code> | Đọc điều kiện đã lưu từ bảng alert_configs. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id = $1 AND status = 1</code> | Chỉ lấy cấu hình hoạt động có status bằng 1 của tài khoản đã xác thực. Giá trị tài khoản xuất hiện dưới dạng tham số $1. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng truy vấn tạo active_alerts rồi tiếp tục khai báo tập kết quả kế tiếp. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alerted_sim_ids AS (</code> | Tạo tập UUID của những SIM được chỉ định trực tiếp hoặc thuộc nhóm đã cấu hình. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT sim_id FROM active_alerts WHERE sim_id IS NOT NULL</code> | Lấy UUID được gắn trực tiếp với cảnh báo. IS NOT NULL bỏ các cảnh báo dành cho mã sản phẩm hoặc nhóm. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UNION</code> | UNION ghép hai tập UUID và tự bỏ trùng, kể cả khi một SIM đồng thời khớp cảnh báo trực tiếp và cảnh báo nhóm. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT sg.sim_id</code> | Lấy UUID thuê bao trong nhóm có cảnh báo. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM sim_groups sg</code> | Đọc bảng thành viên nhóm và đặt bí danh ngắn sg. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;JOIN active_alerts a ON a.group_id = sg.group_id</code> | Ghép từng thành viên với cấu hình có cùng mã nhóm. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = $1</code> | Kiểm luôn tài khoản ở bảng thành viên để phép ghép giữ đúng ranh giới dữ liệu. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Kết thúc tập alerted_sim_ids đã được loại trùng. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alerted_products AS (</code> | Khai báo tập mã sản phẩm có cảnh báo hoạt động. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT DISTINCT product_code</code> | DISTINCT giữ một hàng cho mỗi mã sản phẩm để một SIM có nhiều cảnh báo cùng mã vẫn chỉ tạo một hàng khi ghép. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM active_alerts</code> | Mã sản phẩm được lấy từ tập cảnh báo hoạt động đã giới hạn tài khoản. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE product_code IS NOT NULL</code> | Bỏ dòng thiếu mã sản phẩm. Hai tập SIM và nhóm vẫn xử lý những cấu hình có đích tương ứng. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng CTE cuối để bắt đầu truy vấn tổng hợp. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT jsonb_build_object(</code> | jsonb_build_object nhận các cặp khóa, giá trị và trả đúng một cột JSONB. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'totalSims', count(*),</code> | Đếm toàn bộ SIM của tài khoản dù có cảnh báo hay không. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'newSims', count(*) FILTER (WHERE s.status = 1),</code> | FILTER giới hạn phần đếm này vào SIM có trạng thái Mới. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'needConfirmationSims', count(*) FILTER (WHERE s.status = 2),</code> | Đếm SIM chờ xác nhận ở trạng thái 2. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'confirmedSims', count(*) FILTER (WHERE s.status = 3),</code> | Đếm SIM đã xác nhận ở trạng thái 3. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'simsWithAlert', count(*) FILTER (</code> | Mở điều kiện đếm các SIM nằm trong ít nhất một tập cảnh báo. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE a.sim_id IS NOT NULL OR p.product_code IS NOT NULL</code> | Chỉ cần có UUID khớp cảnh báo trực tiếp hoặc nhóm, hoặc có mã sản phẩm khớp, phép đếm tăng một lần. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng điều kiện FILTER của simsWithAlert. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng lời gọi jsonb_build_object sau khi điền đủ năm trường. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM sims s</code> | Dùng sims làm tập dữ liệu chính. Bí danh s được dùng trong các cột và điều kiện bên trên. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LEFT JOIN alerted_sim_ids a ON a.sim_id = s.id</code> | LEFT JOIN giữ cả những SIM không khớp trong tập UUID cảnh báo. Tập UUID là duy nhất nên một SIM không bị lặp. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LEFT JOIN alerted_products p ON p.product_code = s.product_code</code> | Ghép một lần theo mã sản phẩm. Sản phẩm thiếu cảnh báo vẫn giữ nguyên hàng SIM, với cột bên phải bằng NULL. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.account_id = $1</code> | Chỉ tính SIM của account lấy từ JWT. Cùng tham số $1 đã giới hạn cảnh báo và thành viên nhóm. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;",</code> | Kết thúc chuỗi SQL. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Kết thúc lời gọi tạo truy vấn và chuẩn bị gắn giá trị. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Gắn UUID tài khoản vào $1 mà không ghép trực tiếp UUID vào chuỗi SQL. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;state.db)</code> | Lấy một hàng tổng hợp từ pool PostgreSQL. COUNT vẫn trả 0 nếu tài khoản chưa có SIM. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Chờ truy vấn và trả lỗi sớm bằng ? nếu kết nối hoặc thực thi thất bại. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Bọc object tổng hợp bằng Json để Axum trả năm trường hiện có cho client. |
| 443 | <code>}</code> | Kết thúc handler overview. |
