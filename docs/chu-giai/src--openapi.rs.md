# Chú giải src/openapi.rs

Phục vụ hợp đồng OpenAPI và Swagger UI từ tài nguyên cục bộ trong môi trường phát triển.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/openapi.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::State,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::header::CONTENT_TYPE,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::{Html, IntoResponse},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::get,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 8 | <code>use serde_json::{Map, Value};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 9 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 10 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 13 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 14 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 15 | <code>const DOC: &amp;str = include_str!("../docs/openapi.json");</code> | Khai báo `const` `DOC` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 16 | <code>const UI_JS: &amp;str = include_str!("../docs/swagger-ui/swagger-ui-bundle.js");</code> | Khai báo `const` `UI_JS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 17 | <code>const UI_CSS: &amp;str = include_str!("../docs/swagger-ui/swagger-ui.css");</code> | Khai báo `const` `UI_CSS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 18 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 19 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/api/docs", get(ui))</code> | Gắn HTTP `GET` tại `/api/docs` với handler `ui`. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/api/docs/", get(ui))</code> | Gắn HTTP `GET` tại `/api/docs/` với handler `ui`. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/api/docs/swagger-ui-bundle.js",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;get(&#124;&#124; async { ([(CONTENT_TYPE, "text/javascript; charset=utf-8")], UI_JS) }),</code> | || mở closure không nhận đối số. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/api/docs/swagger-ui.css",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;get(&#124;&#124; async { ([(CONTENT_TYPE, "text/css; charset=utf-8")], UI_CSS) }),</code> | || mở closure không nhận đối số. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/api/docs-json", get(json_document))</code> | Gắn HTTP `GET` tại `/api/docs-json` với handler `json_document`. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/api/docs-yaml", get(yaml_document))</code> | Gắn HTTP `GET` tại `/api/docs-yaml` với handler `yaml_document`. |
| 33 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 34 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 35 | <code>async fn ui() -&gt; Html&lt;&amp;'static str&gt; {</code> | Khai báo hàm `ui`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Html<&'static str>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Html(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;r##"&lt;!doctype html&gt;</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 38 | <code>&lt;html lang="vi"&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 39 | <code>&lt;head&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 40 | <code>&nbsp;&nbsp;&lt;meta charset="utf-8"&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 41 | <code>&nbsp;&nbsp;&lt;meta name="viewport" content="width=device-width, initial-scale=1"&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 42 | <code>&nbsp;&nbsp;&lt;link rel="stylesheet" href="/api/docs/swagger-ui.css"&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 43 | <code>&nbsp;&nbsp;&lt;title&gt;Vinaphone M2M API&lt;/title&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 44 | <code>&lt;/head&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 45 | <code>&lt;body&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 46 | <code>&nbsp;&nbsp;&lt;div id="swagger-ui"&gt;&lt;/div&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 47 | <code>&nbsp;&nbsp;&lt;script src="/api/docs/swagger-ui-bundle.js"&gt;&lt;/script&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 48 | <code>&nbsp;&nbsp;&lt;script&gt;SwaggerUIBundle({url: "/api/docs-json", dom_id: "#swagger-ui", deepLinking: true});&lt;/script&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 49 | <code>&lt;/body&gt;</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 50 | <code>&lt;/html&gt;"##,</code> | Markup HTML nhúng cho Swagger, được đưa nguyên dạng vào response tài liệu. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 52 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 53 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 54 | <code>fn document(state: &amp;AppState) -&gt; ApiResult&lt;Value&gt; {</code> | Khai báo hàm `document`. Phần sau -> là kiểu kết quả `ApiResult<Value>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut contract: Value = serde_json::from_str(DOC)</code> | `let mut` gắn tên `contract` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Parse dữ liệu từ tham chiếu chuỗi sang kiểu đích. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::internal("OpenAPI document unavailable"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let paths = contract["paths"]</code> | `let` gắn tên `paths` với kết quả biểu thức bên phải. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_object_mut()</code> | Gọi phương thức `as_object_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::internal("OpenAPI paths unavailable"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let replacement: Map&lt;String, Value&gt; = std::mem::take(paths)</code> | `let` gắn tên `replacement` với kết quả biểu thức bên phải. Kiểu được khai báo là `Map<String, Value>`. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(path, operations)&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let suffix = path.strip_prefix("/api/v1").unwrap_or(&amp;path);</code> | `let` gắn tên `suffix` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let path = match (state.config.api_prefix.as_str(), suffix) {</code> | `let` gắn tên `path` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("", "") =&gt; "/".to_owned(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("", suffix) =&gt; suffix.to_owned(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(prefix, suffix) =&gt; format!("/{prefix}{suffix}"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(path, operations)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;*paths = replacement;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(contract)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 74 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 76 | <code>async fn json_document(State(state): State&lt;AppState&gt;) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `json_document`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;document(&amp;state).map(Json)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 78 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 79 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 80 | <code>async fn yaml_document(State(state): State&lt;AppState&gt;) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Khai báo hàm `yaml_document`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<impl IntoResponse>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// JSON syntax is also a valid YAML 1.2 document.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let body = serde_json::to_string_pretty(&amp;document(&amp;state)?)</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::internal("OpenAPI document unavailable"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(([(CONTENT_TYPE, "application/yaml; charset=utf-8")], body))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 85 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
