# Chú giải src/auth.rs

Đăng nhập qua VinaPhone, lưu thông tin đã bảo vệ, ký JWT và chuyển JWT hợp lệ thành định danh tenant.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/auth.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>mod crypto;</code> | Khai báo module `crypto`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{FromRequestParts, Request, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{HeaderMap, header::AUTHORIZATION, request::Parts},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;middleware::Next,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::Response,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::post,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 10 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 11 | <code>use chrono::{DateTime, SecondsFormat, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 12 | <code>use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};</code> | Đưa tên vào scope từ `jsonwebtoken`, module hoặc crate chỉ rõ trong đường dẫn. |
| 13 | <code>use serde::{Deserialize, Serialize};</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 14 | <code>use serde_json::Value;</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 15 | <code>use uuid::{Uuid, Variant, uuid};</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 16 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 17 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 20 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 21 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 22 | <code>pub const LEGACY_ACCOUNT_ID: Uuid = uuid!("0f6462cc-2e64-4f50-931b-4e379023ad14");</code> | Khai báo `const` `LEGACY_ACCOUNT_ID` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 23 | <code>const INVALID_CREDENTIALS: &amp;str = "Email hoặc mật khẩu Vinaphone không đúng";</code> | Khai báo `const` `INVALID_CREDENTIALS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 24 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 25 | <code>#[derive(Clone, Debug)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug` cho kiểu kế tiếp. |
| 26 | <code>pub struct Account {</code> | Khai báo `struct` `Account` để nhóm các trường hoặc phần tử thành một kiểu. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub email: String,</code> | Trường hoặc tham số `email` (địa chỉ tài khoản dùng tại bước xác thực) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 29 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 30 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 31 | <code>#[derive(Serialize, Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize`, `Deserialize` cho kiểu kế tiếp. |
| 32 | <code>struct Claims {</code> | Khai báo `struct` `Claims` để nhóm các trường hoặc phần tử thành một kiểu. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sub: Uuid,</code> | Trường hoặc tham số `sub` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;email: String,</code> | Trường hoặc tham số `email` (địa chỉ tài khoản dùng tại bước xác thực) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;exp: i64,</code> | Trường hoặc tham số `exp` (thời điểm JWT hết hạn, tính bằng giây Unix) có kiểu `i64`, số nguyên có dấu 64 bit. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;iat: Option&lt;i64&gt;,</code> | Trường hoặc tham số `iat` có kiểu `Option<i64>` cho phép có dữ liệu hoặc None. |
| 38 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 39 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 40 | <code>#[derive(Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Deserialize` cho kiểu kế tiếp. |
| 41 | <code>struct Login {</code> | Khai báo `struct` `Login` để nhóm các trường hoặc phần tử thành một kiểu. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;email: String,</code> | Trường hoặc tham số `email` (địa chỉ tài khoản dùng tại bước xác thực) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;password: String,</code> | Trường hoặc tham số `password` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 44 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 45 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 46 | <code>#[derive(Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize` cho kiểu kế tiếp. |
| 47 | <code>struct LoginResponse {</code> | Khai báo `struct` `LoginResponse` để nhóm các trường hoặc phần tử thành một kiểu. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;access_token: String,</code> | Trường hoặc tham số `access_token` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expires_in: i64,</code> | Trường hoặc tham số `expires_in` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expires_at: String,</code> | Trường hoặc tham số `expires_at` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 51 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 52 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 53 | <code>#[derive(Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Deserialize` cho kiểu kế tiếp. |
| 54 | <code>struct UpstreamLogin {</code> | Khai báo `struct` `UpstreamLogin` để nhóm các trường hoặc phần tử thành một kiểu. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id_token: String,</code> | Trường hoặc tham số `id_token` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;exp: Value,</code> | Trường hoặc tham số `exp` (thời điểm JWT hết hạn, tính bằng giây Unix) có kiểu `Value`, JSON có kiểu xác định khi chạy. |
| 57 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 59 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new().route("/auth/login", post(login))</code> | Gắn HTTP `POST` tại `/auth/login` với handler `login`. |
| 61 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 62 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 63 | <code>impl&lt;S: Send + Sync&gt; FromRequestParts&lt;S&gt; for Account {</code> | Bắt đầu khối impl cho `FromRequestParts<S> for Account`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;type Rejection = ApiError;</code> | Khai báo `type` `Rejection` để đặt bí danh cho kiểu có sẵn. |
| 65 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn from_request_parts(parts: &amp;mut Parts, _: &amp;S) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `from_request_parts`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;parts</code> | Dùng `parts` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.extensions</code> | Gọi phương thức `extensions` trên giá trị của dòng trước trong chuỗi xử lý. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get::&lt;Self&gt;()</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.cloned()</code> | Gọi phương thức `cloned` trên giá trị của dòng trước trong chuỗi xử lý. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::unauthorized("Unauthorized"))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 73 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 74 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 75 | <code>pub async fn require_account(</code> | Khai báo hàm `require_account`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Xác minh Bearer trước khi chạy handler cần tài khoản. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;mut request: Request,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;next: Next,</code> | Trường hoặc tham số `next` có kiểu `Next`. |
| 79 | <code>) -&gt; ApiResult&lt;Response&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let token = bearer(request.headers()).ok_or_else(&#124;&#124; ApiError::unauthorized("Unauthorized"))?;</code> | `let` gắn tên `token` với kết quả biểu thức bên phải. Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let account = account_from_token(&amp;state, token)?;</code> | `let` gắn tên `account` (tài khoản của phiên đã xác thực) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request.extensions_mut().insert(account);</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(next.run(request).await)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 84 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 85 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 86 | <code>pub fn bearer(headers: &amp;HeaderMap) -&gt; Option&lt;&amp;str&gt; {</code> | Khai báo hàm `bearer`. Phần sau -> là kiểu kết quả `Option<&str>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut parts = headers</code> | `let mut` gắn tên `parts` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(AUTHORIZATION)?</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_str()</code> | Gọi phương thức `to_str` trên giá trị của dòng trước trong chuỗi xử lý. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok()?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.split_ascii_whitespace();</code> | Gọi phương thức `split_ascii_whitespace` trên giá trị của dòng trước trong chuỗi xử lý. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let scheme = parts.next()?;</code> | `let` gắn tên `scheme` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let token = parts.next()?;</code> | `let` gắn tên `token` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(scheme.eq_ignore_ascii_case("bearer") &amp;&amp; parts.next().is_none()).then_some(token)</code> | So sánh ASCII mà bỏ qua viết hoa hay viết thường. Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 95 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 96 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 97 | <code>fn account_from_token(state: &amp;AppState, token: &amp;str) -&gt; ApiResult&lt;Account&gt; {</code> | Khai báo hàm `account_from_token`. Phần sau -> là kiểu kết quả `ApiResult<Account>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Kiểm chữ ký lẫn claims của JWT rồi tạo Account. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut validation = Validation::new(Algorithm::HS256);</code> | `let mut` gắn tên `validation` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;validation.leeway = 0;</code> | Cập nhật `validation.leeway` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let key = DecodingKey::from_secret(state.config.jwt_secret.as_bytes());</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let claims = decode::&lt;Claims&gt;(token, &amp;key, &amp;validation)</code> | `let` gắn tên `claims` với kết quả biểu thức bên phải. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::unauthorized("Unauthorized"))?</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.claims;</code> | Gọi phương thức `claims;` trên giá trị của dòng trước trong chuỗi xử lý. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if claims.exp &lt;= Utc::now().timestamp()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !(1..=8).contains(&amp;claims.sub.get_version_num())</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. || mở closure không nhận đối số. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; claims.sub.get_variant() != Variant::RFC4122</code> | || mở closure không nhận đối số. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::unauthorized("Unauthorized"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Account {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: claims.sub,</code> | Gán `id` (khóa định danh duy nhất của bản ghi) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;email: claims.email,</code> | Gán `email` (địa chỉ tài khoản dùng tại bước xác thực) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 114 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 115 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 116 | <code>pub fn issue_token(</code> | Khai báo hàm `issue_token`. Ký UUID tài khoản và thời hạn thành JWT nội bộ. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: &amp;Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `&Account` là tham chiếu mượn để đọc. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;expiry_epoch_seconds: i64,</code> | Trường hoặc tham số `expiry_epoch_seconds` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 120 | <code>) -&gt; ApiResult&lt;String&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let claims = Claims {</code> | `let` gắn tên `claims` với kết quả biểu thức bên phải. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sub: account.id,</code> | Gán `sub` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;email: account.email.clone(),</code> | Gán `email` (địa chỉ tài khoản dùng tại bước xác thực) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;exp: expiry_epoch_seconds,</code> | Gán `exp` (thời điểm JWT hết hạn, tính bằng giây Unix) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;iat: Some(Utc::now().timestamp()),</code> | Trường hoặc tham số `iat` có kiểu `Some(Utc::now().timestamp())`. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let key = EncodingKey::from_secret(state.config.jwt_secret.as_bytes());</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;encode(&amp;Header::new(Algorithm::HS256), &amp;claims, &amp;key)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::internal("Could not create session"))</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Cặp dấu thẳng bao đối số của closure. |
| 130 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 131 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 132 | <code>async fn login(State(state): State&lt;AppState&gt;, body: Request) -&gt; ApiResult&lt;Json&lt;LoginResponse&gt;&gt; {</code> | Khai báo hàm `login`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<LoginResponse>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let login: Login = crate::body::read(body, &amp;state).await?;</code> | `let` gắn tên `login` với kết quả biểu thức bên phải. Kiểu được khai báo là `Login`. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let email = login.email.trim().to_lowercase();</code> | `let` gắn tên `email` (địa chỉ tài khoản dùng tại bước xác thực) với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Chuẩn hóa chữ thường theo Unicode. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut issues = Vec::new();</code> | `let mut` gắn tên `issues` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !email_address::EmailAddress::is_valid(&amp;email) &#124;&#124; email.len() &gt; 255 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues.push("email must be an email".into());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if login.password.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues.push("password should not be empty".into());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !issues.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::validation(issues));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 145 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let url = format!(</code> | `let` gắn tên `url` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{}/auth/token",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state.config.vinaphone_base_url.trim_end_matches('/')</code> | Bỏ ký hiệu đã nêu ở cuối chuỗi. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let upstream = state</code> | `let` gắn tên `upstream` với kết quả biểu thức bên phải. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.http</code> | Gọi phương thức `http` trên giá trị của dòng trước trong chuỗi xử lý. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.post(url)</code> | Gọi phương thức `post` trên giá trị của dòng trước trong chuỗi xử lý. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.timeout(state.config.upstream_timeout)</code> | Chặn thời gian chờ quá giới hạn cấu hình. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;serde_json::json!({ "email": email, "password": login.password, "rememberMe": true }),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.send()</code> | Gửi thông điệp, HTTP request hay email tùy loại receiver. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(reqwest::Response::error_for_status)</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::unauthorized(INVALID_CREDENTIALS))?</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json::&lt;UpstreamLogin&gt;()</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::unauthorized(INVALID_CREDENTIALS))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let now = Utc::now().timestamp();</code> | `let` gắn tên `now` với kết quả biểu thức bên phải. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expiry = parse_expiry(&amp;upstream.exp)</code> | `let` gắn tên `expiry` (thời điểm hết hạn đã được kiểm kiểu) với kết quả biểu thức bên phải. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;expiry&#124; expiry.timestamp() &gt; now &amp;&amp; !upstream.id_token.trim().is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::unauthorized(INVALID_CREDENTIALS))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 168 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let token = crypto::encrypt_token(&amp;upstream.id_token, &amp;state.config.token_encryption_key)?;</code> | `let` gắn tên `token` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let password_hash = tokio::task::spawn_blocking(move &#124;&#124; crypto::hash_password(&amp;login.password))</code> | `let` gắn tên `password_hash` (hash scrypt có salt của mật khẩu) với kết quả biểu thức bên phải. Chạy việc blocking qua pool riêng để worker async tiếp tục phục vụ I/O. Closure move sở hữu các giá trị nó capture. || mở closure không nhận đối số. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; ApiError::internal("Could not store account credentials"))??;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 173 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let legacy = state.config.vinaphone_email.trim().to_lowercase() == email;</code> | `let` gắn tên `legacy` với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Chuẩn hóa chữ thường theo Unicode. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Each conflict target matches the original account mapping. The SQL text is fixed by the app.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let conflict_key = if legacy { "id" } else { "email" };</code> | `let` gắn tên `conflict_key` với kết quả biểu thức bên phải. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!(</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO accounts (id, email, password_hash, vinaphone_token_ciphertext,</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_token_iv, vinaphone_token_tag, token_expires_at, updated_at)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1, $2, $3, $4, $5, $6, $7, now())</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6`, `$7` lúc thực thi. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT ({conflict_key}) DO UPDATE SET</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;email = EXCLUDED.email, password_hash = EXCLUDED.password_hash,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_token_ciphertext = EXCLUDED.vinaphone_token_ciphertext,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_token_iv = EXCLUDED.vinaphone_token_iv,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_token_tag = EXCLUDED.vinaphone_token_tag,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;token_expires_at = EXCLUDED.token_expires_at, updated_at = now()</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RETURNING id"</code> | Trả dữ liệu từ các hàng vừa thêm, sửa hoặc xóa. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = sqlx::query_scalar::&lt;_, Uuid&gt;(&amp;sql)</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(if legacy {</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LEGACY_ACCOUNT_ID</code> | Dùng `LEGACY_ACCOUNT_ID` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4()</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;email)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(password_hash)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(token.ciphertext)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(token.iv)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(token.tag)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(expiry)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;state.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let access_token = issue_token(&amp;state, &amp;Account { id, email }, expiry.timestamp())?;</code> | `let` gắn tên `access_token` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(LoginResponse {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;access_token,</code> | Dùng `access_token` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expires_in: expiry.timestamp() - now,</code> | Gán `expires_in` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expires_at: expiry.to_rfc3339_opts(SecondsFormat::Millis, true),</code> | Gán `expires_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Định dạng thời điểm RFC 3339 với độ chính xác và dấu UTC đã chọn. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 209 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 210 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 211 | <code>fn parse_expiry(value: &amp;Value) -&gt; Option&lt;DateTime&lt;Utc&gt;&gt; {</code> | Khai báo hàm `parse_expiry`. Phần sau -> là kiểu kết quả `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let seconds = match value {</code> | `let` gắn tên `seconds` với kết quả biểu thức bên phải. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Number(number) =&gt; number.as_f64(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Đọc số JSON với kiểu thực độ chính xác kép. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::String(number) =&gt; number.trim().parse().ok(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; None,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}?;</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. Toán tử ? lan truyền lỗi. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if seconds.fract() != 0.0 &#124;&#124; seconds.abs() &gt; 9_007_199_254_740_991.0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;DateTime::from_timestamp(seconds as i64, 0)</code> | Toán tử as chuyển kiểu số tường minh. |
| 221 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 222 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 223 | <code>pub async fn upstream_token(state: &amp;AppState, id: Uuid) -&gt; ApiResult&lt;Option&lt;String&gt;&gt; {</code> | Khai báo hàm `upstream_token`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Option<String>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Đọc token chưa hết hạn đúng account rồi giải mã trong bộ nhớ. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query_as::&lt;_, (Option&lt;String&gt;, Option&lt;String&gt;, Option&lt;String&gt;)&gt;(</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT vinaphone_token_ciphertext, vinaphone_token_iv, vinaphone_token_tag</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM accounts WHERE id = $1 AND token_expires_at &gt; now()",</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1` lúc thực thi. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;state.db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 231 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match row {</code> | Phân nhánh theo pattern của giá trị. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some((Some(ciphertext), Some(iv), Some(tag))) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;crypto::decrypt_token(&amp;ciphertext, &amp;iv, &amp;tag, &amp;state.config.token_encryption_key)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Some)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Ok(None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 239 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 240 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 241 | <code>pub async fn eligible_accounts(state: &amp;AppState) -&gt; ApiResult&lt;Vec&lt;Uuid&gt;&gt; {</code> | Khai báo hàm `eligible_accounts`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Vec<Uuid>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(sqlx::query_scalar(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Tạo truy vấn trả về một cột mỗi hàng. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT id FROM accounts</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE token_expires_at &gt; now() AND vinaphone_token_ciphertext IS NOT NULL</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY id",</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;state.db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?)</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 249 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
