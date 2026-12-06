# Chú giải src/operations/groups.rs

Thay đổi nhóm người dùng và thành viên trong giao dịch có kiểm tra tenant.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/operations/groups.rs)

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
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::{get, patch},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 17 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 18 | <code>use sqlx::PgConnection;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 19 | <code>use std::collections::HashSet;</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 20 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 21 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 22 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/groups", get(list).post(create))</code> | Gắn HTTP `GET` tại `/groups` với handler `list`. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/groups/all", get(all_groups))</code> | Gắn HTTP `GET` tại `/groups/all` với handler `all_groups`. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/groups/{id}/sims", get(sim_ids))</code> | Gắn HTTP `GET` tại `/groups/{id}/sims` với handler `sim_ids`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/groups/{id}", patch(update).delete(remove))</code> | Gắn HTTP `PATCH` tại `/groups/{id}` với handler `update`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 28 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 29 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 30 | <code>async fn list(</code> | Khai báo hàm `list`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query: Params,</code> | Trường hoặc tham số `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) có kiểu `Params`. |
| 34 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::parse(&amp;query, 50, Some(200))?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = common::matched("groups", "g", account.id);</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(search) = common::query_string(&amp;query, "search")?.filter(&#124;value&#124; !value.is_empty())</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched</code> | Đưa tên `matched` từ nhóm use vào scope của file. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND g.name ILIKE ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(common::like(search));</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (field, direction) = common::single_sort(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;common::query_string(&amp;query, "sort")?.unwrap_or_default(),</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let order = match field {</code> | `let` gắn tên `order` với kết quả biểu thức bên phải. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"name" =&gt; format!("g.name {direction}, g.id ASC"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"createdAt" =&gt; format!("g.created_at {direction}, g.id ASC"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"totalUsedMB" =&gt; format!("totals.total_used {direction}, g.id ASC"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; "g.created_at DESC, g.id ASC".into(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let created = views::utc_timestamp("g.created_at");</code> | `let` gắn tên `created` với kết quả biểu thức bên phải. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = format!(</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"jsonb_build_object('id', g.id, 'name',g.name, 'description', coalesce(g.description, ''),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'createdAt', {created}, 'simCount', totals.sim_count, 'totalUsedMB', totals.total_used)"</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;common::paginate(&amp;state.db, matched, &amp;projection,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"g CROSS JOIN LATERAL (SELECT count(*) AS sim_count, coalesce(sum(s.used_mb), 0) AS total_used</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM sim_groups sg JOIN sims s ON s.account_id = sg.account_id AND s.id = sg.sim_id</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = g.account_id AND sg.group_id = g.id) totals",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;order, page, true).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 63 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 64 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 65 | <code>async fn all_groups(State(state): State&lt;AppState&gt;, account: Account) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `all_groups`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let projection = views::group("g");</code> | `let` gắn tên `projection` với kết quả biểu thức bên phải. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("SELECT {projection} FROM groups g WHERE g.account_id = $1 ORDER BY g.id");</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let data = sqlx::query_scalar::&lt;_, Value&gt;(&amp;sql)</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;state.db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({ "data": data })))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 73 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 74 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 75 | <code>fn missing_group(id: &amp;str) -&gt; ApiError {</code> | Khai báo hàm `missing_group`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::not_found(format!("Nhóm {id} không tồn tại"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 77 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 78 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 79 | <code>async fn sim_ids(</code> | Khai báo hàm `sim_ids`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 83 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let data = sqlx::query_scalar::&lt;_, Vec&lt;Uuid&gt;&gt;(</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT ARRAY(SELECT sg.sim_id FROM sim_groups sg</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = g.account_id AND sg.group_id = g.id ORDER BY sg.sim_id)</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM groups g WHERE g.account_id = $1 AND g.id = $2",</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;raw_id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; missing_group(&amp;raw_id))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({ "data": data })))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 95 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 96 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 97 | <code>async fn resolve_members(</code> | Khai báo hàm `resolve_members`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;connection: &amp;mut PgConnection,</code> | Trường hoặc tham số `connection` có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: &amp;Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `&Body` là tham chiếu mượn để đọc. |
| 101 | <code>) -&gt; ApiResult&lt;Vec&lt;Uuid&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let requested = body.uuids("simIds")?;</code> | `let` gắn tên `requested` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut seen = HashSet::new();</code> | `let mut` gắn tên `seen` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut ids: Vec&lt;_&gt; = requested</code> | `let mut` gắn tên `ids` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;id&#124; seen.insert(*id))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !ids.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let existing: HashSet&lt;_&gt; = sqlx::query_scalar::&lt;_, Uuid&gt;(</code> | `let` gắn tên `existing` với kết quả biểu thức bên phải. Kiểu được khai báo là `HashSet<_>`. Tạo truy vấn trả về một cột mỗi hàng. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT s.id FROM sims s WHERE s.account_id = $1 AND s.id = ANY($2) FOR KEY SHARE",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;mut *connection)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let missing: Vec&lt;_&gt; = ids</code> | `let` gắn tên `missing` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;id&#124; !existing.contains(id))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Uuid::to_string)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !missing.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không tìm thấy SIM theo ID: {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;missing.join(", ")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut unique = HashSet::new();</code> | `let mut` gắn tên `unique` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let identifiers: Vec&lt;_&gt; = body</code> | `let` gắn tên `identifiers` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.strings("simIdentifiers")?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default()</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; value.trim().to_owned())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Cặp dấu thẳng bao đối số của closure. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;value&#124; !value.is_empty() &amp;&amp; unique.insert(value.clone()))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Ghi mục mới theo khóa hoặc vị trí vào collection. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !identifiers.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let rows = sqlx::query_as::&lt;_, (Uuid, String, Option&lt;String&gt;)&gt;("SELECT s.id, s.phone_number, s.internal_imsi FROM sims s</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.account_id = $1 AND (s.phone_number = ANY($2) OR s.internal_imsi = ANY($2)) FOR KEY SHARE")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$2` lúc thực thi. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(&amp;identifiers).fetch_all(&amp;mut *connection).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut matched = HashSet::new();</code> | `let mut` gắn tên `matched` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (id, phone, imsi) in rows {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.insert(phone);</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matched.extend(imsi);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if seen.insert(id) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ids.push(id);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let missing: Vec&lt;_&gt; = identifiers</code> | `let` gắn tên `missing` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;value&#124; !matched.contains(*value))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(String::as_str)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !missing.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không tìm thấy SIM theo số điện thoại hoặc IMSI nội bộ: {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;missing.join(", ")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(ids)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 163 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 164 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 165 | <code>async fn insert_members(</code> | Khai báo hàm `insert_members`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;connection: &amp;mut PgConnection,</code> | Trường hoặc tham số `connection` có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;group_id: Uuid,</code> | Trường hoặc tham số `group_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ids: &amp;[Uuid],</code> | Trường hoặc tham số `ids` có kiểu `&[Uuid]` là tham chiếu mượn để đọc. |
| 170 | <code>) -&gt; ApiResult&lt;()&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sim_groups(account_id, group_id, sim_id)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT $1, $2, s.id FROM sims s WHERE s.account_id = $1 AND s.id = ANY($3)</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$1`, `$3` lúc thực thi. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id, sim_id, group_id) DO NOTHING",</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(group_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(connection)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 182 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 183 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 184 | <code>async fn saved_group(connection: &amp;mut PgConnection, account: Uuid, id: Uuid) -&gt; ApiResult&lt;Value&gt; {</code> | Khai báo hàm `saved_group`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Value>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let created = views::utc_timestamp("g.created_at");</code> | `let` gắn tên `created` với kết quả biểu thức bên phải. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("SELECT jsonb_build_object('id', g.id, 'name', g.name, 'description', coalesce(g.description, ''),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'createdAt', {created}, 'simCount', (SELECT count(*) FROM sim_groups sg WHERE sg.account_id = g.account_id AND sg.group_id = g.id))</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM groups g WHERE g.account_id = $1 AND g.id = $2");</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(sqlx::query_scalar(&amp;sql)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(connection)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 194 | <code>}</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 195 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 196 | <code>async fn create(</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 200 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let name = body.required_string("name", Some(100))?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let description = body.string("description", None)?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = resolve_members(&amp;mut transaction, account.id, &amp;body).await?;</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_id = Uuid::new_v4();</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO groups(id, account_id, name, description) VALUES ($1, $2, $3, $4)")</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(group_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(description)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !ids.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;insert_members(&amp;mut transaction, account.id, group_id, &amp;ids).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = saved_group(&amp;mut transaction, account.id, group_id).await?;</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(result)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 219 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 220 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 221 | <code>async fn update(</code> | Khai báo hàm `update`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 226 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_id = common::path_uuid(&amp;raw_id)?;</code> | `let` gắn tên `group_id` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let name = body.string("name", Some(100))?;</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let description = body.string("description", None)?;</code> | `let` gắn tên `description` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if body.has("name") &amp;&amp; name.is_none() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("name must be a string"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut transaction = state.db.begin().await?;</code> | `let mut` gắn tên `transaction` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Lock the group for the entire membership replacement, including empty lists.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let updated = sqlx::query(</code> | `let` gắn tên `updated` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE groups SET name = coalesce($3, name),</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. Ứng dụng bind `$3` lúc thực thi. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;description = CASE WHEN $4 THEN $5 ELSE description END WHERE account_id = $1 AND id = $2",</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(group_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(body.has("description"))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(description)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if updated.rows_affected() == 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(missing_group(&amp;raw_id));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if body.has("simIds") &#124;&#124; body.has("simIdentifiers") {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let ids = resolve_members(&amp;mut transaction, account.id, &amp;body).await?;</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM sim_groups WHERE account_id = $1 AND group_id = $2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(group_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *transaction)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !ids.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;insert_members(&amp;mut transaction, account.id, group_id, &amp;ids).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = saved_group(&amp;mut transaction, account.id, group_id).await?;</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;transaction.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(result))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 263 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 264 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 265 | <code>async fn remove(</code> | Khai báo hàm `remove`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(raw_id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 269 | <code>) -&gt; ApiResult&lt;StatusCode&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query("DELETE FROM groups WHERE account_id = $1 AND id = $2")</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(common::path_uuid(&amp;raw_id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;state.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if result.rows_affected() == 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(missing_group(&amp;raw_id));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(StatusCode::NO_CONTENT)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 279 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
