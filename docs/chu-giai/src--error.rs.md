# Chú giải src/error.rs

Chuyển lỗi Rust và SQLx thành HTTP status lẫn JSON kiểu NestJS.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/error.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::{fmt, fmt::Display};</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json,</code> | Đưa tên `Json` từ nhóm use vào scope của file. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::StatusCode,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::{IntoResponse, Response},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 8 | <code>use serde_json::{Map, Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 9 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 10 | <code>pub type ApiResult&lt;T&gt; = Result&lt;T, ApiError&gt;;</code> | Khai báo `type` `ApiResult` để đặt bí danh cho kiểu có sẵn. |
| 11 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 12 | <code>#[derive(Debug)]</code> | Thuộc tính derive sinh phần cài các trait `Debug` cho kiểu kế tiếp. |
| 13 | <code>pub struct ApiError {</code> | Khai báo `struct` `ApiError` để nhóm các trường hoặc phần tử thành một kiểu. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub status: StatusCode,</code> | Trường hoặc tham số `status` có kiểu `StatusCode`, mã trạng thái HTTP. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Box&lt;ErrorBody&gt;,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Box<ErrorBody>`. |
| 16 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 17 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 18 | <code>#[derive(Debug)]</code> | Thuộc tính derive sinh phần cài các trait `Debug` cho kiểu kế tiếp. |
| 19 | <code>struct ErrorBody {</code> | Khai báo `struct` `ErrorBody` để nhóm các trường hoặc phần tử thành một kiểu. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;message: Value,</code> | Trường hoặc tham số `message` có kiểu `Value`, JSON có kiểu xác định khi chạy. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fields: Map&lt;String, Value&gt;,</code> | Trường hoặc tham số `fields` (tập trường được đọc, kiểm tra hoặc serialize) có kiểu `Map<String, Value>`. |
| 22 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 23 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 24 | <code>impl ApiError {</code> | Bắt đầu khối impl cho `ApiError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn with_status(status: StatusCode, message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `with_status`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::new(status, Value::String(message.into()))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 28 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn new(status: StatusCode, message: Value) -&gt; Self {</code> | Khai báo hàm `new`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Đưa tên `status` từ nhóm use vào scope của file. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;body: Box::new(ErrorBody {</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Box::new(ErrorBody {`. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message,</code> | Đưa tên `message` từ nhóm use vào scope của file. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fields: Map::new(),</code> | Trường hoặc tham số `fields` (tập trường được đọc, kiểm tra hoặc serialize) có kiểu `Map::new()`. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 38 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn with_field(mut self, key: &amp;'static str, value: impl Into&lt;Value&gt;) -&gt; Self {</code> | Khai báo hàm `with_field`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.body.fields.insert(key.to_owned(), value.into());</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self</code> | Đưa tên `self` từ nhóm use vào scope của file. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 43 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn bad(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `bad`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::BAD_REQUEST, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 47 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn validation(messages: Vec&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `validation`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::new(StatusCode::BAD_REQUEST, json!(messages))</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 51 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn unauthorized(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `unauthorized`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::UNAUTHORIZED, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 55 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn forbidden(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `forbidden`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::FORBIDDEN, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn not_found(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `not_found`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::NOT_FOUND, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 63 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn conflict(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `conflict`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::CONFLICT, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 67 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn internal(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `internal`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::INTERNAL_SERVER_ERROR, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn unavailable(message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `unavailable`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::with_status(StatusCode::SERVICE_UNAVAILABLE, message)</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn message(&amp;self) -&gt; &amp;Value {</code> | Khai báo hàm `message`. Phần sau -> là kiểu kết quả `&Value` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self.body.message</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 79 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 80 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 81 | <code>impl IntoResponse for ApiError {</code> | Bắt đầu khối impl cho `IntoResponse for ApiError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn into_response(self) -&gt; Response {</code> | Khai báo hàm `into_response`. Phần sau -> là kiểu kết quả `Response`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let ErrorBody {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message,</code> | Đưa tên `message` từ nhóm use vào scope của file. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fields: mut body,</code> | Gán `fields` (tập trường được đọc, kiểm tra hoặc serialize) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} = *self.body;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;body.insert("statusCode".to_owned(), json!(self.status.as_u16()));</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;body.insert("message".to_owned(), message);</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.status != StatusCode::INTERNAL_SERVER_ERROR {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let reason = self.status.canonical_reason().unwrap_or("Error");</code> | `let` gắn tên `reason` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;body.entry("error").or_insert_with(&#124;&#124; json!(reason));</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. || mở closure không nhận đối số. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(self.status, Json(body)).into_response()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 95 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 96 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 97 | <code>impl From&lt;sqlx::Error&gt; for ApiError {</code> | Bắt đầu khối impl cho `From<sqlx::Error> for ApiError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from(error: sqlx::Error) -&gt; Self {</code> | Khai báo hàm `from`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match error {</code> | Phân nhánh theo pattern của giá trị. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::Error::RowNotFound =&gt; Self::not_found("Resource not found"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::Error::PoolTimedOut &#124; sqlx::Error::PoolClosed =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::unavailable("Database temporarily unavailable")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::Error::Database(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let code = error.code();</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::error!(code = code.as_deref(), "PostgreSQL operation failed");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. Mượn và dereference nội dung bên trong Option. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::internal("Internal server error")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::error!(kind = ?std::mem::discriminant(&amp;error), "Database operation failed");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::internal("Internal server error")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 115 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 116 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 117 | <code>impl Display for ApiError {</code> | Bắt đầu khối impl cho `Display for ApiError`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn fmt(&amp;self, formatter: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {</code> | Khai báo hàm `fmt`. Phần sau -> là kiểu kết quả `fmt::Result`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;write!(formatter, "{} {}", self.status, self.body.message)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 121 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 123 | <code>impl std::error::Error for ApiError {}</code> | Bắt đầu khối impl cho `std::error::Error for ApiError {}`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
