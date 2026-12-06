# Chú giải src/lib.rs

Ghép shared state và router, chọn nhóm route công khai hoặc qua JWT, áp CORS và chuẩn hóa lỗi HTTP.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/lib.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>pub mod ai;</code> | Khai báo module `ai`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 2 | <code>pub mod auth;</code> | Khai báo module `auth`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 3 | <code>pub mod backup;</code> | Khai báo module `backup`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 4 | <code>mod body;</code> | Khai báo module `body`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 5 | <code>pub mod config;</code> | Khai báo module `config`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 6 | <code>pub mod database;</code> | Khai báo module `database`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 7 | <code>pub mod error;</code> | Khai báo module `error`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 8 | <code>mod openapi;</code> | Khai báo module `openapi`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 9 | <code>pub mod operations;</code> | Khai báo module `operations`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 10 | <code>pub mod query;</code> | Khai báo module `query`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 11 | <code>pub mod schedule;</code> | Khai báo module `schedule`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 12 | <code>pub mod sync;</code> | Khai báo module `sync`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Tên có thể được dùng qua đường dẫn công khai. |
| 13 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 14 | <code>use std::sync::Arc;</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 15 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 16 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router,</code> | Đưa tên `Router` từ nhóm use vào scope của file. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{DefaultBodyLimit, MatchedPath, Request},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{Method, StatusCode, Uri, header::CONTENT_TYPE},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;middleware,</code> | Đưa tên `middleware` từ nhóm use vào scope của file. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::{IntoResponse, Response},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 22 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 23 | <code>use sqlx::PgPool;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 24 | <code>use tower_http::{</code> | Đưa tên vào scope từ `tower_http`, các lớp middleware HTTP dùng lại. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;cors::{AllowHeaders, CorsLayer},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;trace::TraceLayer,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 27 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 28 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 29 | <code>use config::Config;</code> | Đưa tên vào scope từ `config`, module hoặc crate chỉ rõ trong đường dẫn. |
| 30 | <code>use error::ApiError;</code> | Đưa tên vào scope từ `error`, module hoặc crate chỉ rõ trong đường dẫn. |
| 31 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 32 | <code>#[derive(Clone)]</code> | Thuộc tính derive sinh phần cài các trait `Clone` cho kiểu kế tiếp. |
| 33 | <code>pub struct AppState {</code> | Khai báo `struct` `AppState` để nhóm các trường hoặc phần tử thành một kiểu. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub db: PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `PgPool`, pool chia sẻ kết nối PostgreSQL. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub http: reqwest::Client,</code> | Gán `http` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub config: Arc&lt;Config&gt;,</code> | Trường hoặc tham số `config` (cấu hình runtime đã được parse) có kiểu `Arc<Config>` chia sẻ quyền sở hữu bằng đếm tham chiếu thread-safe. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub sync: sync::Runtime,</code> | Gán `sync` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 38 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 39 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 40 | <code>impl AppState {</code> | Bắt đầu khối impl cho `AppState`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn new(db: PgPool, config: Config) -&gt; anyhow::Result&lt;Self&gt; {</code> | Khai báo hàm `new`. Phần sau -> là kiểu kết quả `anyhow::Result<Self>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let http = reqwest::Client::builder()</code> | `let` gắn tên `http` với kết quả biểu thức bên phải. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.connect_timeout(config.upstream_timeout)</code> | Gọi phương thức `connect_timeout` trên giá trị của dòng trước trong chuỗi xử lý. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.redirect(reqwest::redirect::Policy::none())</code> | Gọi phương thức `redirect` trên giá trị của dòng trước trong chuỗi xử lý. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db,</code> | Dùng `db` (pool kết nối PostgreSQL) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http,</code> | Dùng `http` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config: Arc::new(config),</code> | Trường hoặc tham số `config` (cấu hình runtime đã được parse) có kiểu `Arc::new(config)`. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sync: sync::Runtime::default(),</code> | Gán `sync` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 53 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 54 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 55 | <code>pub fn router(state: AppState) -&gt; Router {</code> | Khai báo hàm `router`. Phần sau -> là kiểu kết quả `Router`. Lắp router cấp ứng dụng trước khi giao cho Axum phục vụ. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let authenticated = Router::new()</code> | `let` gắn tên `authenticated` với kết quả biểu thức bên phải. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.merge(operations::routes())</code> | Ghép router con hoặc ghép dữ liệu vào cấu trúc hiện có. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.merge(sync::routes())</code> | Ghép router con hoặc ghép dữ liệu vào cấu trúc hiện có. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.merge(ai::routes())</code> | Ghép router con hoặc ghép dữ liệu vào cấu trúc hiện có. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route_layer(middleware::from_fn_with_state(</code> | Áp middleware lên những route đã được đăng ký. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state.clone(),</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;auth::require_account,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let api = authenticated</code> | `let` gắn tên `api` với kết quả biểu thức bên phải. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.merge(auth::routes())</code> | Ghép router con hoặc ghép dữ liệu vào cấu trúc hiện có. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.merge(sync::public_routes());</code> | Ghép router con hoặc ghép dữ liệu vào cấu trúc hiện có. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut app = if state.config.api_prefix.is_empty() {</code> | `let mut` gắn tên `app` (router HTTP đang được ghép) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểm chuỗi hoặc collection rỗng. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;api</code> | Dùng `api` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Router::new().nest(&amp;format!("/{}", state.config.api_prefix), api)</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if state.config.node_env != "production" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app = app.merge(openapi::routes());</code> | Cập nhật `app` (router HTTP đang được ghép) bằng toán tử `=` từ kết quả biểu thức bên phải. Ghép router con hoặc ghép dữ liệu vào cấu trúc hiện có. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let cors = CorsLayer::new()</code> | `let` gắn tên `cors` với kết quả biểu thức bên phải. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.allow_origin(state.config.frontend_origin.clone())</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.allow_headers(AllowHeaders::mirror_request())</code> | Gọi phương thức `allow_headers` trên giá trị của dòng trước trong chuỗi xử lý. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.allow_methods([</code> | Gọi phương thức `allow_methods` trên giá trị của dòng trước trong chuỗi xử lý. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::HEAD,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PUT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::DELETE,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 86 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;app.fallback(missing_route)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.method_not_allowed_fallback(missing_route)</code> | Gọi phương thức `method_not_allowed_fallback` trên giá trị của dòng trước trong chuỗi xử lý. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.layer(middleware::map_response(normalize_rejection))</code> | Gọi phương thức `layer` trên giá trị của dòng trước trong chuỗi xử lý. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.layer(DefaultBodyLimit::max(10 * 1024 * 1024))</code> | Gọi phương thức `layer` trên giá trị của dòng trước trong chuỗi xử lý. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.layer(cors)</code> | Gọi phương thức `layer` trên giá trị của dòng trước trong chuỗi xử lý. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.layer(</code> | Gọi phương thức `layer` trên giá trị của dòng trước trong chuỗi xử lý. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;TraceLayer::new_for_http().make_span_with(&#124;request: &amp;Request&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let route = request</code> | `let` gắn tên `route` (mẫu đường dẫn HTTP đã khớp) với kết quả biểu thức bên phải. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.extensions()</code> | Gọi phương thức `extensions` trên giá trị của dòng trước trong chuỗi xử lý. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get::&lt;MatchedPath&gt;()</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_or("", MatchedPath::as_str);</code> | Gọi phương thức `map_or` trên giá trị của dòng trước trong chuỗi xử lý. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::debug_span!("http", method = %request.method(), %route)</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_state(state)</code> | Cung cấp AppState cho các extractor State của Axum. |
| 102 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 103 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 104 | <code>async fn missing_route(method: Method, uri: Uri) -&gt; ApiError {</code> | Khai báo hàm `missing_route`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::not_found(format!("Cannot {method} {}", uri.path()))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 106 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 107 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 108 | <code>async fn normalize_rejection(response: Response) -&gt; Response {</code> | Khai báo hàm `normalize_rejection`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Response`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = response.status();</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let json = response</code> | `let` gắn tên `json` với kết quả biểu thức bên phải. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.headers()</code> | Gọi phương thức `headers` trên giá trị của dòng trước trong chuỗi xử lý. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(CONTENT_TYPE)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;value&#124; value.to_str().ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;content&#124; content.starts_with("application/json"));</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if json {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return response;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match status {</code> | Phân nhánh theo pattern của giá trị. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNPROCESSABLE_ENTITY</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; StatusCode::UNSUPPORTED_MEDIA_TYPE</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; StatusCode::BAD_REQUEST =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::bad("Invalid request body or parameters").into_response()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::PAYLOAD_TOO_LARGE =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::with_status(status, "request entity too large").into_response()</code> | Chọn status code HTTP cùng thông điệp lỗi. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; response,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 129 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 130 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 131 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 132 | <code>mod tests;</code> | Khai báo module `tests`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
