# Chú giải src/ai.rs

Ghép route hội thoại, lưu message theo lượt, điều khiển stream, giới hạn yêu cầu và dọn dữ liệu hết hạn.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/ai.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>//! Durable assistant routes. Business writes require a separate action confirmation.</code> | Doc comment đi vào tài liệu Rust của mục bên cạnh. Dấu gạch chéo làm dòng có ý nghĩa tài liệu và không thêm lệnh runtime. |
| 2 | <code>mod actions;</code> | Khai báo module `actions`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 3 | <code>mod agent;</code> | Khai báo module `agent`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 4 | <code>mod domain;</code> | Khai báo module `domain`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 5 | <code>mod imports;</code> | Khai báo module `imports`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 6 | <code>mod query;</code> | Khai báo module `query`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 7 | <code>mod resources;</code> | Khai báo module `resources`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 8 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 9 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 10 | <code>mod tests;</code> | Khai báo module `tests`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 11 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 12 | <code>use std::{</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;collections::{HashMap, HashSet},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;net::{IpAddr, SocketAddr},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::{</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Arc, LazyLock, Mutex,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;atomic::{AtomicUsize, Ordering},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time::{Duration, Instant},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 20 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 21 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 22 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{ConnectInfo, Extension, Path, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{HeaderValue, StatusCode},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::{</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IntoResponse, Response, Sse,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sse::{Event, KeepAlive},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::{get, post},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 31 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 32 | <code>use chrono::{DateTime, SecondsFormat, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 33 | <code>use serde::{Deserialize, Serialize};</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 34 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 35 | <code>use sqlx::{PgConnection, Row};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 36 | <code>use tokio::sync::mpsc;</code> | Đưa tên vào scope từ `tokio`, runtime I/O và các primitive chạy bất đồng bộ. |
| 37 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 38 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 39 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::Account,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query::Params,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 44 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 45 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 46 | <code>use resources::{Lookup, Resolution, SelectedChoice};</code> | Đưa tên vào scope từ `resources`, module hoặc crate chỉ rõ trong đường dẫn. |
| 47 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 48 | <code>const SAFE_FAILURE: &amp;str = "Trợ lý hiện chưa thể xử lý yêu cầu. Vui lòng thử lại sau.";</code> | Khai báo `const` `SAFE_FAILURE` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 49 | <code>const CONVERSATION_MISSING: &amp;str = "Không tìm thấy hội thoại";</code> | Khai báo `const` `CONVERSATION_MISSING` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 50 | <code>const PROCESSING: &amp;str = "Hội thoại đang xử lý; vui lòng chờ hoàn tất";</code> | Khai báo `const` `PROCESSING` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 51 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 52 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/conversations", post(create).get(list))</code> | Gắn HTTP `POST` tại `/ai/conversations` với handler `create`. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/ai/conversations/{id}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;get(conversation).patch(archive).delete(remove),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/conversations/{id}/messages", post(send))</code> | Gắn HTTP `POST` tại `/ai/conversations/{id}/messages` với handler `send`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/conversations/{id}/messages/stream", post(stream))</code> | Gắn HTTP `POST` tại `/ai/conversations/{id}/messages/stream` với handler `stream`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/ai/conversations/{id}/messages/{message}/results/{result}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;get(read_result),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/ai/conversations/{id}/imports",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;post(imports::create).get(imports::list),</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/actions/{id}", get(actions::get))</code> | Gắn HTTP `GET` tại `/ai/actions/{id}` với handler `actions::get`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/actions/{id}/confirm", post(actions::confirm))</code> | Gắn HTTP `POST` tại `/ai/actions/{id}/confirm` với handler `actions::confirm`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/actions/{id}/cancel", post(actions::cancel))</code> | Gắn HTTP `POST` tại `/ai/actions/{id}/cancel` với handler `actions::cancel`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/ai/actions/{id}/export", post(actions::export))</code> | Gắn HTTP `POST` tại `/ai/actions/{id}/export` với handler `actions::export`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 73 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 74 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 75 | <code>fn iso(time: DateTime&lt;Utc&gt;) -&gt; String {</code> | Khai báo hàm `iso`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time.to_rfc3339_opts(SecondsFormat::Millis, true)</code> | Định dạng thời điểm RFC 3339 với độ chính xác và dấu UTC đã chọn. |
| 77 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 78 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 79 | <code>fn uuid(text: &amp;str) -&gt; ApiResult&lt;Uuid&gt; {</code> | Khai báo hàm `uuid`. Phần sau -> là kiểu kết quả `ApiResult<Uuid>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Uuid::parse_str(text)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok()</code> | Gọi phương thức `ok` trên giá trị của dòng trước trong chuỗi xử lý. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;id&#124; id.hyphenated().to_string().eq_ignore_ascii_case(text))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Tạo String từ dạng hiển thị của giá trị. So sánh ASCII mà bỏ qua viết hoa hay viết thường. Cặp dấu thẳng bao đối số của closure. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("Validation failed (uuid is expected)"))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 84 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 85 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 86 | <code>#[derive(Clone, Copy)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy` cho kiểu kế tiếp. |
| 87 | <code>struct Page {</code> | Khai báo `struct` `Page` để nhóm các trường hoặc phần tử thành một kiểu. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;number: i64,</code> | Trường hoặc tham số `number` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;size: i64,</code> | Trường hoặc tham số `size` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 90 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 91 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 92 | <code>impl Page {</code> | Bắt đầu khối impl cho `Page`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn new(number: i64, size: i64, result: bool) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `new`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !(1..=100_000).contains(&amp;number)</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !(1..=100).contains(&amp;size)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. || mở closure không nhận đối số. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; result &amp;&amp; ![20, 50, 100].contains(&amp;size)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Trang hoặc kích thước trang không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self { number, size })</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 102 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn read(params: &amp;Params, size: i64, result: bool) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `read`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fn numeric(value: &amp;str) -&gt; ApiResult&lt;i64&gt; {</code> | Khai báo hàm `numeric`. Phần sau -> là kiểu kết quả `ApiResult<i64>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let number = value</code> | `let` gắn tên `number` với kết quả biểu thức bên phải. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.trim()</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.parse::&lt;f64&gt;()</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("Trang hoặc kích thước trang không hợp lệ"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !number.is_finite() &#124;&#124; number.fract() != 0.0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Trang hoặc kích thước trang không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(number as i64)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Toán tử as chuyển kiểu số tường minh. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::new(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;params.get("page").map(numeric).transpose()?.unwrap_or(1),</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;params</code> | Đưa tên `params` từ nhóm use vào scope của file. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get("pageSize")</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(numeric)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()?</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(size),</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result,</code> | Đưa tên `result` từ nhóm use vào scope của file. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 124 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn offset(self) -&gt; i64 {</code> | Khai báo hàm `offset`. Phần sau -> là kiểu kết quả `i64`, số nguyên có dấu 64 bit. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(self.number - 1) * self.size</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 128 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn listing(self, data: Vec&lt;Value&gt;, total: i64) -&gt; Value {</code> | Khai báo hàm `listing`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"data":data,"total":total,"page":self.number,"pageSize":self.size})</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 132 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 133 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 134 | <code>#[derive(Default)]</code> | Thuộc tính derive sinh phần cài các trait `Default` cho kiểu kế tiếp. |
| 135 | <code>struct Limits {</code> | Khai báo `struct` `Limits` để nhóm các trường hoặc phần tử thành một kiểu. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;active: HashSet&lt;Uuid&gt;,</code> | Trường hoặc tham số `active` có kiểu `HashSet<Uuid>`. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;turns: HashMap&lt;Uuid, Vec&lt;Instant&gt;&gt;,</code> | Trường hoặc tham số `turns` có kiểu `HashMap<Uuid, Vec<Instant>>`. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;results: HashMap&lt;ResultTracker, ResultWindow&gt;,</code> | Trường hoặc tham số `results` có kiểu `HashMap<ResultTracker, ResultWindow>`. |
| 139 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 140 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 141 | <code>static LIMITS: LazyLock&lt;Mutex&lt;Limits&gt;&gt; = LazyLock::new(&#124;&#124; Mutex::new(Limits::default()));</code> | Khai báo `static` `LIMITS` để giữ một giá trị tồn tại trong toàn thời gian chạy. || mở closure không nhận đối số. |
| 142 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 143 | <code>struct Slot(Uuid);</code> | Khai báo `struct` `Slot` để nhóm các trường hoặc phần tử thành một kiểu. |
| 144 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 145 | <code>fn prune(entries: &amp;mut HashMap&lt;Uuid, Vec&lt;Instant&gt;&gt;, now: Instant) {</code> | Khai báo hàm `prune`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;entries.retain(&#124;_, times&#124; {</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;times.retain(&#124;time&#124; now.duration_since(*time) &lt; Duration::from_secs(60));</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!times.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 150 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 151 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 152 | <code>impl Slot {</code> | Bắt đầu khối impl cho `Slot`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn acquire(account: Uuid) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `acquire`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut limits = LIMITS.lock().unwrap_or_else(&#124;error&#124; error.into_inner());</code> | `let mut` gắn tên `limits` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Cặp dấu thẳng bao đối số của closure. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let now = Instant::now();</code> | `let` gắn tên `now` với kết quả biểu thức bên phải. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;prune(&amp;mut limits.turns, now);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if limits.active.contains(&amp;account)</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; limits.active.len() &gt;= 4</code> | || mở closure không nhận đối số. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; limits</code> | || mở closure không nhận đối số. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.turns</code> | Gọi phương thức `turns` trên giá trị của dòng trước trong chuỗi xử lý. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(&amp;account)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;times&#124; times.len() &gt;= 10)</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::with_status(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Chọn status code HTTP cùng thông điệp lỗi. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::TOO_MANY_REQUESTS,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Trợ lý đang bận hoặc bạn đã đạt giới hạn tin nhắn. Vui lòng thử lại sau.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;limits.turns.entry(account).or_default().push(now);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;limits.active.insert(account);</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self(account))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 173 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 174 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 175 | <code>impl Drop for Slot {</code> | Bắt đầu khối impl cho `Drop for Slot`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn drop(&amp;mut self) {</code> | Khai báo hàm `drop`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LIMITS</code> | Đưa tên `LIMITS` từ nhóm use vào scope của file. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.lock()</code> | Gọi phương thức `lock` trên giá trị của dòng trước trong chuỗi xử lý. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;error&#124; error.into_inner())</code> | Cặp dấu thẳng bao đối số của closure. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.active</code> | Gọi phương thức `active` trên giá trị của dòng trước trong chuỗi xử lý. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.remove(&amp;self.0);</code> | Bỏ mục khỏi collection và có thể nhận lại giá trị cũ. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 183 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 184 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 185 | <code>#[derive(Eq, Hash, PartialEq)]</code> | Thuộc tính derive sinh phần cài các trait `Eq`, `Hash`, `PartialEq` cho kiểu kế tiếp. |
| 186 | <code>enum ResultTracker {</code> | Khai báo `enum` `ResultTracker` để định nghĩa tập biến thể hữu hạn. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Peer(IpAddr),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Account(Uuid),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 189 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 190 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 191 | <code>struct ResultWindow {</code> | Khai báo `struct` `ResultWindow` để nhóm các trường hoặc phần tử thành một kiểu. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;hits: Vec&lt;Instant&gt;,</code> | Trường hoặc tham số `hits` có kiểu `Vec<Instant>` là danh sách có thể tăng độ dài. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resets: Instant,</code> | Trường hoặc tham số `resets` có kiểu `Instant`. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;blocked_until: Option&lt;Instant&gt;,</code> | Trường hoặc tham số `blocked_until` có kiểu `Option<Instant>` cho phép có dữ liệu hoặc None. |
| 195 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 196 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 197 | <code>enum Rate {</code> | Khai báo `enum` `Rate` để định nghĩa tập biến thể hữu hạn. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Allowed { remaining: usize, reset: u64 },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Blocked { retry_after: u64 },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 200 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 201 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 202 | <code>fn remaining_seconds(until: Instant, now: Instant) -&gt; u64 {</code> | Khai báo hàm `remaining_seconds`. Phần sau -> là kiểu kết quả `u64`, số nguyên không dấu 64 bit. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let remaining = until.saturating_duration_since(now);</code> | `let` gắn tên `remaining` với kết quả biểu thức bên phải. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;remaining.as_secs() + u64::from(remaining.subsec_nanos() &gt; 0)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 205 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 206 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 207 | <code>fn limit_result(tracker: ResultTracker) -&gt; Rate {</code> | Khai báo hàm `limit_result`. Phần sau -> là kiểu kết quả `Rate`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut limits = LIMITS.lock().unwrap_or_else(&#124;error&#124; error.into_inner());</code> | `let mut` gắn tên `limits` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Cặp dấu thẳng bao đối số của closure. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let now = Instant::now();</code> | `let` gắn tên `now` với kết quả biểu thức bên phải. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ttl = Duration::from_secs(60);</code> | `let` gắn tên `ttl` (thời hạn hiệu lực của trạng thái) với kết quả biểu thức bên phải. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;limits.results.retain(&#124;_, window&#124; {</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;window.blocked_until.is_some_and(&#124;until&#124; until &gt; now)</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; window</code> | || mở closure không nhận đối số. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.hits</code> | Gọi phương thức `hits` trên giá trị của dòng trước trong chuỗi xử lý. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.last()</code> | Gọi phương thức `last` trên giá trị của dòng trước trong chuỗi xử lý. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;hit&#124; now.duration_since(*hit) &lt; ttl)</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let window = limits</code> | `let` gắn tên `window` với kết quả biểu thức bên phải. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.results</code> | Gọi phương thức `results` trên giá trị của dòng trước trong chuỗi xử lý. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.entry(tracker)</code> | Gọi phương thức `entry` trên giá trị của dòng trước trong chuỗi xử lý. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_insert_with(&#124;&#124; ResultWindow {</code> | || mở closure không nhận đối số. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;hits: Vec::new(),</code> | Trường hoặc tham số `hits` có kiểu `Vec::new()`. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resets: now + ttl,</code> | Gán `resets` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;blocked_until: None,</code> | Trường hoặc tham số `blocked_until` có kiểu `None`. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(until) = window.blocked_until {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if until &gt; now {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Rate::Blocked {</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_after: remaining_seconds(until, now),</code> | Gán `retry_after` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;window.blocked_until = None;</code> | Cập nhật `window.blocked_until` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;window.hits.clear();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if window.resets &lt;= now {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;window.resets = now + ttl;</code> | Cập nhật `window.resets` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;window.hits.retain(&#124;hit&#124; now.duration_since(*hit) &lt; ttl);</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if window.hits.len() &gt;= 100 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;window.blocked_until = Some(now + ttl);</code> | Cập nhật `window.blocked_until` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Rate::Blocked {</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_after: ttl.as_secs(),</code> | Gán `retry_after` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;window.hits.push(now);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Rate::Allowed {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;remaining: 100 - window.hits.len(),</code> | Gán `remaining` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reset: remaining_seconds(window.resets, now),</code> | Gán `reset` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 250 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 251 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 252 | <code>const STREAM_BUFFER: usize = 65_536;</code> | Khai báo `const` `STREAM_BUFFER` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 253 | <code>const FRAME_OVERHEAD: usize = 24;</code> | Khai báo `const` `FRAME_OVERHEAD` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 254 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 255 | <code>struct StreamOutput {</code> | Khai báo `struct` `StreamOutput` để nhóm các trường hoặc phần tử thành một kiểu. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sender: mpsc::UnboundedSender&lt;String&gt;,</code> | Gán `sender` (đầu gửi thông báo giữa các task) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;buffered: Arc&lt;AtomicUsize&gt;,</code> | Trường hoặc tham số `buffered` có kiểu `Arc<AtomicUsize>` chia sẻ quyền sở hữu bằng đếm tham chiếu thread-safe. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation_id: Uuid,</code> | Trường hoặc tham số `conversation_id` (UUID hội thoại giới hạn phạm vi message, action và import) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request_id: Uuid,</code> | Trường hoặc tham số `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;debug: bool,</code> | Trường hoặc tham số `debug` có kiểu `bool`, giá trị đúng hoặc sai. |
| 261 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 262 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 263 | <code>#[derive(Clone, Default)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Default` cho kiểu kế tiếp. |
| 264 | <code>struct Emitter(Option&lt;Arc&lt;Mutex&lt;Option&lt;StreamOutput&gt;&gt;&gt;&gt;);</code> | Khai báo `struct` `Emitter` để nhóm các trường hoặc phần tử thành một kiểu. |
| 265 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 266 | <code>fn stream_data(id: Uuid, request: Uuid, mut event: Value) -&gt; String {</code> | Khai báo hàm `stream_data`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;event["conversationId"] = json!(id);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;event["requestId"] = json!(request);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;event.to_string()</code> | Tạo String từ dạng hiển thị của giá trị. |
| 270 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 271 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 272 | <code>impl Emitter {</code> | Bắt đầu khối impl cho `Emitter`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn emit(&amp;self, event: Value) {</code> | Khai báo hàm `emit`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(output) = &amp;self.0 else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut guard = output.lock().unwrap_or_else(&#124;error&#124; error.into_inner());</code> | `let mut` gắn tên `guard` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Cặp dấu thẳng bao đối số của closure. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(output) = guard.as_ref() else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !output.debug &amp;&amp; event["type"] == "activity" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let data = stream_data(output.conversation_id, output.request_id, event);</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let size = data.len() + FRAME_OVERHEAD;</code> | `let` gắn tên `size` với kết quả biểu thức bên phải. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let queued = output.buffered.fetch_add(size, Ordering::Relaxed);</code> | `let` gắn tên `queued` với kết quả biểu thức bên phải. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if queued + size &gt; STREAM_BUFFER &#124;&#124; output.sender.send(data).is_err() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Gửi thông điệp, HTTP request hay email tùy loại receiver. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// A disconnected or slow reader is detached. The durable turn continues.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;output.buffered.fetch_sub(size, Ordering::Relaxed);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;guard.take();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 293 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 294 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 295 | <code>struct Conversation {</code> | Khai báo `struct` `Conversation` để nhóm các trường hoặc phần tử thành một kiểu. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;title: String,</code> | Trường hoặc tham số `title` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;archived_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `archived_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;updated_at: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `updated_at` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;last_activity_at: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `last_activity_at` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;active_turn_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `active_turn_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;lease_expires_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `lease_expires_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 303 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 304 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 305 | <code>impl Conversation {</code> | Bắt đầu khối impl cho `Conversation`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from_row(row: &amp;sqlx::postgres::PgRow) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `from_row`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: row.try_get("id")?,</code> | Gán `id` (khóa định danh duy nhất của bản ghi) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;title: row.try_get("title")?,</code> | Gán `title` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;archived_at: row.try_get("archived_at")?,</code> | Gán `archived_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;updated_at: row.try_get("updated_at")?,</code> | Gán `updated_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_activity_at: row.try_get("last_activity_at")?,</code> | Gán `last_activity_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active_turn_id: row.try_get("active_turn_id")?,</code> | Gán `active_turn_id` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;lease_expires_at: row.try_get("lease_expires_at")?,</code> | Gán `lease_expires_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 317 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn view(&amp;self) -&gt; Value {</code> | Khai báo hàm `view`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"id":self.id,"title":self.title,"updatedAt":iso(self.updated_at),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"archivedAt":self.archived_at.map(iso),"lastActivityAt":iso(self.last_activity_at)})</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 322 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn idle(&amp;self) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `idle`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.active_turn_id.is_some()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.lease_expires_at</code> | Gọi phương thức `lease_expires_at` trên giá trị của dòng trước trong chuỗi xử lý. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;lease&#124; lease &gt; Utc::now())</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(PROCESSING));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 333 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 334 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 335 | <code>async fn locked_conversation(</code> | Khai báo hàm `locked_conversation`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 339 | <code>) -&gt; ApiResult&lt;Conversation&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row =</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SELECT * FROM ai_conversations WHERE account_id=$1 AND id=$2 FOR UPDATE")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(CONVERSATION_MISSING))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Conversation::from_row(&amp;row)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 348 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 349 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 350 | <code>async fn ensure_conversation(db: &amp;mut PgConnection, account: Uuid, id: Uuid) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `ensure_conversation`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if sqlx::query_scalar::&lt;_, bool&gt;(</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo truy vấn trả về một cột mỗi hàng. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT EXISTS(SELECT 1 FROM ai_conversations WHERE account_id=$1 AND id=$2)",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Err(ApiError::not_found(CONVERSATION_MISSING))</code> | Bọc lỗi vào Result để caller xử lý theo kiểu. |
| 362 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 363 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 364 | <code>async fn touch(db: &amp;mut PgConnection, account: Uuid, id: Uuid) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `touch`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_conversations SET last_activity_at=clock_timestamp(), updated_at=clock_timestamp() WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 368 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 369 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 370 | <code>async fn create(State(state): State&lt;AppState&gt;, account: Account) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Khai báo hàm `create`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<impl IntoResponse>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query(</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO ai_conversations(id,account_id,updated_at) VALUES($1,$2,now()) RETURNING *",</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;state.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(Conversation::from_row(&amp;row)?.view()),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 382 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 383 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 384 | <code>async fn list(</code> | Khai báo hàm `list`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 388 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::read(&amp;params, 20, false)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let archived = match params.get("archived") {</code> | `let` gắn tên `archived` với kết quả biểu thức bên phải. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None &#124; Some("false") =&gt; false,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some("true") =&gt; true,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; return Err(ApiError::bad("archived must be a boolean value")),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expire_abandoned(&amp;mut db, account.id, None, Utc::now()).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let total = sqlx::query_scalar::&lt;_, i64&gt;("SELECT count(*) FROM ai_conversations WHERE account_id=$1 AND (archived_at IS NOT NULL)=$2")</code> | `let` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(archived).fetch_one(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = sqlx::query("SELECT * FROM ai_conversations WHERE account_id=$1 AND (archived_at IS NOT NULL)=$2 ORDER BY last_activity_at DESC, id DESC LIMIT $3 OFFSET $4")</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(archived).bind(page.size).bind(page.offset()).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let data = rows</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;row&#124; Ok(Conversation::from_row(row)?.view()))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;ApiResult&lt;Vec&lt;_&gt;&gt;&gt;()?;</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(page.listing(data, total)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 407 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 408 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 409 | <code>async fn conversation(</code> | Khai báo hàm `conversation`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 414 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::read(&amp;params, 50, false)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query("SELECT * FROM ai_conversations WHERE account_id=$1 AND id=$2")</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found(CONVERSATION_MISSING))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = Conversation::from_row(&amp;row)?;</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expire_abandoned(&amp;mut db, account.id, Some(id), Utc::now()).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let total = sqlx::query_scalar::&lt;_, i64&gt;("SELECT count(*) FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND role IN ('user','assistant')")</code> | `let` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(id).fetch_one(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let messages = sqlx::query("SELECT * FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND role IN ('user','assistant') ORDER BY created_at DESC,id DESC LIMIT $3 OFFSET $4")</code> | `let` gắn tên `messages` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(id).bind(page.size).bind(page.offset()).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let messages = messages</code> | `let` gắn tên `messages` với kết quả biểu thức bên phải. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rev()</code> | Gọi phương thức `rev` trên giá trị của dòng trước trong chuỗi xử lý. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(message_view)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;ApiResult&lt;Vec&lt;_&gt;&gt;&gt;()?;</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let action_ids = messages</code> | `let` gắn tên `action_ids` với kết quả biểu thức bên phải. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;message&#124; message["actionId"].as_str()?.parse().ok())</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Cặp dấu thẳng bao đối số của closure. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;Uuid&gt;&gt;();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let actions = actions::for_messages(&amp;mut db, account.id, id, &amp;action_ids).await?;</code> | `let` gắn tên `actions` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"id":id,"title":row.title,"archivedAt":row.archived_at.map(iso),</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"total":total,"page":page.number,"pageSize":page.size,"messages":messages,"actions":actions}),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 445 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 446 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 447 | <code>#[derive(Default, Serialize, Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Default`, `Serialize`, `Deserialize` cho kiểu kế tiếp. |
| 448 | <code>struct ReadEnvelope {</code> | Khai báo `struct` `ReadEnvelope` để nhóm các trường hoặc phần tử thành một kiểu. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Vec::is_empty")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;queries: Vec&lt;query::StoredQuery&gt;,</code> | Trường hoặc tham số `queries` có kiểu `Vec<query::StoredQuery>` là danh sách có thể tăng độ dài. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution: Option&lt;Resolution&gt;,</code> | Trường hoặc tham số `resolution` có kiểu `Option<Resolution>` cho phép có dữ liệu hoặc None. |
| 453 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 454 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 455 | <code>fn read_envelope(payload: &amp;Value) -&gt; ApiResult&lt;ReadEnvelope&gt; {</code> | Khai báo hàm `read_envelope`. Phần sau -> là kiểu kết quả `ApiResult<ReadEnvelope>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let envelope = Value::Object(</code> | `let` gắn tên `envelope` với kết quả biểu thức bên phải. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;["queries", "resolution"]</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;key&#124; {</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Cặp dấu thẳng bao đối số của closure. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload</code> | Dùng `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(key)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; (key.to_string(), value.clone()))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Tạo String từ dạng hiển thị của giá trị. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect(),</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if envelope.to_string().len() &gt; 65536 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo String từ dạng hiển thị của giá trị. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(invalid_reads());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let envelope: ReadEnvelope = serde_json::from_value(envelope).map_err(&#124;_&#124; invalid_reads())?;</code> | `let` gắn tên `envelope` với kết quả biểu thức bên phải. Kiểu được khai báo là `ReadEnvelope`. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut ids = HashSet::new();</code> | `let mut` gắn tên `ids` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if envelope.queries.len() &gt; 8</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; envelope</code> | || mở closure không nhận đối số. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.queries</code> | Gọi phương thức `queries` trên giá trị của dòng trước trong chuỗi xử lý. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;query&#124; !ids.insert(query.id) &#124;&#124; query.validate().is_err())</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; envelope</code> | || mở closure không nhận đối số. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.resolution</code> | Gọi phương thức `resolution` trên giá trị của dòng trước trong chuỗi xử lý. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;resolution&#124; resolution.validate().is_err())</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 481 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(invalid_reads());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 482 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(envelope)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 484 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 485 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 486 | <code>fn invalid_reads() -&gt; ApiError {</code> | Khai báo hàm `invalid_reads`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::bad("Kết quả truy vấn không hợp lệ hoặc vượt giới hạn 8 truy vấn / 64 KiB")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 488 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 489 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 490 | <code>fn message_view(row: &amp;sqlx::postgres::PgRow) -&gt; ApiResult&lt;Value&gt; {</code> | Khai báo hàm `message_view`. Phần sau -> là kiểu kết quả `ApiResult<Value>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let role: String = row.try_get("role")?;</code> | `let` gắn tên `role` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status: String = row.try_get("status")?;</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let payload: Option&lt;Value&gt; = row.try_get("payload")?;</code> | `let` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Kiểu được khai báo là `Option<Value>` cho phép có dữ liệu hoặc None. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let payload = payload.unwrap_or_default();</code> | `let` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut value = json!({"id":row.try_get::&lt;Uuid,_&gt;("id")?, "requestId":row.try_get::&lt;Uuid,_&gt;("request_id")?,</code> | `let mut` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 496 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"role":role,"content":row.try_get::&lt;String,_&gt;("content")?,"status":status,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 497 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"createdAt":iso(row.try_get("created_at")?)});</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if payload["importId"].is_string() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for key in ["importId", "importName", "importTotal"] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(item) = payload.get(key) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 501 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value[key] = item.clone();</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 502 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if payload["actionId"].is_string() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value["actionId"] = payload["actionId"].clone();</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if payload["exportColumns"].is_array() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value["exportColumns"] = payload["exportColumns"].clone();</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if role == "assistant" &amp;&amp; status == "completed" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let reads = read_envelope(&amp;payload)?;</code> | `let` gắn tên `reads` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !reads.queries.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value["queryResults"] = json!(</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reads</code> | Dùng `reads` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.queries</code> | Gọi phương thức `queries` trên giá trị của dòng trước trong chuỗi xử lý. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;query&#124; query.initial)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(resolution) = reads.resolution {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value["resolution"] = resolution.public();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 524 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 525 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 526 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(value)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 527 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 528 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 529 | <code>#[derive(Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Deserialize` cho kiểu kế tiếp. |
| 530 | <code>struct ArchiveBody {</code> | Khai báo `struct` `ArchiveBody` để nhóm các trường hoặc phần tử thành một kiểu. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;archived: bool,</code> | Trường hoặc tham số `archived` có kiểu `bool`, giá trị đúng hoặc sai. |
| 532 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 533 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 534 | <code>async fn archive(</code> | Khai báo hàm `archive`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(input): Json&lt;Value&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 539 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 540 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let input: ArchiveBody = serde_json::from_value(input)</code> | `let` gắn tên `input` với kết quả biểu thức bên phải. Kiểu được khai báo là `ArchiveBody`. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("archived must be a boolean value"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = locked_conversation(&amp;mut db, account.id, id).await?;</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;row.idle()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let view = if row.archived_at.is_some() == input.archived {</code> | `let` gắn tên `view` với kết quả biểu thức bên phải. Kiểm tra Option có chứa giá trị. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row.view()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query("UPDATE ai_conversations SET archived_at=CASE WHEN $3 THEN now() END,last_activity_at=now(),updated_at=now() WHERE account_id=$1 AND id=$2 RETURNING *")</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(id).bind(input.archived).fetch_one(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Conversation::from_row(&amp;row)?.view()</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(view))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 555 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 556 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 557 | <code>async fn remove(</code> | Khai báo hàm `remove`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 561 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;locked_conversation(&amp;mut db, account.id, id).await?.idle()?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM ai_conversations WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({"id":id,"deleted":true})))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 572 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 573 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 574 | <code>#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `PartialEq`, `Eq`, `Serialize` cho kiểu kế tiếp. |
| 575 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 576 | <code>struct Selection {</code> | Khai báo `struct` `Selection` để nhóm các trường hoặc phần tử thành một kiểu. |
| 577 | <code>&nbsp;&nbsp;&nbsp;&nbsp;source_message_id: Uuid,</code> | Trường hoặc tham số `source_message_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution_id: Uuid,</code> | Trường hoặc tham số `resolution_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 579 | <code>&nbsp;&nbsp;&nbsp;&nbsp;candidate_id: Uuid,</code> | Trường hoặc tham số `candidate_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 580 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 581 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 582 | <code>#[derive(Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Deserialize` cho kiểu kế tiếp. |
| 583 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 584 | <code>struct MessageInput {</code> | Khai báo `struct` `MessageInput` để nhóm các trường hoặc phần tử thành một kiểu. |
| 585 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request_id: Uuid,</code> | Trường hoặc tham số `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 586 | <code>&nbsp;&nbsp;&nbsp;&nbsp;content: String,</code> | Trường hoặc tham số `content` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 587 | <code>&nbsp;&nbsp;&nbsp;&nbsp;import_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `import_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 588 | <code>&nbsp;&nbsp;&nbsp;&nbsp;selection: Option&lt;Selection&gt;,</code> | Trường hoặc tham số `selection` có kiểu `Option<Selection>` cho phép có dữ liệu hoặc None. |
| 589 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 590 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 591 | <code>impl MessageInput {</code> | Bắt đầu khối impl cho `MessageInput`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 592 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn parse(input: Value) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `parse`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 593 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if input.get("selection").is_some_and(Value::is_null) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm điều kiện chỉ khi Option chứa Some. |
| 594 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Lựa chọn tài nguyên không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 595 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 596 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut input: Self = serde_json::from_value(input)</code> | `let mut` gắn tên `input` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Self`. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. |
| 597 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::bad("Nội dung yêu cầu không hợp lệ"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 598 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;input.content = input.content.trim().to_owned();</code> | Cập nhật `input.content` bằng toán tử `=` từ kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 599 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if input.content.is_empty() &#124;&#124; input.content.encode_utf16().count() &gt; 6000 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 600 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Nội dung phải từ 1 đến 6000 ký tự"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 601 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 602 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let uuid_v4 =</code> | `let` gắn tên `uuid_v4` với kết quả biểu thức bên phải. |
| 603 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;id: Uuid&#124; id.get_version_num() == 4 &amp;&amp; id.get_variant() == uuid::Variant::RFC4122;</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 604 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !uuid_v4(input.request_id)</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 605 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; input.import_id.is_some_and(&#124;id&#124; !uuid_v4(id))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 606 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; input.selection.as_ref().is_some_and(&#124;choice&#124; {</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 607 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;[</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 608 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;choice.source_message_id,</code> | Dùng `choice.source_message_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 609 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;choice.resolution_id,</code> | Dùng `choice.resolution_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 610 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;choice.candidate_id,</code> | Dùng `choice.candidate_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 611 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 612 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 613 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;id&#124; !uuid_v4(id))</code> | Cặp dấu thẳng bao đối số của closure. |
| 614 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 615 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 616 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Validation failed (uuid v4 is expected)"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 617 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 618 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(input)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 619 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 620 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 621 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 622 | <code>#[derive(Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize` cho kiểu kế tiếp. |
| 623 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 624 | <code>struct TurnOutcome {</code> | Khai báo `struct` `TurnOutcome` để nhóm các trường hoặc phần tử thành một kiểu. |
| 625 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation_id: Uuid,</code> | Trường hoặc tham số `conversation_id` (UUID hội thoại giới hạn phạm vi message, action và import) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 626 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request_id: Uuid,</code> | Trường hoặc tham số `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 627 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: String,</code> | Trường hoặc tham số `status` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 628 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 629 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 630 | <code>impl TurnOutcome {</code> | Bắt đầu khối impl cho `TurnOutcome`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 631 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn new(conversation_id: Uuid, request_id: Uuid, status: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `new`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 632 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 633 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;conversation_id,</code> | Dùng `conversation_id` (UUID hội thoại giới hạn phạm vi message, action và import) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 634 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;request_id,</code> | Dùng `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 635 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: status.into(),</code> | Gán `status` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 636 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 637 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 638 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 639 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 640 | <code>async fn send(</code> | Khai báo hàm `send`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 641 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 642 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 643 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 644 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(input): Json&lt;Value&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 645 | <code>) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 646 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 647 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let input = MessageInput::parse(input)?;</code> | `let` gắn tên `input` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 648 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let outcome = tokio::spawn(run_turn(state, account.id, id, input, Emitter::default()))</code> | `let` gắn tên `outcome` với kết quả biểu thức bên phải. Đăng ký future chạy nền trên Tokio. |
| 649 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 650 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::internal(SAFE_FAILURE))??;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 651 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(outcome)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 652 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 653 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 654 | <code>async fn stream(</code> | Khai báo hàm `stream`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 655 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 656 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 657 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 658 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(input): Json&lt;Value&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 659 | <code>) -&gt; ApiResult&lt;Response&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 660 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 661 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let input = MessageInput::parse(input)?;</code> | `let` gắn tên `input` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 662 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let request = input.request_id;</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. |
| 663 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let debug = matches!(</code> | `let` gắn tên `debug` với kết quả biểu thức bên phải. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 664 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state.config.app_env.as_str(),</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 665 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"development" &#124; "local" &#124; "staging"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 666 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 667 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (sender, mut receiver) = mpsc::unbounded_channel();</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 668 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let buffered = Arc::new(AtomicUsize::new(0));</code> | `let` gắn tên `buffered` với kết quả biểu thức bên phải. |
| 669 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let observer = Emitter(Some(Arc::new(Mutex::new(Some(StreamOutput {</code> | `let` gắn tên `observer` với kết quả biểu thức bên phải. |
| 670 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sender,</code> | Dùng `sender` (đầu gửi thông báo giữa các task) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 671 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;buffered: buffered.clone(),</code> | Gán `buffered` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 672 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;conversation_id: id,</code> | Gán `conversation_id` (UUID hội thoại giới hạn phạm vi message, action và import) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 673 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;request_id: request,</code> | Gán `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 674 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;debug,</code> | Dùng `debug` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 675 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})))));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 676 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tokio::spawn(async move {</code> | Đăng ký future chạy nền trên Tokio. Khối async move chuyển các biến được capture vào future. |
| 677 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let result = run_turn(state, account.id, id, input, observer.clone()).await;</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 678 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match result {</code> | Phân nhánh theo pattern của giá trị. |
| 679 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(result) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 680 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut value = json!({"type":"result","status":result.status});</code> | `let mut` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 681 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if result.request_id != request {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 682 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value["canonicalRequestId"] = json!(result.request_id);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 683 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 684 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;observer.emit(value);</code> | Phát thông báo để tiến độ hoặc phản hồi được quan sát. |
| 685 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 686 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 687 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status = error.status.as_u16();</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 688 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let message = if status &lt; 500 {</code> | `let` gắn tên `message` với kết quả biểu thức bên phải. |
| 689 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error.message().as_str().unwrap_or(SAFE_FAILURE)</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 690 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 691 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SAFE_FAILURE</code> | Dùng `SAFE_FAILURE` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 692 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 693 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;observer.emit(json!({"type":"error","status":status,"message":message}));</code> | Phát thông báo để tiến độ hoặc phản hồi được quan sát. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 694 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 695 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 696 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 697 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn frame(data: String) -&gt; Result&lt;Event, std::convert::Infallible&gt; {</code> | Khai báo hàm `frame`. Phần sau -> là kiểu kết quả `Result<Event, std::convert::Infallible>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 698 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Event::default().event("turn").data(data))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Đặt tên event để client SSE biết cách xử lý. Gắn dữ liệu vào payload của event SSE. |
| 699 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 700 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let events = async_stream::stream! {</code> | `let` gắn tên `events` với kết quả biểu thức bên phải. |
| 701 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield frame(stream_data(id, request, json!({"type":"ready","debug":debug})));</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 702 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;while let Some(data) = receiver.recv().await {</code> | Lặp lại khi điều kiện còn đúng hoặc pattern còn khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 703 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;buffered.fetch_sub(data.len() + FRAME_OVERHEAD, Ordering::Relaxed);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 704 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield frame(data);</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. |
| 705 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 706 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 707 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut response = Sse::new(events)</code> | `let mut` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 708 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.keep_alive(</code> | Gọi phương thức `keep_alive` trên giá trị của dòng trước trong chuỗi xử lý. |
| 709 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;KeepAlive::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 710 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.interval(Duration::from_secs(10))</code> | Gọi phương thức `interval` trên giá trị của dòng trước trong chuỗi xử lý. |
| 711 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.text("ping"),</code> | Gọi phương thức `text` trên giá trị của dòng trước trong chuỗi xử lý. |
| 712 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 713 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_response();</code> | Gọi phương thức `into_response` trên giá trị của dòng trước trong chuỗi xử lý. |
| 714 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response.headers_mut().insert(</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 715 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"cache-control",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 716 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;HeaderValue::from_static("no-cache, no-transform"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 717 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 718 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response</code> | Dùng `response` (phản hồi từ API, database hoặc handler) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 719 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.headers_mut()</code> | Gọi phương thức `headers_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 720 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.insert("x-accel-buffering", HeaderValue::from_static("no"));</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 721 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(response)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 722 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 723 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 724 | <code>struct Context {</code> | Khai báo `struct` `Context` để nhóm các trường hoặc phần tử thành một kiểu. |
| 725 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 726 | <code>&nbsp;&nbsp;&nbsp;&nbsp;lookup: Lookup,</code> | Trường hoặc tham số `lookup` có kiểu `Lookup`. |
| 727 | <code>&nbsp;&nbsp;&nbsp;&nbsp;import_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `import_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 728 | <code>&nbsp;&nbsp;&nbsp;&nbsp;import_total: Option&lt;i32&gt;,</code> | Trường hoặc tham số `import_total` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 729 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query_text: Option&lt;String&gt;,</code> | Trường hoặc tham số `query_text` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 730 | <code>&nbsp;&nbsp;&nbsp;&nbsp;month_source: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `month_source` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 731 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 732 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 733 | <code>struct NewTurn {</code> | Khai báo `struct` `NewTurn` để nhóm các trường hoặc phần tử thành một kiểu. |
| 734 | <code>&nbsp;&nbsp;&nbsp;&nbsp;message_id: Uuid,</code> | Trường hoặc tham số `message_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 735 | <code>&nbsp;&nbsp;&nbsp;&nbsp;history: Vec&lt;Value&gt;,</code> | Trường hoặc tham số `history` có kiểu `Vec<Value>` là danh sách có thể tăng độ dài. |
| 736 | <code>&nbsp;&nbsp;&nbsp;&nbsp;context: Context,</code> | Trường hoặc tham số `context` có kiểu `Context`. |
| 737 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution: Option&lt;Resolution&gt;,</code> | Trường hoặc tham số `resolution` có kiểu `Option<Resolution>` cho phép có dữ liệu hoặc None. |
| 738 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 739 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 740 | <code>enum Claim {</code> | Khai báo `enum` `Claim` để định nghĩa tập biến thể hữu hạn. |
| 741 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Existing(TurnOutcome),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 742 | <code>&nbsp;&nbsp;&nbsp;&nbsp;New(Box&lt;NewTurn&gt;),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 743 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 744 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 745 | <code>async fn lock_account(db: &amp;mut PgConnection, account: Uuid) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `lock_account`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 746 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SELECT id FROM accounts WHERE id=$1 FOR UPDATE")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 747 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 748 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 749 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 750 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 751 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 752 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 753 | <code>async fn claim(state: &amp;AppState, account: Uuid, id: Uuid, input: MessageInput) -&gt; ApiResult&lt;Claim&gt; {</code> | Khai báo hàm `claim`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Claim>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 754 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 755 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET LOCAL statement_timeout = '10s'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 756 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 757 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 758 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// The account row serializes claims across conversations and gateway processes.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 759 | <code>&nbsp;&nbsp;&nbsp;&nbsp;lock_account(&amp;mut db, account).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 760 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let now = Utc::now();</code> | `let` gắn tên `now` với kết quả biểu thức bên phải. |
| 761 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expire_abandoned(&amp;mut db, account, None, now).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 762 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let conversation = locked_conversation(&amp;mut db, account, id).await?;</code> | `let` gắn tên `conversation` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 763 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if conversation.archived_at.is_some() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. |
| 764 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 765 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Hội thoại đã lưu trữ; hãy khôi phục trước khi gửi",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 766 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 767 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 768 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let request = input.request_id;</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. |
| 769 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let existing: Option&lt;(String, String, Option&lt;Value&gt;)&gt; = sqlx::query_as(</code> | `let` gắn tên `existing` với kết quả biểu thức bên phải. Kiểu được khai báo là `Option<(String, String, Option<Value>)>` cho phép có dữ liệu hoặc None. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 770 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT status,content,payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND role='user'")</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 771 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(request).fetch_optional(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 772 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some((status, content, payload)) = existing {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 773 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let payload = payload.unwrap_or_default();</code> | `let` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 774 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let selection = payload</code> | `let` gắn tên `selection` với kết quả biểu thức bên phải. |
| 775 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get("selection")</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 776 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;item&#124; serde_json::from_value::&lt;Selection&gt;(item.clone()).ok());</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. |
| 777 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let stored_import = payload["importId"]</code> | `let` gắn tên `stored_import` với kết quả biểu thức bên phải. |
| 778 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_str()</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 779 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;value&#124; value.parse::&lt;Uuid&gt;().ok());</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Cặp dấu thẳng bao đối số của closure. |
| 780 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if input.selection.is_some() &#124;&#124; selection.is_some() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 781 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if input.selection != selection</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 782 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; input.import_id.is_some() &amp;&amp; input.import_id != stored_import</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 783 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 784 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 785 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Mã yêu cầu đã được dùng cho lựa chọn khác",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 786 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 787 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 788 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if content != input.content &#124;&#124; input.import_id != stored_import {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 789 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 790 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Mã yêu cầu đã được dùng cho nội dung khác",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 791 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 792 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 793 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 794 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(Claim::Existing(TurnOutcome::new(id, request, status)));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 795 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 796 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (content, import_id, resolution) = match input.selection.as_ref() {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 797 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(selection) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 798 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match claim_choice(&amp;mut db, account, id, request, selection, input.import_id).await? {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 799 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Choice::Existing(outcome) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 800 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 801 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(Claim::Existing(outcome));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 802 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 803 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Choice::New(content, resolution) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 804 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(content, resolution.import_id, Some(*resolution))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 805 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 806 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 807 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 808 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; (input.content, input.import_id, None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 809 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 810 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if sqlx::query_scalar::&lt;_, bool&gt;("SELECT EXISTS(SELECT 1 FROM ai_conversations WHERE account_id=$1 AND active_turn_id IS NOT NULL AND lease_expires_at&gt;$2)")</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo truy vấn trả về một cột mỗi hàng. |
| 811 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(now).fetch_one(&amp;mut *db).await?</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 812 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 813 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict("Tài khoản đang có yêu cầu được xử lý. Vui lòng chờ hoàn tất."));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 814 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 815 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let import = if let Some(import_id) = import_id {</code> | `let` gắn tên `import` với kết quả biểu thức bên phải. |
| 816 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (name, total) = sqlx::query_as::&lt;_, (String, i32)&gt;("SELECT filename,sim_count FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 AND id=$3")</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 817 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(import_id).fetch_optional(&amp;mut *db).await?</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 818 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found("Danh sách nhập không thuộc hội thoại"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 819 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some((import_id, name, total))</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 820 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 821 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 822 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 823 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (query_text, month_source) = if resolution.is_none() &amp;&amp; agent::month_only(&amp;content) {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 824 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;month_context(&amp;mut db, account, id).await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 825 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 826 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(None, None)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 827 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 828 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let proposed_title = content</code> | `let` gắn tên `proposed_title` với kết quả biểu thức bên phải. |
| 829 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.split_whitespace()</code> | Gọi phương thức `split_whitespace` trên giá trị của dòng trước trong chuỗi xử lý. |
| 830 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 831 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join(" ")</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 832 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chars()</code> | Gọi phương thức `chars` trên giá trị của dòng trước trong chuỗi xử lý. |
| 833 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.take(100)</code> | Gọi phương thức `take` trên giá trị của dòng trước trong chuỗi xử lý. |
| 834 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;String&gt;();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 835 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let lock = sqlx::query("UPDATE ai_conversations c SET active_turn_id=$3,lease_expires_at=$4,last_activity_at=$5,updated_at=$5,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 836 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;title=CASE WHEN EXISTS(SELECT 1 FROM ai_messages m WHERE m.account_id=$1 AND m.conversation_id=$2 AND m.role='user') THEN c.title ELSE $6 END</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 837 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE c.account_id=$1 AND c.id=$2 AND c.active_turn_id IS NULL")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 838 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(request).bind(now + chrono::Duration::seconds(60)).bind(now).bind(proposed_title)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 839 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db).await?;</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 840 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if lock.rows_affected() != 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 841 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 842 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Hội thoại đang xử lý yêu cầu khác. Vui lòng thử lại sau.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 843 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 844 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 845 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut payload = json!({});</code> | `let mut` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 846 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(selection) = input.selection {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 847 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload["selection"] = json!(selection);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 848 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 849 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some((import, name, total)) = &amp;import {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 850 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload["importId"] = json!(import);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 851 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload["importName"] = json!(name);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 852 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload["importTotal"] = json!(total);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 853 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 854 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let message_id = Uuid::new_v4();</code> | `let` gắn tên `message_id` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 855 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content,payload) VALUES($1,$2,$3,$4,'user','processing',$5,$6)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 856 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(message_id).bind(account).bind(id).bind(request).bind(&amp;content).bind(payload).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 857 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let history: Vec&lt;(String, String)&gt; = sqlx::query_as("SELECT role,content FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND status='completed' AND role IN ('user','assistant') ORDER BY created_at DESC,id DESC LIMIT 23")</code> | `let` gắn tên `history` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<(String, String)>` là danh sách có thể tăng độ dài. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 858 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 859 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 860 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut history: Vec&lt;Value&gt; = history</code> | `let mut` gắn tên `history` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<Value>` là danh sách có thể tăng độ dài. |
| 861 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 862 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rev()</code> | Gọi phương thức `rev` trên giá trị của dòng trước trong chuỗi xử lý. |
| 863 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(role, content)&#124; json!({"role":role,"content":cap_text(&amp;content, 6000)}))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 864 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 865 | <code>&nbsp;&nbsp;&nbsp;&nbsp;history.push(json!({"role":"user","content":content}));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 866 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let lookup = resolution</code> | `let` gắn tên `lookup` với kết quả biểu thức bên phải. |
| 867 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 868 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;r&#124; r.context.clone())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. |
| 869 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(Lookup {</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 870 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;user_text: content,</code> | Gán `user_text` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 871 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;bindings: Vec::new(),</code> | Trường hoặc tham số `bindings` có kiểu `Vec::new()`. |
| 872 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 873 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Claim::New(Box::new(NewTurn {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 874 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message_id,</code> | Dùng `message_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 875 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;history,</code> | Dùng `history` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 876 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resolution,</code> | Dùng `resolution` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 877 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;context: Context {</code> | Trường hoặc tham số `context` có kiểu `Context {`. |
| 878 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;conversation: id,</code> | Gán `conversation` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 879 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;lookup,</code> | Dùng `lookup` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 880 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;import_id,</code> | Dùng `import_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 881 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;import_total: import.map(&#124;(_, _, total)&#124; total),</code> | Gán `import_total` từ biểu thức bên phải trong struct hoặc tham số có tên. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 882 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query_text,</code> | Dùng `query_text` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 883 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;month_source,</code> | Dùng `month_source` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 884 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 885 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 886 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 887 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 888 | <code>fn cap_text(input: &amp;str, max_units: usize) -&gt; &amp;str {</code> | Khai báo hàm `cap_text`. Phần sau -> là kiểu kết quả `&str` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 889 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut units = 0;</code> | `let mut` gắn tên `units` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 890 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (index, character) in input.char_indices() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 891 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;units += character.len_utf16();</code> | Cập nhật `units` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 892 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if units &gt; max_units {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 893 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return &amp;input[..index];</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 894 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 895 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 896 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input</code> | Dùng `input` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 897 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 898 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 899 | <code>#[derive(Serialize, Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize`, `Deserialize` cho kiểu kế tiếp. |
| 900 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 901 | <code>struct MonthClarification {</code> | Khai báo `struct` `MonthClarification` để nhóm các trường hoặc phần tử thành một kiểu. |
| 902 | <code>&nbsp;&nbsp;&nbsp;&nbsp;version: u8,</code> | Trường hoặc tham số `version` có kiểu `u8`. |
| 903 | <code>&nbsp;&nbsp;&nbsp;&nbsp;source_message_id: Uuid,</code> | Trường hoặc tham số `source_message_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 904 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 905 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 906 | <code>async fn month_context(</code> | Khai báo hàm `month_context`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 907 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 908 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 909 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 910 | <code>) -&gt; ApiResult&lt;(Option&lt;String&gt;, Option&lt;Uuid&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 911 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let previous: Option&lt;(String, String, Option&lt;Value&gt;)&gt; = sqlx::query_as(</code> | `let` gắn tên `previous` với kết quả biểu thức bên phải. Kiểu được khai báo là `Option<(String, String, Option<Value>)>` cho phép có dữ liệu hoặc None. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 912 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT role,status,payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND role IN ('user','assistant') ORDER BY created_at DESC,id DESC LIMIT 1")</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 913 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(conversation).fetch_optional(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 914 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let Some((role, status, Some(payload))) = previous else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 915 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((None, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 916 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 917 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if role != "assistant" &#124;&#124; status != "completed" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 918 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((None, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 919 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 920 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let Ok(marker) =</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 921 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serde_json::from_value::&lt;MonthClarification&gt;(payload["monthClarification"].clone())</code> | Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 922 | <code>&nbsp;&nbsp;&nbsp;&nbsp;else {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 923 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((None, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 924 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 925 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if marker.version != 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 926 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((None, None));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 927 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 928 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let original: Option&lt;String&gt; = sqlx::query_scalar("SELECT content FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='user' AND status='completed'")</code> | `let` gắn tên `original` với kết quả biểu thức bên phải. Kiểu được khai báo là `Option<String>` cho phép có dữ liệu hoặc None. Tạo truy vấn trả về một cột mỗi hàng. |
| 929 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(conversation).bind(marker.source_message_id).fetch_optional(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 930 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let source = original.as_ref().map(&#124;_&#124; marker.source_message_id);</code> | `let` gắn tên `source` với kết quả biểu thức bên phải. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 931 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((original, source))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 932 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 933 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 934 | <code>enum Choice {</code> | Khai báo `enum` `Choice` để định nghĩa tập biến thể hữu hạn. |
| 935 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Existing(TurnOutcome),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 936 | <code>&nbsp;&nbsp;&nbsp;&nbsp;New(String, Box&lt;Resolution&gt;),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 937 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 938 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 939 | <code>async fn claim_choice(</code> | Khai báo hàm `claim_choice`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 940 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 941 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 942 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 943 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request: Uuid,</code> | Trường hoặc tham số `request` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 944 | <code>&nbsp;&nbsp;&nbsp;&nbsp;choice: &amp;Selection,</code> | Trường hoặc tham số `choice` có kiểu `&Selection` là tham chiếu mượn để đọc. |
| 945 | <code>&nbsp;&nbsp;&nbsp;&nbsp;import: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `import` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 946 | <code>) -&gt; ApiResult&lt;Choice&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 947 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let source: Option&lt;Value&gt; = sqlx::query_scalar::&lt;_, Option&lt;Value&gt;&gt;("SELECT payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='assistant' AND status='completed' FOR UPDATE")</code> | `let` gắn tên `source` với kết quả biểu thức bên phải. Kiểu được khai báo là `Option<Value>` cho phép có dữ liệu hoặc None. Tạo truy vấn trả về một cột mỗi hàng. |
| 948 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(choice.source_message_id).fetch_optional(&amp;mut *db).await?.flatten();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Bỏ một lớp lồng trong Option hoặc iterator. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 949 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let Some(mut payload) = source else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 950 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::not_found("Không tìm thấy yêu cầu lựa chọn"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 951 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 952 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut resolution = read_envelope(&amp;payload)?</code> | `let mut` gắn tên `resolution` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 953 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.resolution</code> | Gọi phương thức `resolution` trên giá trị của dòng trước trong chuỗi xử lý. |
| 954 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;r&#124; r.id == choice.resolution_id)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 955 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found("Không tìm thấy yêu cầu lựa chọn"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 956 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if import.is_some() &amp;&amp; import != resolution.import_id {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 957 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 958 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không thể đổi danh sách của yêu cầu đã lưu",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 959 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 960 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 961 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(previous) = &amp;resolution.selection {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 962 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if previous.candidate_id != choice.candidate_id {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 963 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 964 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Lựa chọn đã được dùng cho tài nguyên khác",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 965 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 966 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 967 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status: String = sqlx::query_scalar("SELECT status FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND role='user'")</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tạo truy vấn trả về một cột mỗi hàng. |
| 968 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(previous.request_id).fetch_optional(db).await?</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 969 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::conflict("Lựa chọn không còn khả dụng"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 970 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(Choice::Existing(TurnOutcome::new(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 971 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 972 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;previous.request_id,</code> | Dùng `previous.request_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 973 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 974 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 975 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 976 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let binding = resources::verify_choice(db, account, &amp;resolution, choice.candidate_id).await?;</code> | `let` gắn tên `binding` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 977 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution.status = "selected".to_string();</code> | Cập nhật `resolution.status` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo String từ dạng hiển thị của giá trị. |
| 978 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution.selected_id = Some(binding.id);</code> | Cập nhật `resolution.selected_id` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 979 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution.selection = Some(SelectedChoice {</code> | Cập nhật `resolution.selection` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 980 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidate_id: binding.id,</code> | Gán `candidate_id` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 981 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;request_id: request,</code> | Gán `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 982 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 983 | <code>&nbsp;&nbsp;&nbsp;&nbsp;payload["resolution"] = json!(resolution);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 984 | <code>&nbsp;&nbsp;&nbsp;&nbsp;read_envelope(&amp;payload)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 985 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_messages SET payload=$4 WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='assistant' AND status='completed'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 986 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(choice.source_message_id).bind(payload).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 987 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let content = format!(</code> | `let` gắn tên `content` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 988 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chọn {}: {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 989 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if resolution.resource == resources::Resource::Groups {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 990 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"nhóm"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 991 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 992 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"mã SIM"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 993 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 994 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;binding.label</code> | Dùng `binding.label` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 995 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 996 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution.context.set(binding);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 997 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Choice::New(content, Box::new(resolution)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 998 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 999 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1000 | <code>async fn run_turn(</code> | Khai báo hàm `run_turn`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1001 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `AppState`, dữ liệu Axum chia sẻ giữa các request. |
| 1002 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1003 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1004 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input: MessageInput,</code> | Trường hoặc tham số `input` có kiểu `MessageInput`. |
| 1005 | <code>&nbsp;&nbsp;&nbsp;&nbsp;emit: Emitter,</code> | Trường hoặc tham số `emit` có kiểu `Emitter`. |
| 1006 | <code>) -&gt; ApiResult&lt;TurnOutcome&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1007 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let request = input.request_id;</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. |
| 1008 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let turn = match claim(&amp;state, account, id, input).await? {</code> | `let` gắn tên `turn` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1009 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Claim::Existing(result) =&gt; return Ok(result),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1010 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Claim::New(turn) =&gt; turn,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1011 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1012 | <code>&nbsp;&nbsp;&nbsp;&nbsp;emit.emit(json!({"type":"accepted"}));</code> | Phát thông báo để tiến độ hoặc phản hồi được quan sát. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1013 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let started = Instant::now();</code> | `let` gắn tên `started` với kết quả biểu thức bên phải. |
| 1014 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = async {</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. |
| 1015 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let _slot = Slot::acquire(account)?;</code> | `let` gắn tên `_slot` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1016 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let result = tokio::time::timeout(</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Chặn thời gian chờ quá giới hạn cấu hình. |
| 1017 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Duration::from_secs(45),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1018 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;agent::run(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1019 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1020 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1021 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;turn.context,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1022 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;turn.history,</code> | Dùng `turn.history` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1023 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;turn.resolution,</code> | Dùng `turn.resolution` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1024 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;emit,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1025 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 1026 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1027 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1028 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::with_status(StatusCode::BAD_GATEWAY, SAFE_FAILURE))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Chọn status code HTTP cùng thông điệp lỗi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 1029 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let result = result?;</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1030 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;finish(&amp;state, account, id, request, turn.message_id, result).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1031 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1032 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1033 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match result {</code> | Phân nhánh theo pattern của giá trị. |
| 1034 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(outcome) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1035 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::info!(%account, conversation_id=%id, request_id=%request, status=%outcome.status, elapsed_ms=started.elapsed().as_millis(), "ai_turn_completed");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 1036 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(outcome)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1037 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1038 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1039 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(%account, conversation_id=%id, request_id=%request, status=%error.status, elapsed_ms=started.elapsed().as_millis(), "ai_turn_failed");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 1040 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fail(&amp;state, account, id, request).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1041 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if [</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1042 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::TOO_MANY_REQUESTS,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1043 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::SERVICE_UNAVAILABLE,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1044 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1045 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.contains(&amp;error.status)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 1046 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1047 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::with_status(error.status, SAFE_FAILURE));</code> | Kết thúc hàm ngay và trả giá trị cho caller. Chọn status code HTTP cùng thông điệp lỗi. |
| 1048 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1049 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(TurnOutcome::new(id, request, "failed"))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1050 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1051 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1052 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1053 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1054 | <code>async fn read_result(</code> | Khai báo hàm `read_result`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1055 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1056 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 1057 | <code>&nbsp;&nbsp;&nbsp;&nbsp;peer: Option&lt;Extension&lt;ConnectInfo&lt;SocketAddr&gt;&gt;&gt;,</code> | Trường hoặc tham số `peer` có kiểu `Option<Extension<ConnectInfo<SocketAddr>>>` cho phép có dữ liệu hoặc None. |
| 1058 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(ids): Path&lt;(String, String, String)&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1059 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 1060 | <code>) -&gt; Response {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1061 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let tracker = peer.map_or(</code> | `let` gắn tên `tracker` với kết quả biểu thức bên phải. |
| 1062 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ResultTracker::Account(account.id),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1063 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;Extension(ConnectInfo(address))&#124; ResultTracker::Peer(address.ip()),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1064 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1065 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (remaining, reset) = match limit_result(tracker) {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 1066 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Rate::Allowed { remaining, reset } =&gt; (remaining, reset),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1067 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Rate::Blocked { retry_after } =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1068 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut response = ApiError::with_status(</code> | `let mut` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Chọn status code HTTP cùng thông điệp lỗi. |
| 1069 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::TOO_MANY_REQUESTS,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1070 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ThrottlerException: Too Many Requests",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1071 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1072 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_response();</code> | Gọi phương thức `into_response` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1073 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;response</code> | Dùng `response` (phản hồi từ API, database hoặc handler) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1074 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.headers_mut()</code> | Gọi phương thức `headers_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1075 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.insert("retry-after", HeaderValue::from(retry_after));</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 1076 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return response;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1077 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1078 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1079 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut response = read_result_body(&amp;state, account.id, ids, &amp;params)</code> | `let mut` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1080 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1081 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_response();</code> | Gọi phương thức `into_response` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1082 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let headers = response.headers_mut();</code> | `let` gắn tên `headers` với kết quả biểu thức bên phải. |
| 1083 | <code>&nbsp;&nbsp;&nbsp;&nbsp;headers.insert("x-ratelimit-limit", HeaderValue::from_static("100"));</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 1084 | <code>&nbsp;&nbsp;&nbsp;&nbsp;headers.insert("x-ratelimit-remaining", HeaderValue::from(remaining));</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 1085 | <code>&nbsp;&nbsp;&nbsp;&nbsp;headers.insert("x-ratelimit-reset", HeaderValue::from(reset));</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 1086 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response</code> | Dùng `response` (phản hồi từ API, database hoặc handler) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1087 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1088 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1089 | <code>async fn read_result_body(</code> | Khai báo hàm `read_result_body`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1090 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 1091 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1092 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(id, message, result): (String, String, String),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1093 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: &amp;Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `&Params` là tham chiếu mượn để đọc. |
| 1094 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1095 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (id, message, result) = (uuid(&amp;id)?, uuid(&amp;message)?, uuid(&amp;result)?);</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1096 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::read(params, 20, true)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1097 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1098 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure_conversation(&amp;mut db, account, id).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1099 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let payload: Option&lt;Value&gt; = sqlx::query_scalar::&lt;_, Option&lt;Value&gt;&gt;("SELECT payload FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='assistant' AND status='completed'")</code> | `let` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Kiểu được khai báo là `Option<Value>` cho phép có dữ liệu hoặc None. Tạo truy vấn trả về một cột mỗi hàng. |
| 1100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(message).fetch_optional(&amp;mut *db).await?.flatten();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Bỏ một lớp lồng trong Option hoặc iterator. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stored = read_envelope(&amp;payload.unwrap_or_default())?</code> | `let` gắn tên `stored` với kết quả biểu thức bên phải. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.queries</code> | Gọi phương thức `queries` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 1104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;stored&#124; stored.id == result)</code> | Cặp dấu thẳng bao đối số của closure. |
| 1105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found("Không tìm thấy kết quả"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 1106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(query::hydrate(state, account, stored, page).await?))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1108 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1109 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1110 | <code>async fn release_lease(</code> | Khai báo hàm `release_lease`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 1112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request: Uuid,</code> | Trường hoặc tham số `request` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1115 | <code>) -&gt; ApiResult&lt;bool&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Ownership and expiration are checked before either durable write.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 1117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query("UPDATE ai_conversations SET active_turn_id=NULL,lease_expires_at=NULL,last_activity_at=clock_timestamp(),updated_at=clock_timestamp() WHERE account_id=$1 AND id=$2 AND active_turn_id=$3 AND lease_expires_at &gt; clock_timestamp()")</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(request).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(result.rows_affected() == 1)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 1120 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1121 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1122 | <code>async fn finish(</code> | Khai báo hàm `finish`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 1124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request: Uuid,</code> | Trường hoặc tham số `request` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;message: Uuid,</code> | Trường hoặc tham số `message` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;result: agent::Outcome,</code> | Gán `result` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1129 | <code>) -&gt; ApiResult&lt;TurnOutcome&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !release_lease(&amp;mut db, account, id, request).await? {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expire_abandoned(&amp;mut db, account, Some(id), Utc::now()).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(TurnOutcome::new(id, request, "failed"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut payload = serde_json::to_value(ReadEnvelope {</code> | `let mut` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Serialize dữ liệu đã có kiểu sang cây giá trị JSON. |
| 1137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;queries: result.queries,</code> | Gán `queries` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resolution: result.resolution,</code> | Gán `resolution` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; invalid_reads())?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 1141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;read_envelope(&amp;payload)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(prepared) = result.prepared {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if payload.get("resolution").is_some() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm tra Option có chứa giá trị. |
| 1144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không thể vừa chọn tài nguyên vừa chuẩn bị thao tác",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload =</code> | Cập nhật `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 1149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"actionId":actions::insert(&amp;mut db, account, id, message, prepared).await?});</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_messages SET status='completed' WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND id=$4 AND role='user' AND status='processing'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(request).bind(message).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(source) = result.month_source {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let source_message_id = source.unwrap_or(message);</code> | `let` gắn tên `source_message_id` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 1155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM ai_messages WHERE account_id=$1 AND conversation_id=$2 AND id=$3 AND role='user' AND status='completed')")</code> | `let` gắn tên `exists` với kết quả biểu thức bên phải. Kiểu được khai báo là `bool`, giá trị đúng hoặc sai. Tạo truy vấn trả về một cột mỗi hàng. |
| 1156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(source_message_id).fetch_one(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !exists {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Yêu cầu gốc để chọn tháng không còn khả dụng",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload["monthClarification"] = json!(MonthClarification {</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;version: 1,</code> | Gán `version` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source_message_id</code> | Dùng `source_message_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(columns) = result.export_columns {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;payload["exportColumns"] = columns;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content,payload) VALUES($1,$2,$3,$4,'assistant','completed',$5,$6)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(account).bind(id).bind(request).bind(cap_text(&amp;result.content, 6000)).bind(payload).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(TurnOutcome::new(id, request, "completed"))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1174 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1175 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1176 | <code>async fn fail(state: &amp;AppState, account: Uuid, id: Uuid, request: Uuid) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `fail`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !release_lease(&amp;mut db, account, id, request).await? {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expire_abandoned(&amp;mut db, account, Some(id), Utc::now()).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_messages SET status='failed' WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3 AND role='user' AND status='processing'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(request).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content) VALUES($1,$2,$3,$4,'assistant','failed',$5)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(account).bind(id).bind(request).bind(SAFE_FAILURE).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1188 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1189 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1190 | <code>async fn expire_abandoned(</code> | Khai báo hàm `expire_abandoned`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 1192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 1194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;now: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `now` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 1195 | <code>) -&gt; ApiResult&lt;()&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("WITH expired AS MATERIALIZED (</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT id,active_turn_id FROM ai_conversations</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 1198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND ($2::uuid IS NULL OR id=$2) AND active_turn_id IS NOT NULL</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$2` lúc thực thi. |
| 1199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND (lease_expires_at&lt;=$3 OR lease_expires_at IS NULL)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY id LIMIT 100 FOR UPDATE</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. |
| 1201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;), released AS (</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UPDATE ai_conversations c SET active_turn_id=NULL,lease_expires_at=NULL,updated_at=$3</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. Ứng dụng bind `$3` lúc thực thi. |
| 1203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM expired x WHERE c.account_id=$1 AND c.id=x.id AND c.active_turn_id=x.active_turn_id</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1` lúc thực thi. |
| 1204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RETURNING c.id,x.active_turn_id</code> | Trả dữ liệu từ các hàng vừa thêm, sửa hoặc xóa. |
| 1205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UPDATE ai_messages m SET status='failed' FROM released r WHERE m.account_id=$1 AND m.conversation_id=r.id</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. Ứng dụng bind `$1` lúc thực thi. |
| 1207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND m.request_id=r.active_turn_id AND m.role='user' AND m.status='processing'")</code> | Bổ sung điều kiện SQL phải đồng thời đúng. |
| 1208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).bind(now).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1210 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1211 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1212 | <code>pub fn start_background(state: AppState) {</code> | Khai báo hàm `start_background`. Đăng ký công việc nền khi cấu hình bật. |
| 1213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !state.config.jobs_enabled {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tokio::spawn(async move {</code> | Đăng ký future chạy nền trên Tokio. Khối async move chuyển các biến được capture vào future. |
| 1217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let elapsed = Utc::now().timestamp().rem_euclid(3600) as u64;</code> | `let` gắn tên `elapsed` với kết quả biểu thức bên phải. |
| 1218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let next_hour = tokio::time::Instant::now() + Duration::from_secs(3600 - elapsed);</code> | `let` gắn tên `next_hour` với kết quả biểu thức bên phải. |
| 1219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut ticks = tokio::time::interval_at(next_hour, Duration::from_secs(3600));</code> | `let mut` gắn tên `ticks` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 1222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ticks.tick().await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match cleanup(&amp;state, Utc::now()).await {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(deleted) =&gt; tracing::info!(deleted, "ai_cleanup"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; tracing::warn!(status=%error.status, "ai_cleanup_failed"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1229 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1230 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1231 | <code>async fn cleanup(state: &amp;AppState, now: DateTime&lt;Utc&gt;) -&gt; ApiResult&lt;u64&gt; {</code> | Khai báo hàm `cleanup`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<u64>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let cutoff = now - chrono::Duration::hours(72);</code> | `let` gắn tên `cutoff` với kết quả biểu thức bên phải. |
| 1233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut cursor = None::&lt;Uuid&gt;;</code> | `let mut` gắn tên `cursor` (mốc dùng để đọc trang kế tiếp) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut deleted = 0;</code> | `let mut` gắn tên `deleted` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 1236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let accounts: Vec&lt;Uuid&gt; = sqlx::query_scalar(</code> | `let` gắn tên `accounts` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<Uuid>` là danh sách có thể tăng độ dài. Tạo truy vấn trả về một cột mỗi hàng. |
| 1237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT id FROM accounts WHERE ($1::uuid IS NULL OR id&gt;$1) ORDER BY id LIMIT 100",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$1` lúc thực thi. |
| 1238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(cursor)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;state.db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 1241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for &amp;account in &amp;accounts {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match cleanup_account(state, account, now, cutoff).await {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(count) =&gt; deleted += count,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(%account, status=%error.status, "ai_cleanup_account_failed")</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 1247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if accounts.len() &lt; 100 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(deleted);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cursor = accounts.last().copied();</code> | Cập nhật `cursor` (mốc dùng để đọc trang kế tiếp) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 1254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1255 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1256 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1257 | <code>async fn cleanup_account(</code> | Khai báo hàm `cleanup_account`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 1259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;now: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `now` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 1261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;cutoff: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `cutoff` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 1262 | <code>) -&gt; ApiResult&lt;u64&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut deleted = 0;</code> | `let mut` gắn tên `deleted` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 1265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;lock_account(&amp;mut db, account).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expire_abandoned(&amp;mut db, account, None, now).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let count = sqlx::query("WITH candidates AS (</code> | `let` gắn tên `count` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SELECT id FROM ai_conversations WHERE account_id=$1 AND archived_at IS NULL</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1` lúc thực thi. |
| 1270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND last_activity_at&lt;=$2 AND active_turn_id IS NULL ORDER BY id LIMIT 100 FOR UPDATE</code> | Bổ sung điều kiện SQL phải đồng thời đúng. Ứng dụng bind `$2` lúc thực thi. |
| 1271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DELETE FROM ai_conversations c USING candidates WHERE c.account_id=$1 AND c.id=candidates.id")</code> | Xóa các hàng mà điều kiện của statement chọn. Ứng dụng bind `$1` lúc thực thi. |
| 1273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(cutoff).execute(&amp;mut *db).await?.rows_affected();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy số hàng mà statement vừa sửa hoặc tạo. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;deleted += count;</code> | Cập nhật `deleted` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 1276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if count &lt; 100 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(deleted);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1280 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
