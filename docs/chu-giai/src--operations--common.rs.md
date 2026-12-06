# Chú giải src/operations/common.rs

Chia sẻ parsing, sort, phân trang, điều kiện query và phép chiếu JSON cho nhóm nghiệp vụ.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/operations/common.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query::Params,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json,</code> | Đưa tên `Json` từ nhóm use vào scope của file. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{FromRequest, Request},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 9 | <code>use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 10 | <code>use serde_json::{Map, Value};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 11 | <code>use sqlx::{PgPool, Postgres, QueryBuilder};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 12 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 13 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 14 | <code>pub struct Body(Map&lt;String, Value&gt;);</code> | Khai báo `struct` `Body` để nhóm các trường hoặc phần tử thành một kiểu. |
| 15 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 16 | <code>impl&lt;S: Send + Sync&gt; FromRequest&lt;S&gt; for Body {</code> | Bắt đầu khối impl cho `FromRequest<S> for Body`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;type Rejection = ApiError;</code> | Khai báo `type` `Rejection` để đặt bí danh cho kiểu có sẵn. |
| 18 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn from_request(request: Request, state: &amp;S) -&gt; Result&lt;Self, Self::Rejection&gt; {</code> | Khai báo hàm `from_request`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<Self, Self::Rejection>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let value: Value = crate::body::read(request, state).await?;</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match value {</code> | Phân nhánh theo pattern của giá trị. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Object(object) =&gt; Ok(Self(object)),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad("Request body must be an object")),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 26 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 27 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 28 | <code>impl Body {</code> | Bắt đầu khối impl cho `Body`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn has(&amp;self, field: &amp;str) -&gt; bool {</code> | Khai báo hàm `has`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.0.contains_key(field)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 32 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn string(&amp;self, field: &amp;str, max: Option&lt;usize&gt;) -&gt; ApiResult&lt;Option&lt;&amp;str&gt;&gt; {</code> | Khai báo hàm `string`. Phần sau -> là kiểu kết quả `ApiResult<Option<&str>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self.0.get(field) {</code> | Phân nhánh theo pattern của giá trị. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None &#124; Some(Value::Null) =&gt; Ok(None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Value::String(value))</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if max.is_none_or(&#124;limit&#124; value.chars().count() &lt;= limit) =&gt;</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Cặp dấu thẳng bao đối số của closure. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Some(value))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad(format!("Invalid {field}"))),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 44 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn required_string(&amp;self, field: &amp;str, max: Option&lt;usize&gt;) -&gt; ApiResult&lt;&amp;str&gt; {</code> | Khai báo hàm `required_string`. Phần sau -> là kiểu kết quả `ApiResult<&str>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.string(field, max)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be a string")))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 49 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn int(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Option&lt;i32&gt;&gt; {</code> | Khai báo hàm `int`. Phần sau -> là kiểu kết quả `ApiResult<Option<i32>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self.0.get(field) {</code> | Phân nhánh theo pattern của giá trị. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None &#124; Some(Value::Null) =&gt; Ok(None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Value::Number(value)) =&gt; parse_integer(&amp;value.to_string())</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Tạo String từ dạng hiển thị của giá trị. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;value&#124; i32::try_from(value).ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Some)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be an integer"))),</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad(format!("{field} must be an integer"))),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 60 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn number(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Option&lt;f64&gt;&gt; {</code> | Khai báo hàm `number`. Phần sau -> là kiểu kết quả `ApiResult<Option<f64>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self.0.get(field) {</code> | Phân nhánh theo pattern của giá trị. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None &#124; Some(Value::Null) =&gt; Ok(None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Value::Number(value)) =&gt; value</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_f64()</code> | Đọc số JSON với kiểu thực độ chính xác kép. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Some)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be a number"))),</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad(format!("{field} must be a number"))),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn required_bool(&amp;self, field: &amp;str) -&gt; ApiResult&lt;bool&gt; {</code> | Khai báo hàm `required_bool`. Phần sau -> là kiểu kết quả `ApiResult<bool>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.0</code> | Đưa tên `self.0` vào scope từ nhóm use đang mở. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(field)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(Value::as_bool)</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be a boolean")))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 78 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn strings(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Option&lt;Vec&lt;String&gt;&gt;&gt; {</code> | Khai báo hàm `strings`. Phần sau -> là kiểu kết quả `ApiResult<Option<Vec<String>>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self.0.get(field) {</code> | Phân nhánh theo pattern của giá trị. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None &#124; Some(Value::Null) =&gt; Ok(None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Value::Array(values)) =&gt; values</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value.as_str().map(str::to_owned).ok_or_else(&#124;&#124; {</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::bad(format!("Each value of {field} must be a string"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;ApiResult&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Some),</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad(format!("{field} must be an array"))),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 94 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn required_strings(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Vec&lt;String&gt;&gt; {</code> | Khai báo hàm `required_strings`. Phần sau -> là kiểu kết quả `ApiResult<Vec<String>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.strings(field)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be an array")))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 99 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn uuid(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Option&lt;Uuid&gt;&gt; {</code> | Khai báo hàm `uuid`. Phần sau -> là kiểu kết quả `ApiResult<Option<Uuid>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.string(field, None)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; uuid_v4(value, field))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 105 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn uuids(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Vec&lt;Uuid&gt;&gt; {</code> | Khai báo hàm `uuids`. Phần sau -> là kiểu kết quả `ApiResult<Vec<Uuid>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.strings(field)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default()</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; uuid_v4(value, field))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 113 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn bulk_identifiers(&amp;self, field: &amp;str) -&gt; ApiResult&lt;Vec&lt;String&gt;&gt; {</code> | Khai báo hàm `bulk_identifiers`. Phần sau -> là kiểu kết quả `ApiResult<Vec<String>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(values) = self.0.get(field).filter(&#124;value&#124; !value.is_null()) else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(Vec::new());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let values = values</code> | `let` gắn tên `values` với kết quả biểu thức bên phải. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_array()</code> | Kiểm JSON là mảng và mượn danh sách phần tử. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_or_else(&#124;&#124; std::slice::from_ref(values), Vec::as_slice);</code> | || mở closure không nhận đối số. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;values</code> | Dùng `values` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; match value {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::String(value) =&gt; Ok(value.trim().to_owned()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Number(value) =&gt; Ok(value</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_f64()</code> | Đọc số JSON với kiểu thực độ chính xác kép. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_or_else(&#124;&#124; value.to_string(), &#124;number&#124; number.to_string())),</code> | Tạo String từ dạng hiển thị của giá trị. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad(format!(</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Each value of {field} must be a string"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;))),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;value&#124; !matches!(value, Ok(value) if value.is_empty()))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. Cặp dấu thẳng bao đối số của closure. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 135 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 136 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 137 | <code>pub fn query_string&lt;'a&gt;(query: &amp;'a Params, field: &amp;str) -&gt; ApiResult&lt;Option&lt;&amp;'a str&gt;&gt; {</code> | Khai báo hàm `query_string`. Phần sau -> là kiểu kết quả `ApiResult<Option<&'a str>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if query.values(field).nth(1).is_some() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!("{field} must be a single value")));</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(query.get(field))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 142 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 143 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 144 | <code>pub fn query_int(query: &amp;Params, field: &amp;str) -&gt; ApiResult&lt;Option&lt;i32&gt;&gt; {</code> | Khai báo hàm `query_int`. Phần sau -> là kiểu kết quả `ApiResult<Option<i32>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query_string(query, field)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;parse_integer(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;value&#124; i32::try_from(value).ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be an integer")))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. |
| 152 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 153 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 154 | <code>fn parse_integer(value: &amp;str) -&gt; Option&lt;i64&gt; {</code> | Khai báo hàm `parse_integer`. Phần sau -> là kiểu kết quả `Option<i64>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let value = value.trim();</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if value.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Some(0);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;value.parse::&lt;i64&gt;().ok().or_else(&#124;&#124; {</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. || mở closure không nhận đối số. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let value = value.parse::&lt;f64&gt;().ok()?;</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;</code> | Khai báo `const` `MAX_SAFE_INTEGER` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(value.abs() &lt;= MAX_SAFE_INTEGER &amp;&amp; value.fract() == 0.0).then_some(value as i64)</code> | Toán tử as chuyển kiểu số tường minh. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 164 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 165 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 166 | <code>pub fn path_uuid(value: &amp;str) -&gt; ApiResult&lt;Uuid&gt; {</code> | Khai báo hàm `path_uuid`. Phần sau -> là kiểu kết quả `ApiResult<Uuid>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Uuid::parse_str(value).map_err(&#124;_&#124; ApiError::bad("Invalid UUID"))</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Cặp dấu thẳng bao đối số của closure. |
| 168 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 169 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 170 | <code>pub fn uuid_v4(value: &amp;str, field: &amp;str) -&gt; ApiResult&lt;Uuid&gt; {</code> | Khai báo hàm `uuid_v4`. Phần sau -> là kiểu kết quả `ApiResult<Uuid>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let invalid = &#124;&#124; ApiError::bad(format!("{field} must be a UUID v4"));</code> | `let` gắn tên `invalid` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = Uuid::parse_str(value).map_err(&#124;_&#124; invalid())?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if value.len() != 36 &#124;&#124; id.get_version_num() != 4 &#124;&#124; id.get_variant() != uuid::Variant::RFC4122</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(invalid());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(id)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 178 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 179 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 180 | <code>pub fn like(value: &amp;str) -&gt; String {</code> | Khai báo hàm `like`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!("%{value}%")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 182 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 183 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 184 | <code>pub fn activation_date(value: &amp;str) -&gt; ApiResult&lt;NaiveDateTime&gt; {</code> | Khai báo hàm `activation_date`. Phần sau -> là kiểu kết quả `ApiResult<NaiveDateTime>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if value.len() != 10 &#124;&#124; !value.as_bytes()[..4].iter().all(u8::is_ascii_digit) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo iterator mượn các phần tử. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Ngày kích hoạt phải có định dạng YYYY-MM-DD"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let date = NaiveDate::parse_from_str(value, "%Y-%m-%d")</code> | `let` gắn tên `date` với kết quả biểu thức bên phải. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("Ngày kích hoạt phải có định dạng YYYY-MM-DD"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(date.and_time(chrono::NaiveTime::MIN) - Duration::hours(7))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 191 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 192 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 193 | <code>pub fn first_used_at(value: &amp;str, local_minute_only: bool) -&gt; ApiResult&lt;NaiveDateTime&gt; {</code> | Khai báo hàm `first_used_at`. Phần sau -> là kiểu kết quả `ApiResult<NaiveDateTime>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if value.len() == 16 &amp;&amp; value.as_bytes()[10] == b' ' {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M")</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;timestamp&#124; timestamp - Duration::hours(7))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("firstUsedAt must be in format YYYY-MM-DD HH:mm"));</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Cặp dấu thẳng bao đối số của closure. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !local_minute_only {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(timestamp) = DateTime::parse_from_rfc3339(value) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(timestamp.naive_utc());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for format in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"%Y-%m-%dT%H:%M:%S%.f",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"%Y-%m-%d %H:%M:%S%.f",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"%Y-%m-%dT%H:%M",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(timestamp) = NaiveDateTime::parse_from_str(value, format) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(timestamp - Duration::hours(7));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(timestamp) = activation_date(value) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(timestamp);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Err(ApiError::bad("firstUsedAt must be a valid date"))</code> | Bọc lỗi vào Result để caller xử lý theo kiểu. |
| 217 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 218 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 219 | <code>pub fn month_valid(month: &amp;str) -&gt; bool {</code> | Khai báo hàm `month_valid`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;month.len() == 7</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; month.as_bytes()[..4].iter().all(u8::is_ascii_digit)</code> | Tạo iterator mượn các phần tử. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; month.as_bytes()[4] == b'-'</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; month[5..]</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.parse::&lt;u8&gt;()</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_ok_and(&#124;number&#124; (1..=12).contains(&amp;number))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; month.as_bytes()[5..].iter().all(u8::is_ascii_digit)</code> | Tạo iterator mượn các phần tử. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 227 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 228 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 229 | <code>#[derive(Clone, Copy)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy` cho kiểu kế tiếp. |
| 230 | <code>pub struct Page {</code> | Khai báo `struct` `Page` để nhóm các trường hoặc phần tử thành một kiểu. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub number: i64,</code> | Trường hoặc tham số `number` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub size: i64,</code> | Trường hoặc tham số `size` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;offset: i64,</code> | Trường hoặc tham số `offset` (số bản ghi bỏ qua trước trang này) có kiểu `i64`, số nguyên có dấu 64 bit. |
| 234 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 236 | <code>impl Page {</code> | Bắt đầu khối impl cho `Page`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn parse(query: &amp;Params, default_size: i64, max_size: Option&lt;i64&gt;) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `parse`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let read = &#124;field, default&#124; -&gt; ApiResult&lt;i64&gt; {</code> | `let` gắn tên `read` với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query_string(query, field)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;parse_integer(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;number&#124; *number &gt; 0)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad(format!("{field} must be a positive integer")))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; value.unwrap_or(default))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Cặp dấu thẳng bao đối số của closure. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let number = read("page", 1)?;</code> | `let` gắn tên `number` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let size = read("pageSize", default_size)?;</code> | `let` gắn tên `size` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(limit) = max_size.filter(&#124;limit&#124; size &gt; *limit) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!("pageSize must not exceed {limit}")));</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let offset = (number - 1)</code> | `let` gắn tên `offset` (số bản ghi bỏ qua trước trang này) với kết quả biểu thức bên phải. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.checked_mul(size)</code> | Gọi phương thức `checked_mul` trên giá trị của dòng trước trong chuỗi xử lý. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("page offset out of range"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;number,</code> | Dùng `number` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;size,</code> | Dùng `size` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;offset,</code> | Dùng `offset` (số bản ghi bỏ qua trước trang này) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 262 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 263 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 264 | <code>/// The same filtered CTE gives the page and its count a single statement snapshot.</code> | Doc comment đi vào tài liệu Rust của mục bên cạnh. Dấu gạch chéo làm dòng có ý nghĩa tài liệu và không thêm lệnh runtime. |
| 265 | <code>pub fn matched&lt;'a&gt;(</code> | Khai báo hàm `matched`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;table: &amp;'static str,</code> | Trường hoặc tham số `table` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;alias: &amp;'static str,</code> | Trường hoặc tham số `alias` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 269 | <code>) -&gt; QueryBuilder&lt;'a, Postgres&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut query = QueryBuilder::new(format!(</code> | `let mut` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"WITH matched AS NOT MATERIALIZED (SELECT {alias}.* FROM {table} {alias} WHERE {alias}.account_id = "</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query.push_bind(account);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 275 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 276 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 277 | <code>pub async fn paginate(</code> | Khai báo hàm `paginate`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;mut query: QueryBuilder&lt;'_, Postgres&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;projection: &amp;str,</code> | Trường hoặc tham số `projection` có kiểu `&str` là tham chiếu mượn để đọc. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;from_clause: &amp;str,</code> | Trường hoặc tham số `from_clause` có kiểu `&str` là tham chiếu mượn để đọc. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;order: &amp;str,</code> | Trường hoặc tham số `order` có kiểu `&str` là tham chiếu mượn để đọc. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;page: Page,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `Page`. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;echo_pagination: bool,</code> | Trường hoặc tham số `echo_pagination` có kiểu `bool`, giá trị đúng hoặc sai. |
| 285 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(") SELECT jsonb_build_object('data', ARRAY(SELECT ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(projection)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" FROM matched ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(from_clause)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" ORDER BY ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(order)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" LIMIT ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.size)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" OFFSET ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.offset)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push("), 'total', (SELECT count(*) FROM matched)");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if echo_pagination {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(", 'page', ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.number)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push("::bigint, 'pageSize', ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.size)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push("::bigint");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query.push(")");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.build_query_scalar::&lt;Value&gt;().fetch_one(db).await?,</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 310 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 311 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 312 | <code>pub fn sort_parts(raw: Option&lt;&amp;str&gt;, fields: &amp;[(&amp;str, &amp;str)], nulls_last: &amp;[&amp;str]) -&gt; Vec&lt;String&gt; {</code> | Khai báo hàm `sort_parts`. Phần sau -> là kiểu kết quả `Vec<String>` là danh sách có thể tăng độ dài. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;raw.unwrap_or_default()</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.split(',')</code> | Tách chuỗi thành các phần theo dấu phân cách. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;value&#124; {</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Cặp dấu thẳng bao đối số của closure. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut pieces = value.trim().split(':');</code> | `let mut` gắn tên `pieces` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tách chuỗi thành các phần theo dấu phân cách. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let field = pieces.next()?;</code> | `let` gắn tên `field` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let direction = match pieces.next().unwrap_or("asc") {</code> | `let` gắn tên `direction` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"asc" =&gt; "ASC",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"desc" =&gt; "DESC",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; return None,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (_, expression) = fields.iter().find(&#124;(name, _)&#124; *name == field)?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo iterator mượn các phần tử. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let nulls = if nulls_last.contains(&amp;field) {</code> | `let` gắn tên `nulls` với kết quả biểu thức bên phải. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;" NULLS LAST"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;""</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(format!("{expression} {direction}{nulls}"))</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 332 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 333 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 334 | <code>pub fn single_sort&lt;'a&gt;(raw: &amp;'a str, default_field: &amp;'a str) -&gt; (&amp;'a str, &amp;'static str) {</code> | Khai báo hàm `single_sort`. Phần sau -> là kiểu kết quả `(&'a str, &'static str)`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut pieces = raw.split(':');</code> | `let mut` gắn tên `pieces` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Tách chuỗi thành các phần theo dấu phân cách. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let field = pieces</code> | `let` gắn tên `field` với kết quả biểu thức bên phải. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.next()</code> | Gọi phương thức `next` trên giá trị của dòng trước trong chuỗi xử lý. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;field&#124; !field.is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(default_field);</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let direction = if pieces.next() == Some("desc") {</code> | `let` gắn tên `direction` với kết quả biểu thức bên phải. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"DESC"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ASC"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(field, direction)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 346 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 347 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 348 | <code>pub fn check_sort_shape(raw: Option&lt;&amp;str&gt;, spaces_allowed: bool) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `check_sort_shape`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(raw) = raw {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (index, pair) in raw.split(',').enumerate() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Tách chuỗi thành các phần theo dấu phân cách. Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let pair = if spaces_allowed &amp;&amp; index &gt; 0 {</code> | `let` gắn tên `pair` với kết quả biểu thức bên phải. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pair.trim_start()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pair</code> | Dùng `pair` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let valid = pair.split_once(':').is_some_and(&#124;(field, direction)&#124; {</code> | `let` gắn tên `valid` với kết quả biểu thức bên phải. Tách chuỗi tối đa một lần và trả None nếu thiếu dấu phân cách. Kiểm điều kiện chỉ khi Option chứa Some. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!field.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; field.bytes().all(&#124;byte&#124; {</code> | Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;byte.is_ascii_alphabetic()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; (spaces_allowed &amp;&amp; (byte.is_ascii_digit() &#124;&#124; byte == b'_'))</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; matches!(direction, "asc" &#124; "desc")</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !valid {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sort must be in the format field:asc,field2:desc",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 372 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
