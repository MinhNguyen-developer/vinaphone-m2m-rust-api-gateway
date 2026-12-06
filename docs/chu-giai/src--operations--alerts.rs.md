# Chú giải src/operations/alerts.rs

Quản lý điều kiện cảnh báo, ghép SIM phù hợp và ghi trạng thái đã kiểm tra.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/operations/alerts.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use super::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::{self, Body, Page},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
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
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::{get, patch, post},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 17 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 18 | <code>use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 19 | <code>use std::collections::HashSet;</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 20 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 21 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 22 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/alerts", get(list).post(create))</code> | Gắn HTTP `GET` tại `/alerts` với handler `list`. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/alerts/{id}", patch(update).delete(remove))</code> | Gắn HTTP `PATCH` tại `/alerts/{id}` với handler `update`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/alerts/{id}/toggle-active", patch(toggle))</code> | Gắn HTTP `PATCH` tại `/alerts/{id}/toggle-active` với handler `toggle`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/alerts/bulk-check-status", post(bulk_check_status))</code> | Gắn HTTP `POST` tại `/alerts/bulk-check-status` với handler `bulk_check_status`. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/alerts/triggered", get(triggered))</code> | Gắn HTTP `GET` tại `/alerts/triggered` với handler `triggered`. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/alerts/triggered/bulk-check", post(bulk_check))</code> | Gắn HTTP `POST` tại `/alerts/triggered/bulk-check` với handler `bulk_check`. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts/triggered/{simId}/{alertId}/check",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;patch(update_check),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 34 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 36 | <code>fn missing_alert(id: &amp;str) -&gt; ApiError {</code> | Khai báo hàm `missing_alert`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::not_found(format!("AlertConfig {id} không tồn tại"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 38 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 39 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 40 | <code>fn alert_targets(error: sqlx::Error) -&gt; ApiError {</code> | Khai báo hàm `alert_targets`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let constraint = error</code> | `let` gắn tên `constraint` với kết quả biểu thức bên phải. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_database_error()</code> | Gọi phương thức `as_database_error` trên giá trị của dòng trước trong chuỗi xử lý. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;error&#124; error.constraint());</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match constraint {</code> | Phân nhánh theo pattern của giá trị. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some("alert_configs_account_id_sim_id_fkey") =&gt; ApiError::bad("SIM không tồn tại"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some("alert_configs_account_id_group_id_fkey") =&gt; ApiError::bad("Nhóm không tồn tại"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; error.into(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 49 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 50 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 51 | <code>fn status_value(status: Option&lt;i32&gt;) -&gt; ApiResult&lt;Option&lt;i32&gt;&gt; {</code> | Khai báo hàm `status_value`. Phần sau -> là kiểu kết quả `ApiResult<Option<i32>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if status.is_some_and(&#124;status&#124; !(1..=2).contains(&amp;status)) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm điều kiện chỉ khi Option chứa Some. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("status must be 1 or 2"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(status)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 56 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 57 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 58 | <code>async fn list(</code> | Khai báo hàm `list`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 62 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 20, None)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("alert_configs", "a", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(label) = common::query_string(&amp;query, "label")?.filter(&#124;value&#124; !value.is_empty()) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND a.label ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(label));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(status) = status_value(common::query_int(&amp;query, "status")?)? {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.push(" AND a.status = ").push_bind(status);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::alert("a", false);</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;projection,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"a",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"a.created_at DESC, a.id ASC",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Đưa tên `page` từ nhóm use vào scope của file. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false,</code> | Đưa tên `false` từ nhóm use vào scope của file. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 84 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 85 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 86 | <code>async fn create(</code> | Khai báo hàm `create`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 90 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let label = body.required_string("label", Some(200))?;</code> | `let` gắn tên `label` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let threshold = body</code> | `let` gắn tên `threshold` với kết quả biểu thức bên phải. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.int("thresholdMB")?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;value&#124; *value &gt;= 1)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("thresholdMB must be a positive integer"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::alert("a", true);</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("INSERT INTO alert_configs AS a (id, account_id, label, threshold_mb, sim_id, group_id, product_code, rating_plan_id, sim_code_label, status)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING {projection}");</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6`, `$7`, `$8`, `$9`, `$10` lúc thực thi. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(label)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(threshold)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.uuid("simId")?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.uuid("groupId")?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.string("productCode", Some(50))?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.int("ratingPlanId")?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.string("simCodeLabel", Some(50))?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(status_value(body.int("status")?)?.unwrap_or(1))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;state.db)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(alert_targets)?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(result)))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 114 | <code>}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 115 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 116 | <code>async fn update(</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 121 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = common::path_uuid(&amp;raw_id)?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let label = body.string("label", Some(200))?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let threshold = body.int("thresholdMB")?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = status_value(body.int("status")?)?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if body.has("label") &amp;&amp; label.is_none() {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("label must be a string"));</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if body.has("thresholdMB") &amp;&amp; threshold.is_none_or(&#124;value&#124; value &lt; 1) {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("thresholdMB must be a positive integer"));</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if body.has("status") &amp;&amp; status.is_none() {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("status must be 1 or 2"));</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::alert("a", true);</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("UPDATE alert_configs a SET label = coalesce($3, a.label), threshold_mb = coalesce($4, a.threshold_mb),</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_id = CASE WHEN $5 THEN $6 ELSE a.sim_id END, group_id = CASE WHEN $7 THEN $8 ELSE a.group_id END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;product_code = CASE WHEN $9 THEN $10 ELSE a.product_code END, rating_plan_id = CASE WHEN $11 THEN $12 ELSE a.rating_plan_id END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_code_label = CASE WHEN $13 THEN $14 ELSE a.sim_code_label END, status = coalesce($15, a.status)</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE a.account_id = $1 AND a.id = $2 RETURNING {projection}");</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(label)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(threshold)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("simId"))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.uuid("simId")?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("groupId"))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.uuid("groupId")?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("productCode"))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.string("productCode", Some(50))?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("ratingPlanId"))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.int("ratingPlanId")?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("simCodeLabel"))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.string("simCodeLabel", Some(50))?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(status)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(alert_targets)?</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_alert(&amp;raw_id))?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 162 | <code>}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 163 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 164 | <code>async fn remove(</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 168 | <code>) -&gt; ApiResult&lt;StatusCode&gt; {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query("DELETE FROM alert_configs WHERE account_id = $1 AND id = $2")</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;raw_id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;state.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if result.rows_affected() == 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(missing_alert(&amp;raw_id));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(StatusCode::NO_CONTENT)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 178 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 179 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 180 | <code>async fn toggle(</code> | Khai báo hàm `toggle`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 184 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::alert("a", true);</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!(</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE alert_configs a SET status = CASE WHEN a.status = 1 THEN 2 ELSE 1 END</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE a.account_id = $1 AND a.id = $2 RETURNING {projection}"</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;raw_id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_alert(&amp;raw_id))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 197 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 198 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 199 | <code>async fn bulk_check_status(</code> | Khai báo hàm `bulk_check_status`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 203 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let values = body.required_strings("ids")?;</code> | `let` gắn tên `values` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if values.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("ids should not be empty"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids: Vec&lt;_&gt; = values</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; common::path_uuid(value))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;ApiResult&lt;_&gt;&gt;()?;</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query(</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE alert_configs SET status = 2 WHERE account_id = $1 AND id = ANY($2) AND status = 1",</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;state.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({ "checked": result.rows_affected(), "requested": ids.len() })),</code> | Lấy số hàng mà statement vừa sửa hoặc tạo. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 223 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 224 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 225 | <code>#[derive(Default)]</code> | Thuộc tính derive sinh phần cài các trait `Default` cho kiểu kế tiếp. |
| 226 | <code>struct TriggerFilter&lt;'a&gt; {</code> | Khai báo `struct` `TriggerFilter` để nhóm các trường hoặc phần tử thành một kiểu. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim_ids: Option&lt;&amp;'a [Uuid]&gt;,</code> | Trường hoặc tham số `sim_ids` có kiểu `Option<&'a [Uuid]>` cho phép có dữ liệu hoặc None. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;alert_label: Option&lt;&amp;'a str&gt;,</code> | Trường hoặc tham số `alert_label` có kiểu `Option<&'a str>` cho phép có dữ liệu hoặc None. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;group: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `group` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim_code: Option&lt;&amp;'a str&gt;,</code> | Trường hoặc tham số `sim_code` có kiểu `Option<&'a str>` cho phép có dữ liệu hoặc None. |
| 231 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 232 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 233 | <code>fn trigger_candidates&lt;'a&gt;(</code> | Khai báo hàm `trigger_candidates`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: &amp;mut QueryBuilder&lt;'a, Postgres&gt;,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `&mut QueryBuilder<'a, Postgres>` là borrow có quyền sửa. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;filter: &amp;TriggerFilter&lt;'a&gt;,</code> | Trường hoặc tham số `filter` có kiểu `&TriggerFilter<'a>` là tham chiếu mượn để đọc. |
| 237 | <code>) {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Đưa tên `query` từ nhóm use vào scope của file. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;" FROM sims s JOIN alert_configs a ON a.account_id = s.account_id AND a.status = 1</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.account_id = ",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(account)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;" AND s.used_mb &gt;= a.threshold_mb</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND (a.sim_id IS NULL OR a.sim_id = s.id)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND (nullif(a.product_code, '') IS NULL OR a.product_code = s.product_code)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND (nullif(a.rating_plan_id, 0) IS NULL OR a.rating_plan_id = s.rating_plan_id)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND (nullif(a.sim_code_label, '') IS NULL OR a.sim_code_label = s.sim_code_id)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND (a.group_id IS NULL OR EXISTS (SELECT 1 FROM sim_groups sg</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = a.group_id))",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(ids) = filter.sim_ids {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND s.id = ANY(").push_bind(ids).push(")");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(label) = filter.alert_label {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Đưa tên `query` từ nhóm use vào scope của file. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND a.label ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(label));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(id) = filter.group {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND EXISTS (SELECT 1 FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(id).push(")");</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(code) = filter.sim_code {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND s.sim_code_id = ").push_bind(code);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 268 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 269 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 270 | <code>async fn refresh_triggers(</code> | Khai báo hàm `refresh_triggers`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;connection: &amp;mut PgConnection,</code> | Trường hoặc tham số `connection` có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;filter: &amp;TriggerFilter&lt;'_&gt;,</code> | Trường hoặc tham số `filter` có kiểu `&TriggerFilter<'_>` là tham chiếu mượn để đọc. |
| 274 | <code>) -&gt; ApiResult&lt;u64&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut query = QueryBuilder::new(</code> | `let mut` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"WITH candidates AS MATERIALIZED (SELECT s.account_id, s.id AS sim_id, a.id AS alert_id",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;trigger_candidates(&amp;mut query, account, filter);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Inserts fill missing pairs. The update handles only unchecked legacy rows without a trigger timestamp.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query.push("), created AS (INSERT INTO alert_checks(id, account_id, sim_id, alert_id, triggered_at)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT gen_random_uuid(), t.account_id, t.sim_id, t.alert_id, statement_timestamp() AT TIME ZONE 'UTC' FROM candidates t</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id, sim_id, alert_id) DO NOTHING RETURNING id),</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;backfilled AS (UPDATE alert_checks c SET triggered_at = statement_timestamp() AT TIME ZONE 'UTC' FROM candidates t</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE c.account_id = t.account_id AND c.sim_id = t.sim_id AND c.alert_id = t.alert_id AND NOT c.checked AND c.triggered_at IS NULL RETURNING c.id)</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT count(*) FROM created");</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let created = query</code> | `let` gắn tên `created` với kết quả biểu thức bên phải. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build_query_scalar::&lt;i64&gt;()</code> | Gọi phương thức `build_query_scalar::<i64>` trên giá trị của dòng trước trong chuỗi xử lý. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(connection)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(created as u64)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Toán tử as chuyển kiểu số tường minh. |
| 291 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 292 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 293 | <code>/// Reconcile newly synced SIM usage with active alerts for the same account.</code> | Doc comment đi vào tài liệu Rust của mục bên cạnh. Dấu gạch chéo làm dòng có ý nghĩa tài liệu và không thêm lệnh runtime. |
| 294 | <code>pub async fn sync_triggered_alerts_by_sim_ids(</code> | Khai báo hàm `sync_triggered_alerts_by_sim_ids`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tính các cặp SIM và cảnh báo đạt điều kiện trong cùng tenant. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim_ids: &amp;[Uuid],</code> | Trường hoặc tham số `sim_ids` có kiểu `&[Uuid]` là tham chiếu mượn để đọc. |
| 298 | <code>) -&gt; ApiResult&lt;u64&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if sim_ids.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(0);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut connection = db.acquire().await?;</code> | `let mut` gắn tên `connection` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;refresh_triggers(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut connection,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Đưa tên `account` từ nhóm use vào scope của file. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;TriggerFilter {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_ids: Some(sim_ids),</code> | Trường hoặc tham số `sim_ids` có kiểu `Some(sim_ids)`. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..TriggerFilter::default()</code> | Gọi phương thức `.TriggerFilter::default` trên giá trị của dòng trước trong chuỗi xử lý. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 312 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 313 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 314 | <code>async fn triggered(</code> | Khai báo hàm `triggered`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 318 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let filter = TriggerFilter {</code> | `let` gắn tên `filter` với kết quả biểu thức bên phải. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;group: common::query_string(&amp;query, "groupId")?</code> | Gán `group` từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;id&#124; common::uuid_v4(id, "groupId"))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()?,</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_code: common::query_string(&amp;query, "simCodeLabel")?.filter(&#124;value&#124; !value.is_empty()),</code> | Gán `sim_code` từ biểu thức bên phải trong struct hoặc tham số có tên. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alert_label: common::query_string(&amp;query, "alertLabel")?.filter(&#124;value&#124; !value.is_empty()),</code> | Gán `alert_label` từ biểu thức bên phải trong struct hoặc tham số có tên. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_ids: None,</code> | Trường hoặc tham số `sim_ids` có kiểu `None`. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | `let mut` gắn tên `transaction` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;refresh_triggers(&amp;mut transaction, account.id, &amp;filter).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim = views::raw_sim("s");</code> | `let` gắn tên `sim` với kết quả biểu thức bên phải. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let groups = views::sim_groups("s", true);</code> | `let` gắn tên `groups` với kết quả biểu thức bên phải. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = views::sim_code_for_sim("s");</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert = views::alert("a", true);</code> | `let` gắn tên `alert` với kết quả biểu thức bên phải. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let triggered_at = views::utc_timestamp("c.triggered_at");</code> | `let` gắn tên `triggered_at` với kết quả biểu thức bên phải. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut query_builder = QueryBuilder::new(format!(</code> | `let mut` gắn tên `query_builder` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"WITH candidates AS (SELECT s.*, a.id AS selected_alert_id, {alert} AS alert"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;trigger_candidates(&amp;mut query_builder, account.id, &amp;filter);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query_builder.push(format!(") SELECT jsonb_build_object('sim', {sim} &#124;&#124; jsonb_build_object('simGroups', {groups}, 'simCode', {code}),</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'alert', s.alert, 'checked', false, 'triggeredAt', {triggered_at}) FROM candidates s</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;JOIN alert_checks c ON c.account_id = s.account_id AND c.sim_id = s.id AND c.alert_id = s.selected_alert_id</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE NOT c.checked ORDER BY "));</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut sort = common::query_string(&amp;query, "sort")?</code> | `let mut` gắn tên `sort` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default()</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.split(':');</code> | Tách chuỗi thành các phần theo dấu phân cách. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if sort.next() == Some("usedMB") {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let direction = if sort.next() == Some("asc") {</code> | `let` gắn tên `direction` với kết quả biểu thức bên phải. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ASC"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"DESC"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query_builder.push("s.used_mb ").push(direction).push(", ");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query_builder.push("s.selected_alert_id ASC, s.id ASC");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = query_builder</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build_query_scalar::&lt;Value&gt;()</code> | Gọi phương thức `build_query_scalar::<Value>` trên giá trị của dòng trước trong chuỗi xử lý. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;mut *transaction)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({ "total": rows.len(), "data": rows })))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 360 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 361 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 362 | <code>async fn bulk_check(</code> | Khai báo hàm `bulk_check`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 366 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let phone_numbers: Vec&lt;_&gt; = body</code> | `let` gắn tên `phone_numbers` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.required_strings("phoneNumbers")?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; value.trim().to_owned())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Cặp dấu thẳng bao đối số của closure. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;value&#124; !value.is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// The bulk endpoint keeps its legacy OR matching across direct, group, product and plan scopes.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = "WITH found AS MATERIALIZED (SELECT s.* FROM sims s WHERE s.account_id = $1 AND s.phone_number = ANY($2)),</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidates AS MATERIALIZED (SELECT s.account_id, s.id AS sim_id, s.phone_number, s.used_mb, a.id AS alert_id, a.label, a.threshold_mb,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ARRAY(SELECT g.name FROM sim_groups sg JOIN groups g ON g.account_id = sg.account_id AND g.id = sg.group_id</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND g.name &lt;&gt; '' ORDER BY g.id) AS group_names</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM found s JOIN alert_configs a ON a.account_id = s.account_id AND a.status = 1</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.used_mb &gt;= a.threshold_mb AND (</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(a.sim_id IS NULL AND a.group_id IS NULL AND nullif(a.product_code, '') IS NULL AND nullif(a.rating_plan_id, 0) IS NULL)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;OR a.sim_id = s.id OR nullif(a.product_code, '') = s.product_code OR nullif(a.rating_plan_id, 0) = s.rating_plan_id</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;OR EXISTS (SELECT 1 FROM sim_groups sg WHERE sg.account_id = s.account_id AND sg.sim_id = s.id AND sg.group_id = a.group_id))),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;saved AS (INSERT INTO alert_checks(id, account_id, sim_id, alert_id, checked, triggered_at, checked_at, checked_by)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT gen_random_uuid(), t.account_id, t.sim_id, t.alert_id, true, statement_timestamp() AT TIME ZONE 'UTC', statement_timestamp() AT TIME ZONE 'UTC', $3</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$3` lúc thực thi. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM candidates t ORDER BY t.sim_id, t.alert_id</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id, sim_id, alert_id) DO UPDATE SET checked = true, checked_at = excluded.checked_at, checked_by = excluded.checked_by</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RETURNING account_id, sim_id, alert_id)</code> | Trả dữ liệu từ các hàng vừa thêm, sửa hoặc xóa. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT ARRAY(SELECT c.phone_number FROM found c), ARRAY(SELECT jsonb_build_object(</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'phoneNumber',t.phone_number,'usedMB',t.used_mb,'alertLabel',t.label,'thresholdMB',t.threshold_mb,'groupNames',t.group_names)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM candidates t JOIN saved c ON c.account_id = t.account_id AND c.sim_id = t.sim_id AND c.alert_id = t.alert_id</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY t.sim_id, t.alert_id)";</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (found, results) = sqlx::query_as::&lt;_, (Vec&lt;String&gt;, Vec&lt;Value&gt;)&gt;(sql)</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;phone_numbers)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;account.email)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;state.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let found: HashSet&lt;_&gt; = found.into_iter().collect();</code> | `let` gắn tên `found` với kết quả biểu thức bên phải. Kiểu được khai báo là `HashSet<_>`. Tạo iterator từ giá trị được chuyển ownership. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let missing: Vec&lt;_&gt; = phone_numbers</code> | `let` gắn tên `missing` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;phone&#124; !found.contains(phone))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({ "checked": results.len(), "notFound": missing.len(), "notFoundPhones": missing, "results": results }),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 409 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 410 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 411 | <code>async fn update_check(</code> | Khai báo hàm `update_check`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path((raw_sim, raw_alert)): Path&lt;(String, String)&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 416 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim_id = common::path_uuid(&amp;raw_sim)?;</code> | `let` gắn tên `sim_id` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert_id = common::path_uuid(&amp;raw_alert)?;</code> | `let` gắn tên `alert_id` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let checked = body.required_bool("checked")?;</code> | `let` gắn tên `checked` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | `let mut` gắn tên `transaction` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar::&lt;_, Uuid&gt;(</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT s.id FROM sims s WHERE s.account_id = $1 AND s.id = $2 FOR KEY SHARE",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sim_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *transaction)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(format!("SIM {raw_sim} không tồn tại")))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar::&lt;_, Uuid&gt;(</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT a.id FROM alert_configs a WHERE a.account_id = $1 AND a.id = $2 FOR KEY SHARE",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(alert_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *transaction)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_alert(&amp;raw_alert))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::alert_check("c");</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("INSERT INTO alert_checks AS c(id, account_id, sim_id, alert_id, checked, triggered_at, checked_at, checked_by)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,statement_timestamp() AT TIME ZONE 'UTC',</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5` lúc thực thi. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CASE WHEN $5 THEN statement_timestamp() AT TIME ZONE 'UTC' ELSE NULL END, $6)</code> | Chọn giá trị SQL theo điều kiện. Ứng dụng bind `$5`, `$6` lúc thực thi. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id, sim_id, alert_id) DO UPDATE SET checked = excluded.checked,</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;checked_at = excluded.checked_at, checked_by = excluded.checked_by RETURNING {projection}");</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(sim_id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(alert_id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(checked)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(checked.then_some(account.email))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *transaction)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 454 | <code>}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
