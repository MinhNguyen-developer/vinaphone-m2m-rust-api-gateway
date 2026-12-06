# Chú giải src/tests.rs

Dùng router thật trong bộ nhớ để kiểm hợp đồng đường dẫn, JWT và CORS.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/tests.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use axum::{body::Body, http::Request};</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 2 | <code>use chrono::Utc;</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 3 | <code>use serde_json::Value;</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 4 | <code>use sqlx::postgres::PgPoolOptions;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 5 | <code>use tower::ServiceExt;</code> | Đưa tên vào scope từ `tower`, module hoặc crate chỉ rõ trong đường dẫn. |
| 6 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 7 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 8 | <code>use super::*;</code> | Đưa tên vào scope từ `super`, module cha. |
| 9 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 10 | <code>type TestApp = Router;</code> | Khai báo `type` `TestApp` để đặt bí danh cho kiểu có sẵn. |
| 11 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 12 | <code>fn app() -&gt; (AppState, TestApp) {</code> | Khai báo hàm `app`. Phần sau -> là kiểu kết quả `(AppState, TestApp)`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let config = Config::from_lookup(&#124;name&#124; match name {</code> | `let` gắn tên `config` (cấu hình runtime đã được parse) với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"DATABASE_URL" =&gt; Some("postgresql://test@localhost/gateway_test".into()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"JWT_SECRET" =&gt; Some("a-local-fixture-key-for-tests-only".into()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; None,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let pool = PgPoolOptions::new()</code> | `let` gắn tên `pool` (pool PostgreSQL dùng lại kết nối) với kết quả biểu thức bên phải. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.connect_lazy(&amp;config.database_url)</code> | Gọi phương thức `connect_lazy` trên giá trị của dòng trước trong chuỗi xử lý. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let state = AppState::new(pool, config).unwrap();</code> | `let` gắn tên `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(state.clone(), router(state))</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 24 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 25 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 26 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 27 | <code>async fn openapi_routes_are_registered_and_protected() {</code> | Khai báo hàm `openapi_routes_are_registered_and_protected`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Dùng hợp đồng HTTP gốc làm test matrix cho router và xác thực. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (_, app) = app();</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let schema: Value = serde_json::from_str(include_str!("../docs/openapi.json")).unwrap();</code> | `let` gắn tên `schema` với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Parse dữ liệu từ tham chiếu chuỗi sang kiểu đích. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let parameter = regex::Regex::new(r"\{[^}]+\}").unwrap();</code> | `let` gắn tên `parameter` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut total = 0;</code> | `let mut` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 32 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (path, operations) in schema["paths"].as_object().unwrap() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Kiểm JSON là object và mượn bảng trường. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for method in operations.as_object().unwrap().keys() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Kiểm JSON là object và mượn bảng trường. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let path = parameter.replace_all(path, "f8e640f3-91f8-4b10-bec5-98d301fd4f9b");</code> | `let` gắn tên `path` với kết quả biểu thức bên phải. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let method = method.to_ascii_uppercase();</code> | `let` gắn tên `method` với kết quả biểu thức bên phải. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let public = path.ends_with("/auth/login");</code> | `let` gắn tên `public` với kết quả biểu thức bên phải. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let response = app</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.oneshot(</code> | Gọi phương thức `oneshot` trên giá trị của dòng trước trong chuỗi xử lý. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Request::builder()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.method(method.as_str())</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri(path.as_ref())</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("content-type", "application/json")</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(Body::from("{}"))</code> | Gọi phương thức `body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let expected = if public {</code> | `let` gắn tên `expected` với kết quả biểu thức bên phải. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::BAD_REQUEST</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNAUTHORIZED</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(response.status(), expected, "{method} {path}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;total += 1;</code> | Cập nhật `total` (tổng số bản ghi thỏa điều kiện) bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(total, 74);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for method in ["GET", "POST"] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let response = app</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.oneshot(</code> | Gọi phương thức `oneshot` trên giá trị của dòng trước trong chuỗi xử lý. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Request::builder()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.method(method)</code> | Gọi phương thức `method` trên giá trị của dòng trước trong chuỗi xử lý. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri("/api/v1/sync/trigger")</code> | Gọi phương thức `uri` trên giá trị của dòng trước trong chuỗi xử lý. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(Body::empty())</code> | Gọi phương thức `body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{method} cron");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 77 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 78 | <code>async fn expired_and_tampered_jwt_fail_before_queries() {</code> | Khai báo hàm `expired_and_tampered_jwt_fail_before_queries`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (state, app) = app();</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let account = auth::Account {</code> | `let` gắn tên `account` (tài khoản của phiên đã xác thực) với kết quả biểu thức bên phải. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid::new_v4(),</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid::new_v4()`. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;email: "fixture@example.test".to_owned(),</code> | Gán `email` (địa chỉ tài khoản dùng tại bước xác thực) từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expiry = Utc::now().timestamp() - 1;</code> | `let` gắn tên `expiry` (thời điểm hết hạn đã được kiểm kiểu) với kết quả biểu thức bên phải. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expired = auth::issue_token(&amp;state, &amp;account, expiry).unwrap();</code> | `let` gắn tên `expired` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tampered = auth::issue_token(&amp;state, &amp;account, expiry + 60).unwrap();</code> | `let mut` gắn tên `tampered` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tampered.push_str("tampered");</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 88 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for token in [expired, tampered] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let response = app</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.oneshot(</code> | Gọi phương thức `oneshot` trên giá trị của dòng trước trong chuỗi xử lý. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Request::builder()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri("/api/v1/sims")</code> | Gọi phương thức `uri` trên giá trị của dòng trước trong chuỗi xử lý. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("authorization", format!("Bearer {token}"))</code> | Đọc hoặc thêm một header của giao thức HTTP. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(Body::empty())</code> | Gọi phương thức `body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(response.status(), StatusCode::UNAUTHORIZED);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 103 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 104 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 105 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 106 | <code>async fn responds_to_cors_preflight_and_serves_development_swagger() {</code> | Khai báo hàm `responds_to_cors_preflight_and_serves_development_swagger`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (_, app) = app();</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let response = app</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.oneshot(</code> | Gọi phương thức `oneshot` trên giá trị của dòng trước trong chuỗi xử lý. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Request::builder()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.method(Method::OPTIONS)</code> | Gọi phương thức `method` trên giá trị của dòng trước trong chuỗi xử lý. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri("/api/v1/sims")</code> | Gọi phương thức `uri` trên giá trị của dòng trước trong chuỗi xử lý. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("origin", "http://localhost:5173")</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("access-control-request-method", "GET")</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("access-control-request-headers", "authorization")</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(Body::empty())</code> | Gọi phương thức `body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(response.status(), StatusCode::OK);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;response.headers()["access-control-allow-origin"],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"http://localhost:5173"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let response = app</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.oneshot(</code> | Gọi phương thức `oneshot` trên giá trị của dòng trước trong chuỗi xử lý. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Request::builder()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri("/api/docs-json")</code> | Gọi phương thức `uri` trên giá trị của dòng trước trong chuỗi xử lý. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(Body::empty())</code> | Gọi phương thức `body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(response.status(), StatusCode::OK);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 137 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
