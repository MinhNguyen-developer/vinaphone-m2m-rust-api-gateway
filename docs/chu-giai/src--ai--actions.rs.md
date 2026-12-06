# Chú giải src/ai/actions.rs

Tạo và xác nhận action. Kiểm tra hạn, trạng thái và dữ liệu liên quan trước khi ghi.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/ai/actions.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json,</code> | Đưa tên `Json` từ nhóm use vào scope của file. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{Path, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::StatusCode,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::IntoResponse,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 6 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 7 | <code>use chrono::{DateTime, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 8 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 9 | <code>use sqlx::{PgConnection, Row};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 10 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 11 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 12 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::Account,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query::Params,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 17 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 18 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 19 | <code>use super::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Page,</code> | Đưa tên `Page` từ nhóm use vào scope của file. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;domain::{self, Operation, Prepared, Resolved},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;iso, touch, uuid,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 23 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 24 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 25 | <code>enum Action {</code> | Khai báo `enum` `Action` để định nghĩa tập biến thể hữu hạn. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Confirm,</code> | Dùng `Confirm` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Cancel,</code> | Dùng `Cancel` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Export,</code> | Dùng `Export` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 29 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 30 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 31 | <code>pub(super) enum ActionError {</code> | Khai báo `enum` `ActionError` để định nghĩa tập biến thể hữu hạn. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Api(ApiError),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Sql(sqlx::Error),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 34 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 36 | <code>impl From&lt;ApiError&gt; for ActionError {</code> | Bắt đầu khối impl cho `From<ApiError> for ActionError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from(error: ApiError) -&gt; Self {</code> | Khai báo hàm `from`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Api(error)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 40 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 41 | <code>impl From&lt;sqlx::Error&gt; for ActionError {</code> | Bắt đầu khối impl cho `From<sqlx::Error> for ActionError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from(error: sqlx::Error) -&gt; Self {</code> | Khai báo hàm `from`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Sql(error)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 45 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 46 | <code>impl ActionError {</code> | Bắt đầu khối impl cho `ActionError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn retryable(&amp;self) -&gt; bool {</code> | Khai báo hàm `retryable`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(self, Self::Sql(sqlx::Error::Database(error)) if</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error.code().as_deref().is_some_and(&#124;code&#124; ["40001","40P01","23505"].contains(&amp;code)))</code> | Mượn và dereference nội dung bên trong Option. Kiểm điều kiện chỉ khi Option chứa Some. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 51 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn api(self) -&gt; ApiError {</code> | Khai báo hàm `api`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Api(error) =&gt; error,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Sql(error) =&gt; error.into(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 60 | <code>struct Stored {</code> | Khai báo `struct` `Stored` để nhóm các trường hoặc phần tử thành một kiểu. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;operation: String,</code> | Trường hoặc tham số `operation` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: String,</code> | Trường hoặc tham số `status` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command: Value,</code> | Trường hoặc tham số `command` có kiểu `Value`, JSON có kiểu xác định khi chạy. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;preview: Value,</code> | Trường hoặc tham số `preview` có kiểu `Value`, JSON có kiểu xác định khi chạy. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;snapshot: String,</code> | Trường hoặc tham số `snapshot` (dấu vết của dữ liệu tại thời điểm lập preview) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;result: Option&lt;Value&gt;,</code> | Trường hoặc tham số `result` có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;created: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `created` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expires: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `expires` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 71 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 73 | <code>impl Stored {</code> | Bắt đầu khối impl cho `Stored`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from_row(row: &amp;sqlx::postgres::PgRow) -&gt; Result&lt;Self, sqlx::Error&gt; {</code> | Khai báo hàm `from_row`. Phần sau -> là kiểu kết quả `Result<Self, sqlx::Error>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: row.try_get("id")?,</code> | Gán `id` (khóa định danh duy nhất của bản ghi) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;conversation: row.try_get("conversation_id")?,</code> | Gán `conversation` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: row.try_get("operation")?,</code> | Gán `operation` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: row.try_get("status")?,</code> | Gán `status` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command: row.try_get("command")?,</code> | Gán `command` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview: row.try_get("preview")?,</code> | Gán `preview` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;snapshot: row.try_get("snapshot")?,</code> | Gán `snapshot` (dấu vết của dữ liệu tại thời điểm lập preview) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result: row.try_get("result")?,</code> | Gán `result` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;created: row.try_get("created_at")?,</code> | Gán `created` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expires: row.try_get("expires_at")?,</code> | Gán `expires` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 88 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn expired(&amp;self) -&gt; bool {</code> | Khai báo hàm `expired`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.status == "pending" &amp;&amp; self.expires &lt;= Utc::now()</code> | Cập nhật `self.status` bằng toán tử `=` từ kết quả biểu thức bên phải. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 92 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn view(&amp;self, page: Page) -&gt; Value {</code> | Khai báo hàm `view`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut preview = self.preview.clone();</code> | `let mut` gắn tên `preview` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let rows = preview["rows"]</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_array()</code> | Kiểm JSON là mảng và mượn danh sách phần tử. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.skip(page.offset() as usize)</code> | Gọi phương thức `skip` trên giá trị của dòng trước trong chuỗi xử lý. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.take(page.size as usize)</code> | Toán tử as chuyển kiểu số tường minh. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.cloned()</code> | Gọi phương thức `cloned` trên giá trị của dòng trước trong chuỗi xử lý. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview["rows"] = json!(rows);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut view = json!({"id":self.id,"conversationId":self.conversation,"operation":self.operation,</code> | `let mut` gắn tên `view` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"status":if self.expired() {"expired"} else {&amp;self.status},"expiresAt":iso(self.expires),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"createdAt":iso(self.created),"preview":preview,"page":page.number,"pageSize":page.size});</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(result) = &amp;self.result {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;view["result"] = result.clone();</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;view</code> | Dùng `view` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 112 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn set_status(</code> | Khai báo hàm `set_status`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: &amp;str,</code> | Trường hoặc tham số `status` có kiểu `&str` là tham chiếu mượn để đọc. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result: Option&lt;Value&gt;,</code> | Trường hoặc tham số `result` có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Result&lt;(), sqlx::Error&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_actions SET status=$4,result=coalesce($5,result),updated_at=clock_timestamp()</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND conversation_id=$2 AND id=$3")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(self.conversation).bind(self.id).bind(status).bind(&amp;result).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.status = status.to_owned();</code> | Cập nhật `self.status` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if result.is_some() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.result = result;</code> | Cập nhật `self.result` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 129 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 130 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 131 | <code>const DEFAULT_PAGE: Page = Page {</code> | Khai báo `const` `DEFAULT_PAGE` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;number: 1,</code> | Gán `number` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;size: 50,</code> | Gán `size` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 134 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 135 | <code>const MISSING: &amp;str = "Không tìm thấy đề xuất";</code> | Khai báo `const` `MISSING` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 136 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 137 | <code>pub(super) async fn get(</code> | Khai báo hàm `get`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 142 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::read(&amp;params, 50, false)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query("SELECT * FROM ai_actions WHERE account_id=$1 AND id=$2")</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(uuid(&amp;id)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(MISSING))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(Stored::from_row(&amp;row)?.view(page)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 151 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 152 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 153 | <code>pub(super) async fn for_messages(</code> | Khai báo hàm `for_messages`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ids: &amp;[Uuid],</code> | Trường hoặc tham số `ids` có kiểu `&[Uuid]` là tham chiếu mượn để đọc. |
| 158 | <code>) -&gt; ApiResult&lt;Vec&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = sqlx::query("SELECT * FROM ai_actions WHERE account_id=$1 AND conversation_id=$2 AND id=ANY($3) ORDER BY created_at,id LIMIT 100")</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(conversation).bind(ids).fetch_all(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rows.iter()</code> | Tạo iterator mượn các phần tử. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;row&#124; Ok(Stored::from_row(row)?.view(DEFAULT_PAGE)))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 164 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 165 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 166 | <code>pub(super) async fn insert(</code> | Khai báo hàm `insert`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;source: Uuid,</code> | Trường hoặc tham số `source` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;prepared: Prepared,</code> | Trường hoặc tham số `prepared` có kiểu `Prepared`. |
| 172 | <code>) -&gt; ApiResult&lt;Uuid&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = Uuid::new_v4();</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let operation = prepared.command.operation.key();</code> | `let` gắn tên `operation` với kết quả biểu thức bên phải. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let command = serde_json::to_value(prepared.command)</code> | `let` gắn tên `command` với kết quả biểu thức bên phải. Serialize dữ liệu đã có kiểu sang cây giá trị JSON. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("Đề xuất không hợp lệ"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_actions SET status='cancelled',updated_at=clock_timestamp() WHERE account_id=$1 AND conversation_id=$2 AND status='pending'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(conversation).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO ai_actions(id,account_id,conversation_id,source_message_id,operation,command,preview,snapshot,expires_at,updated_at)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES($1,$2,$3,$4,$5,$6,$7,$8,clock_timestamp()+interval '15 minutes',clock_timestamp())")</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6`, `$7`, `$8` lúc thực thi. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id).bind(account).bind(conversation).bind(source).bind(operation).bind(command)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(prepared.preview).bind(prepared.snapshot).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(id)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 184 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 185 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 186 | <code>pub(super) async fn confirm(</code> | Khai báo hàm `confirm`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Chuyển yêu cầu qua bước xác nhận có kiểm tra trạng thái và quyền. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 190 | <code>) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (row, _) = retry(&amp;state, account.id, id, Action::Confirm).await?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tracing::info!(account_id=%account.id, action_id=%id, operation=%row.operation, status=%row.status, "ai_action_result");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if row.status != "succeeded" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đề xuất đã hết hạn, bị hủy hoặc dữ liệu đã thay đổi. Hãy chuẩn bị đề xuất mới.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_field("actionId", json!(id))</code> | Bổ sung một khóa JSON vào lỗi trả cho client. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_field("status", json!(row.status)));</code> | Bổ sung một khóa JSON vào lỗi trả cho client. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(row.view(DEFAULT_PAGE))))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 202 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 203 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 204 | <code>pub(super) async fn cancel(</code> | Khai báo hàm `cancel`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 208 | <code>) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (row, _) = retry(&amp;state, account.id, uuid(&amp;id)?, Action::Cancel).await?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(row.view(DEFAULT_PAGE))))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 211 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 212 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 213 | <code>pub(super) async fn export(</code> | Khai báo hàm `export`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 217 | <code>) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (row, data) = retry(&amp;state, account.id, uuid(&amp;id)?, Action::Export).await?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let data = data.ok_or_else(&#124;&#124; {</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::conflict("Đề xuất export không còn hợp lệ; hãy chuẩn bị lại.")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_field("status", json!(row.status))</code> | Bổ sung một khóa JSON vào lỗi trả cho client. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})?;</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. Toán tử ? lan truyền lỗi. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(data)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 224 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 225 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 226 | <code>async fn retry(</code> | Khai báo hàm `retry`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;action: Action,</code> | Trường hoặc tham số `action` (yêu cầu thay đổi do AI đưa ra, gắn trạng thái và hạn) có kiểu `Action`. |
| 231 | <code>) -&gt; ApiResult&lt;(Stored, Option&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for attempt in 0..3 {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match locked(state, account, id, &amp;action).await {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(outcome) =&gt; return Ok(outcome),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) if error.retryable() &amp;&amp; attempt &lt; 2 =&gt; continue,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; return Err(error.api()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;unreachable!("last attempt returns its outcome")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 240 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 241 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 242 | <code>async fn locked(</code> | Khai báo hàm `locked`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;action: &amp;Action,</code> | Trường hoặc tham số `action` (yêu cầu thay đổi do AI đưa ra, gắn trạng thái và hạn) có kiểu `&Action` là tham chiếu mượn để đọc. |
| 247 | <code>) -&gt; Result&lt;(Stored, Option&lt;Value&gt;), ActionError&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET TRANSACTION ISOLATION LEVEL SERIALIZABLE")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET LOCAL statement_timeout = '20s'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let parent: Uuid =</code> | `let` gắn tên `parent` với kết quả biểu thức bên phải. Kiểu được khai báo là `Uuid`, UUID có kiểu rõ ràng. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar("SELECT conversation_id FROM ai_actions WHERE account_id=$1 AND id=$2")</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(MISSING))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SELECT id FROM ai_conversations WHERE account_id=$1 AND id=$2 FOR UPDATE")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(parent)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(super::CONVERSATION_MISSING))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query(</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT * FROM ai_actions WHERE account_id=$1 AND conversation_id=$2 AND id=$3 FOR UPDATE",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(parent)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(MISSING))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut row = Stored::from_row(&amp;row)?;</code> | `let mut` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let export = row.operation == Operation::ExportSims.key();</code> | `let` gắn tên `export` với kết quả biểu thức bên phải. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match action {</code> | Phân nhánh theo pattern của giá trị. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Action::Confirm if export =&gt; return Err(ApiError::bad("Hãy dùng nút Xuất Excel").into()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Action::Export if !export =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Đề xuất này không phải export").into());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; {}</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if row.expired() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row.set_status(&amp;mut db, account, "expired", None).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if row.status != "pending" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((row, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if matches!(action, Action::Cancel) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;touch(&amp;mut db, account, parent).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row.set_status(&amp;mut db, account, "cancelled", None).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((row, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 299 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let command: Resolved = serde_json::from_value(row.command.clone())</code> | `let` gắn tên `command` với kết quả biểu thức bên phải. Kiểu được khai báo là `Resolved`. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("Đề xuất không hợp lệ"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if command.operation.key() != row.operation {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Đề xuất không hợp lệ").into());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let review = domain::review(&amp;mut db, account, parent, &amp;command).await;</code> | `let` gắn tên `review` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let matches_snapshot = match review {</code> | `let` gắn tên `matches_snapshot` với kết quả biểu thức bên phải. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok((_, snapshot)) =&gt; snapshot == row.snapshot,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error)</code> | Bọc lỗi vào Result để caller xử lý theo kiểu. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if [</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::BAD_REQUEST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CONFLICT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNPROCESSABLE_ENTITY,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.contains(&amp;error.status) =&gt;</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false</code> | Dùng `false` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; return Err(error.into()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !matches_snapshot {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let result =</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(!export).then(&#124;&#124; json!({"message":"Dữ liệu đã thay đổi; hãy chuẩn bị lại đề xuất."}));</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. || mở closure không nhận đối số. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row.set_status(&amp;mut db, account, "stale", result).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((row, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Review, write and action-state transition share the same serializable transaction.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let data = match action {</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Action::Export =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let data = domain::export(&amp;mut db, account, &amp;command).await?;</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let result = json!({"message":"Đã chuẩn bị dữ liệu export","affected":data["total"],"exportedAt":data["exportedAt"]});</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row.set_status(&amp;mut db, account, "pending", Some(result))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(data)</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Action::Confirm =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let result = domain::execute(&amp;mut db, account, &amp;command).await?;</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row.set_status(&amp;mut db, account, "succeeded", Some(result))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Action::Cancel =&gt; unreachable!("cancel returns before review"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;touch(&amp;mut db, account, parent).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((row, data))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 348 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
