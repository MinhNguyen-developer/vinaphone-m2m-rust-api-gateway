# Chú giải src/operations/sim_codes.rs

Quản lý mã SIM, đồng bộ tham chiếu liên quan và đọc SIM theo mã.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/operations/sim_codes.rs)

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
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::get,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 17 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 18 | <code>use sqlx::PgConnection;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 19 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 20 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 21 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-codes", get(list).post(create))</code> | Gắn HTTP `GET` tại `/sim-codes` với handler `list`. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-codes/{id}", get(detail).patch(update).delete(remove))</code> | Gắn HTTP `GET` tại `/sim-codes/{id}` với handler `detail`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-codes/{id}/sims", get(sim_ids))</code> | Gắn HTTP `GET` tại `/sim-codes/{id}/sims` với handler `sim_ids`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-codes/{id}/sims-detail", get(sim_details))</code> | Gắn HTTP `GET` tại `/sim-codes/{id}/sims-detail` với handler `sim_details`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 27 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 28 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 29 | <code>const SIM_COUNT: &amp;str =</code> | Khai báo `const` `SIM_COUNT` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"(SELECT count(*) FROM sims s WHERE s.account_id = c.account_id AND s.sim_code_id = c.code)";</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 31 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 32 | <code>fn view_with_count() -&gt; String {</code> | Khai báo hàm `view_with_count`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let fields = views::sim_code("c");</code> | `let` gắn tên `fields` (tập trường được đọc, kiểm tra hoặc serialize) với kết quả biểu thức bên phải. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!("{fields} &#124;&#124; jsonb_build_object('_count', jsonb_build_object('sims', {SIM_COUNT}))")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 35 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 36 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 37 | <code>fn missing_code(id: &amp;str) -&gt; ApiError {</code> | Khai báo hàm `missing_code`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::not_found(format!("SimCode {id} không tồn tại"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 39 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 40 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 41 | <code>fn check_duplicate(error: sqlx::Error, code: &amp;str) -&gt; ApiError {</code> | Khai báo hàm `check_duplicate`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if error</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_database_error()</code> | Gọi phương thức `as_database_error` trên giá trị của dòng trước trong chuỗi xử lý. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;error&#124; error.is_unique_violation())</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::conflict(format!("Mã SIM \"{code}\" đã tồn tại"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error.into()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 50 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 51 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 52 | <code>async fn list(</code> | Khai báo hàm `list`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 56 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, None)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("sim_codes", "c", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(search) = common::query_string(&amp;query, "search")?.filter(&#124;value&#124; !value.is_empty())</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND c.code ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(search));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (field, direction) = common::single_sort(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;common::query_string(&amp;query, "sort")?.unwrap_or_default(),</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"code",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let order = match field {</code> | `let` gắn tên `order` với kết quả biểu thức bên phải. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"simCount" =&gt; SIM_COUNT,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"createdAt" =&gt; "c.created_at",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; "c.code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Dùng `matched` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;view_with_count(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"c",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{order} {direction}, c.id ASC"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Dùng `page` (trang hiện tại của kết quả) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Dùng `true` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 84 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 85 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 86 | <code>async fn detail(</code> | Khai báo hàm `detail`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 90 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = view_with_count();</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("SELECT {projection} FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2");</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let value = sqlx::query_scalar(&amp;sql)</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;raw_id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_code(&amp;raw_id))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(value))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 100 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 101 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 102 | <code>async fn sim_ids(</code> | Khai báo hàm `sim_ids`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 106 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = sqlx::query_scalar::&lt;_, Vec&lt;Uuid&gt;&gt;("SELECT ARRAY(SELECT s.id FROM sims s WHERE s.account_id = c.account_id AND s.sim_code_id = c.code ORDER BY s.id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2")</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(common::path_uuid(&amp;raw_id)?).fetch_optional(&amp;state.db).await?.ok_or_else(&#124;&#124; missing_code(&amp;raw_id))?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Đổi None thành lỗi bằng closure chỉ chạy khi cần. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({ "data": ids })))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 111 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 112 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 113 | <code>async fn sim_details(</code> | Khai báo hàm `sim_details`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 118 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = sqlx::query_scalar::&lt;_, String&gt;(</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT c.code FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;raw_id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_code(&amp;raw_id))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 20, None)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("sims", "s", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;matched.push(" AND s.sim_code_id = ").push_bind(code);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (field, direction) = common::single_sort(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;common::query_string(&amp;query, "sort")?.unwrap_or_default(),</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"phoneNumber",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let order = match field {</code> | `let` gắn tên `order` với kết quả biểu thức bên phải. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"usedMB" =&gt; "s.used_mb",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"status" =&gt; "s.status",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"firstUsedAt" =&gt; "s.first_used_at",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; "s.phone_number",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::object(</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"s",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("phoneNumber", "phone_number"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("usedMB", "used_mb"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("status", "status"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanName", "rating_plan_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[("firstUsedAt", "first_used_at")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched,</code> | Dùng `matched` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;projection,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"s",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{order} {direction}, s.id ASC"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page,</code> | Dùng `page` (trang hiện tại của kết quả) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Dùng `true` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 161 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 162 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 163 | <code>async fn create(</code> | Khai báo hàm `create`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 167 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = body.required_string("code", Some(50))?;</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if code.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("code should not be empty"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let description = body.string("description", None)?;</code> | `let` gắn tên `description` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = body.uuids("simIds")?;</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!(</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sim_codes AS c(id, account_id, code, description) VALUES ($1, $2, $3, $4) RETURNING {}",</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. Ứng dụng bind `$1`, `$2`, `$3`, `$4` lúc thực thi. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;views::sim_code("c")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | `let mut` gắn tên `transaction` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(description)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *transaction)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;error&#124; check_duplicate(error, code))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !ids.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET sim_code_id = $2 WHERE account_id = $1 AND id = ANY($3)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(result)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 197 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 198 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 199 | <code>async fn lock_code(</code> | Khai báo hàm `lock_code`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;connection: &amp;mut PgConnection,</code> | Trường hoặc tham số `connection` có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;raw_id: &amp;str,</code> | Trường hoặc tham số `raw_id` có kiểu `&str` là tham chiếu mượn để đọc. |
| 204 | <code>) -&gt; ApiResult&lt;String&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar(</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT c.code FROM sim_codes c WHERE c.account_id = $1 AND c.id = $2 FOR UPDATE",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(connection)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_code(raw_id))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 213 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 214 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 215 | <code>async fn update(</code> | Khai báo hàm `update`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 220 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = common::path_uuid(&amp;raw_id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let renamed = body</code> | `let` gắn tên `renamed` với kết quả biểu thức bên phải. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.string("code", Some(50))?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;code&#124; !code.is_empty());</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let description = body.string("description", None)?;</code> | `let` gắn tên `description` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = if body.has("simIds") {</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let ids = body.required_strings("simIds")?;</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ids.iter()</code> | Tạo iterator mượn các phần tử. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;id&#124; common::uuid_v4(id, "simIds"))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;ApiResult&lt;Vec&lt;_&gt;&gt;&gt;()?,</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | `let mut` gắn tên `transaction` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let original = lock_code(&amp;mut transaction, account.id, id, &amp;raw_id).await?;</code> | `let` gắn tên `original` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = renamed.unwrap_or(&amp;original);</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("UPDATE sim_codes c SET code = $3, description = CASE WHEN $4 THEN $5 ELSE c.description END</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE c.account_id = $1 AND c.id = $2 RETURNING {}", views::sim_code("c"));</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar(&amp;sql)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(code)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("description"))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(description)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *transaction)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;error&#124; check_duplicate(error, code))?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(ids) = ids {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// The composite FK cascades code renames. Replace membership using the current code.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE sims SET sim_code_id = CASE WHEN id = ANY($3) THEN $2 ELSE NULL END</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. Ứng dụng bind `$3`, `$2` lúc thực thi. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id = $1 AND (sim_code_id = $2 OR id = ANY($3))",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 264 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 265 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 266 | <code>async fn remove(</code> | Khai báo hàm `remove`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 270 | <code>) -&gt; ApiResult&lt;StatusCode&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = common::path_uuid(&amp;raw_id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | `let mut` gắn tên `transaction` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = lock_code(&amp;mut transaction, account.id, id, &amp;raw_id).await?;</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET sim_code_id = NULL WHERE account_id = $1 AND sim_code_id = $2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM sim_codes WHERE account_id = $1 AND id = $2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(StatusCode::NO_CONTENT)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 286 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
