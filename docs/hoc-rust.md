# Học Rust qua Vinaphone M2M Gateway

Lộ trình này đi từ cú pháp ngày đầu tới xử lý đồng thời, giao dịch SQL, SSE và xác thực trong project. [Chú giải từng dòng](chu-giai/index.md) đi theo từng file. Khi gặp một ký hiệu mới trong chú giải, quay lại phần tương ứng ở đây. Các ví dụ ngắn có thể chạy trong một project riêng bằng `cargo new rust-lab`. Đặt các ví dụ có lệnh `let` vào bên trong `fn main()`. Ví dụ dùng `uuid` cần thêm `cargo add uuid` khi chạy ở project riêng.

## 1. Cargo, crate và thứ tự đọc

- `Cargo.toml` mô tả package, phiên bản, Rust edition và thư viện. `Cargo.lock` ghi lại bộ phiên bản chính xác cho ứng dụng. `cargo build --locked` yêu cầu giữ bộ phiên bản đó.
- Một **crate** là đơn vị Rust biên dịch. Repo có crate thư viện `gateway` trong `src/lib.rs` và binary bắt đầu ở `src/main.rs`. Các test có thể gọi thư viện qua `use gateway::router` mà không cần chạy một tiến trình HTTP riêng.
- `cargo check` kiểm tra kiểu, quyền sở hữu và các ràng buộc Rust. Các câu SQL được tạo bằng `sqlx::query` vẫn cần test trên PostgreSQL. `cargo test`, `cargo clippy` và `cargo fmt` lần lượt chạy kiểm thử, lint và định dạng.
- Đọc `main.rs` để theo dấu từ biến môi trường đến TCP. Đọc `lib.rs` để theo dấu từ đường dẫn API đến handler. Chọn một handler có ít bước, như thống kê tổng quan, rồi theo SQL và JSON trả ra.

## 2. Giá trị, biến và biểu thức

~~~rust
let bytes: u64 = 18_673_973;
let mb = bytes as f64 / (1024.0 * 1024.0);
let rounded = (mb * 100.0).round() / 100.0;
assert_eq!(rounded, 17.81);
~~~

- `let` đặt tên cho kết quả biểu thức. `let mut` cho phép gán lại hoặc mượn để sửa. Chỉ thêm `mut` ở nơi luồng xử lý cần đổi giá trị.
- `u64` là số nguyên không dấu 64 bit. `i32`, `i64` cho phép số âm và thường tương ứng kiểu `integer`, `bigint` trong PostgreSQL. `usize` dùng cho chỉ số, kích thước bộ nhớ và số phần tử. `f64` là IEEE 754 độ chính xác kép.
- `bytes as f64` chuyển kiểu có chủ đích. Chuyển số thực về số nguyên làm mất phần lẻ, nên các bộ đếm MB trong gateway giữ kiểu thực xuyên qua DB và JSON.
- Giá trị cuối khối, ví dụ `rounded` trong `fn round_usage(...) -> f64 { ...; rounded }`, trở thành kết quả nếu thiếu `;`. Thêm `;` làm biểu thức thành câu lệnh và khối trả `()` khi không còn biểu thức trả giá trị.
- `String` lưu chuỗi UTF-8 có quyền sở hữu. `&str` mượn một lát chuỗi. `s.len()` đếm byte. `s.chars().count()` đếm Unicode scalar. Dùng `chars` khi cắt tên tiếng Việt để không cắt giữa các byte của một ký tự.

**Bài tập.** Đổi `1024.0 * 1024.0` thành `1_000_000.0` rồi chạy. Quan sát vì sao hai hệ quy đổi tạo kết quả khác nhau.

## 3. Struct, enum, pattern matching và collection

~~~rust
struct Tenant {
    id: uuid::Uuid,
    email: String,
}
enum Lookup {
    Found(Tenant),
    Empty,
}
fn label(lookup: &Lookup) -> &str {
    match lookup {
        Lookup::Found(account) => account.email.as_str(),
        Lookup::Empty => "chưa tìm thấy",
    }
}
~~~

- `struct` gom trường liên quan. Chọn struct cho dữ liệu có cấu trúc ổn định như `Config`, `Account` và claim JWT. Dùng `enum` cho tập trạng thái hoặc phạm vi hữu hạn để compiler phát hiện nhánh còn thiếu.
- `match` kiểm tra đủ các biến thể. `if let Some(row) = candidate` tiện khi chỉ cần nhánh có dữ liệu. `let Some(value) = input else { return ... };` thoát sớm nếu thiếu dữ liệu.
- Tuple `(Option<String>, Option<String>, Option<String>)` đóng gói kết quả đọc ciphertext, IV và tag từ SQL. Khi ba trường mang cùng kiểu dễ nhầm, một struct có tên trường rõ hơn.
- `Vec<T>` giữ dãy có độ dài thay đổi. `HashMap<K,V>` tra cứu theo khóa. `HashSet<T>` kiểm tra thành viên hoặc loại trùng. Dùng `BTreeMap` khi cần thứ tự khóa, chẳng hạn kết quả ổn định giữa lần chạy.
- `serde_json::Value` hữu ích tại biên với JSON có nhiều dạng và snapshot JSONB cũ. Khi một quy tắc nghiệp vụ có danh sách cố định, enum hoặc struct cho phép kiểm tra sớm.

**Bài tập.** Thêm một biến thể `Forbidden` vào `Lookup` và chạy `cargo check`. Thông báo lỗi chỉ ra nhánh mà `match` cần thêm.

## 4. Ownership, mượn và lifetime

~~~rust
fn normalize(email: &str) -> String {
    email.trim().to_lowercase()
}
let email = String::from("  Demo@EXAMPLE.com  ");
let normalized = normalize(&email);
assert_eq!(normalized, "demo@example.com");
assert!(email.starts_with(' '));
~~~

- Gán `String` vào một biến khác thường **chuyển quyền sở hữu**. Chủ sở hữu cuối cùng giải phóng dữ liệu khi ra khỏi scope. `i32` và những kiểu nhỏ hỗ trợ `Copy` được sao chép tự động.
- `&T` mượn để đọc. `&mut T` mượn độc quyền để sửa. Compiler ngăn mượn sửa chồng lên mượn đọc còn đang được dùng. `*variable` dereference, còn `&mut *tx` mượn lại connection bên trong một transaction.
- Lifetime là quan hệ compiler dùng để chứng minh tham chiếu vẫn trỏ tới dữ liệu còn sống. Trong `Params::values`, iterator giữ tham chiếu vào query. Giá trị lấy ra có thể dùng trong phạm vi request. Nếu gửi nó vào tác vụ sống lâu hơn, tạo `String` có quyền sở hữu bằng `to_owned()`.
- `clone()` có chi phí tùy kiểu. Clone `String` sao chép nội dung. Clone `Arc<Config>` tăng số tham chiếu tới cùng cấu hình. Clone `PgPool` chia sẻ cùng pool. Tra document của kiểu trước khi clone trên đường xử lý nóng.
- `Drop` chạy khi giá trị ra khỏi scope. `TempDir` dùng cơ chế này để dọn file khi gửi email lỗi. Giao dịch chưa commit cũng được rollback khi `Transaction` bị drop. Commit và đóng workspace tường minh giúp xác nhận kết quả mong muốn.

**Khi dùng.** Nhận `&str` cho thao tác đọc ngắn. Yêu cầu `String` khi giữ nội dung qua task, lưu trong struct hoặc xây response. Chia sẻ cấu hình bất biến bằng `Arc` khi mỗi request cần một bản sao nhẹ.

## 5. Option, Result và lỗi HTTP

~~~rust
fn parse_page(input: Option<&str>) -> Result<u32, std::num::ParseIntError> {
    input.map(|text| text.parse::<u32>()).transpose().map(|page| page.unwrap_or(1))
}
assert_eq!(parse_page(None).unwrap(), 1);
assert!(parse_page(Some("a")).is_err());
~~~

- `Option<T>` biểu diễn `Some(T)` hoặc `None`. Một số trường DB có thể null. Khi PATCH, còn cần phân biệt **trường vắng mặt**, **null tường minh** và **có giá trị** để quyết định giữ, xóa hay cập nhật.
- `Result<T,E>` mang `Ok(T)` hoặc `Err(E)`. Toán tử `?` lấy `T` từ `Ok` và trả sớm lỗi qua `From` khi gặp `Err`. Ví dụ `.await?` đợi truy vấn, rồi chuyển `sqlx::Error` sang `ApiError`.
- `map` biến đổi thành công. `and_then` gọi bước có thể thất bại tiếp. `transpose` đổi `Option<Result<T,E>>` thành `Result<Option<T>,E>`.
- `unwrap` hoặc `expect` làm panic nếu giả định sai. Chúng phù hợp với fixture có dữ liệu do test kiểm soát. Tham số đầu vào của request nên trả mã `400`, quyền truy cập `401` hoặc `403`, tài nguyên thiếu `404`, trạng thái xung đột `409`. Lỗi DB nội bộ hiện thông báo chung cho client.
- `anyhow::Result` đi với `Context` khi bootstrap, CLI hoặc tác vụ vận hành cần xâu chuỗi lỗi. Handler dùng `ApiResult` để tạo status và JSON có cấu trúc.

**Bài tập.** Gọi `parse_page(Some("0"))`. Sau đó bổ sung quy tắc `page >= 1`. Lỗi validation cần kiểu lỗi biểu diễn cả parse sai và giá trị không hợp lệ.

## 6. Module, trait, generic và macro

- `mod auth;` khai báo module từ file. `use crate::error::ApiError` đưa tên đã tồn tại vào scope. `pub`, `pub(crate)` và `pub(super)` lần lượt mở quyền tới crate khác, trong crate hiện tại và trong module cha. Giữ thuật toán riêng tư khi chỉ một module dùng.
- `impl Config` cài phương thức cho kiểu. `Self` là tên tắt của kiểu đang cài. `impl IntoResponse for ApiError` đáp ứng hợp đồng Axum để một lỗi thành HTTP response.
- `impl Into<String>` trong đối số chấp nhận mỗi kiểu đầu vào triển khai trait chuyển đổi, ví dụ `&str` và `String`. `T: DeserializeOwned` yêu cầu `T` có thể parse từ dữ liệu đầu vào mà không giữ borrow trỏ động vào body đã tiêu thụ.
- `#[derive(Serialize, Deserialize)]` chạy macro để sinh phần cài trait cho JSON. Các thuộc tính `#[serde(rename = "...")]`, `default` và `skip_serializing_if` giữ đúng tên khóa và quy tắc có mặt trong API. `#[cfg(test)]` chỉ đưa module test vào build test.
- `json!`, `format!`, `vec!` và `tracing::info!` là macro. `format!` tạo String theo template. `json!` tạo `Value`. `macro_rules!` có ích khi nhiều enum có cùng biểu thức chuyển tên hợp đồng, như kiểu trong sync.
- `fn issue_token(...) -> ApiResult<String>` thể hiện contract rõ bằng kiểu. `use ... as ...` đổi tên tại chỗ nếu có hai kiểu trùng tên.

**Bài tập.** Tạo struct với `#[serde(rename_all = "camelCase")]`, serialize trường `account_id` và xem JSON nhận khóa `accountId`.

## 7. HTTP từ request tới response

1. `router` ghép từng module, gắn prefix và các lớp middleware. Axum đối chiếu method và mẫu path.
2. `require_account` đọc Bearer, kiểm chữ ký và hết hạn. ID tài khoản được đặt trong extensions. `Account` extractor lấy đúng giá trị mà middleware đã xác minh.
3. `State(state): State<AppState>` vừa xin shared state, vừa destructure tuple struct. `Path(id)` lấy đoạn URL. `Params` giữ query lặp. `Json(...)` hoặc `body::read` tiêu thụ body, nên extractor đọc body nằm cuối đối số.
4. Handler kiểm kiểu mong đợi và dùng ID tài khoản làm tham số SQL. `Json(value)` serialize kết quả. Tuple `(StatusCode::CREATED, Json(value))` gắn mã `201`.
5. Middleware CORS phản hồi preflight từ origin đã cấu hình. Phân biệt HTTP thành công 200 với lỗi nghiệp vụ thể hiện bằng status code và body.

**Khi dùng.** Middleware cho quy tắc áp dụng nhiều route. Extractor cho chuyển đổi đầu vào dùng lại. Handler điều phối một use case. Hàm nghiệp vụ thuần dùng khi cần tính toán độc lập HTTP và test nhanh.

## 8. PostgreSQL, khóa ngoại và transaction

~~~sql
SELECT id, phone_number, used_mb
FROM sims
WHERE account_id = $1 AND phone_number = $2;
~~~

- `$1`, `$2` là placeholder PostgreSQL. Dữ liệu đi qua `.bind(...)`. Mệnh đề `ORDER BY` động lấy tên cột từ danh sách đã định nghĩa trong mã nguồn vì placeholder chỉ thay giá trị.
- ID tenant cần đi qua truy vấn, join, write và foreign key. Hai account có thể có cùng số SIM hoặc mã gói. Các join như `s.account_id = r.account_id` giữ đúng chủ sở hữu khi khóa nghiệp vụ trùng.
- Dùng `fetch_one` khi kỳ vọng một dòng, `fetch_optional` khi có thể thiếu, `fetch_all` cho nhiều dòng, `execute` cho thao tác ghi. SQLx trả lỗi khi kiểu kết quả và kiểu Rust không phù hợp.
- Transaction rất quan trọng khi thao tác gồm nhiều write như thay membership, xác nhận action hoặc cập nhật trạng thái. Đọc và ghi liên quan qua cùng transaction. Khi dữ liệu quyết định mutation kế tiếp, cân nhắc `FOR UPDATE`, ràng buộc unique và `ON CONFLICT` để chống đua.
- Advisory lock phối hợp theo khóa logic. Nó hữu ích khi migration có nhiều bước hoặc chỉ một tác vụ theo account được chạy. Giữ khóa và transaction ngắn khi có thể. Giới hạn pool để có đủ connection cho request khác khi background job chạy.
- Truy vấn phân trang cần thứ tự xác định. Nhiều bản ghi có cùng timestamp thì dùng khóa phụ. Index ghép hữu ích cho pattern lọc theo `account_id` rồi thứ tự hoặc khóa tìm kiếm.
- Ba mươi chín thư mục migration là lịch sử lược đồ. `migrate` so checksum với `_prisma_migrations`, rồi áp các mục còn thiếu theo thứ tự. Checksum phát hiện file đã sửa. Giao dịch giữ thay đổi SQL và ledger cùng một trạng thái.

**Bài tập.** Tạo hai account có cùng `phone_number` trong DB test. Viết một truy vấn đọc có `account_id` rồi kiểm rằng khi đổi đúng UUID, kết quả thuộc account tương ứng.

## 9. Async, Send, Sync và stream

- `async fn` trả future. `.await` cho phép Tokio chạy task khác trong khi chờ I/O. Nó giữ trình tự cần thiết trong hàm khi giao dịch và request phụ thuộc nhau.
- `tokio::spawn(async move { ... })` chuyển dữ liệu cần thiết vào một task. `Send` cho phép chuyển giá trị giữa thread. `Sync` mô tả việc chia sẻ tham chiếu an toàn giữa thread. Tránh giữ borrow hoặc mutex guard qua `.await` trừ khi cần một async lock có chủ đích.
- `spawn_blocking` chuyển scrypt nặng CPU khỏi các worker xử lý HTTP. Các truy vấn SQL, socket và hẹn giờ dùng async I/O. `tokio::time::sleep` chờ mà không khóa thread.
- `Arc` chia sẻ ownership. Khi cần cập nhật state chia sẻ, dùng cấu trúc đồng bộ phù hợp và giữ critical section ngắn. Với các event phát nhiều người nghe, `broadcast` giúp từng subscriber nhận dữ liệu. Giới hạn buffer khiến subscriber chậm phải đồng bộ lại.
- SSE dùng HTTP `text/event-stream`. Mỗi event có tên và dữ liệu. `Event` giữ format giao thức. Các luồng lâu dùng heartbeat để giữ proxy kết nối và đưa snapshot mới khi client vừa kết nối.
- Timeout và retry phục vụ lỗi tạm thời. Dùng giới hạn số lần, khoảng chờ và cùng khóa idempotency khi tạo request lại. Mỗi job ghi tiến độ theo lô để lần thử lại biết phần nào đã thành công.

**Bài tập.** Chạy `cargo test -- --nocapture` với một test async. Lần theo hàm nào chờ DB, hàm nào đẩy event và biến nào cần clone trước khi chuyển vào task.

## 10. Cơ chế bảo mật và AI

- JWT có chữ ký dùng để xác minh phiên. JWT chứa ID và email cùng thời hạn, nên giữ bí mật ở key ký. Token upstream được lưu dưới dạng ciphertext, nonce và tag AES-GCM. Nonce sinh ngẫu nhiên. Tag làm mã hóa có xác thực, nên sửa bytes của token khiến giải mã thất bại.
- Password được đưa qua scrypt với salt ngẫu nhiên. Scrypt tăng chi phí dò mật khẩu. Gateway cần giải mã token VinaPhone để gọi upstream, trong khi mật khẩu lưu DB chỉ dạng hash một chiều.
- Mô hình AI đề xuất tool call. Backend định nghĩa tool, validate tham số, lọc theo account rồi thực hiện thao tác được phép. Preview và xác nhận là hai bước riêng. Snapshot giúp phát hiện dữ liệu đã đổi giữa hai bước.
- Import chuẩn hóa định danh theo yêu cầu và giữ kết quả theo conversation. Kết quả thống kê truy vấn các trường đã định nghĩa, phân trang server-side và tách khỏi lịch sử hội thoại khi cần hydrate.
- Khi debug, dùng dữ liệu giả trong DB và API giả lập. Kiểm tra HTTP status code, payload, row trong database và nhật ký. Đừng đưa token, mật khẩu hoặc nội dung file khách hàng vào log.

## 11. Tự luyện trên repo

| Việc | Kiến thức được luyện | File để bắt đầu |
| --- | --- | --- |
| Dự đoán HTTP code cho JWT hết hạn rồi chạy test | `Option`, `Result`, `?`, middleware | `src/auth.rs`, `src/tests.rs` |
| Thêm filter vào nhánh học thử trên project của bạn | `QueryBuilder`, bind, iterator và phân trang | `src/operations/sims.rs` |
| Test số byte cho `0`, số nhỏ hơn 1 MB và số âm | Kiểu số, validation và domain invariant | `src/sync/model.rs` |
| Mô phỏng hai request confirm cùng lúc | Transaction, khóa và idempotency | `src/ai/actions.rs` |
| Thay lịch backup thử sang ngày Chủ nhật | Cron, timezone và unit test | `src/schedule.rs`, `src/backup.rs` |

Đọc thêm tài liệu chính thức về ownership, traits, lifetimes và async trong [The Rust Programming Language](https://doc.rust-lang.org/book/), [Axum](https://docs.rs/axum/0.8.9/axum/), [SQLx](https://docs.rs/sqlx/0.8.6/sqlx/), [Tokio](https://tokio.rs/tokio/tutorial) và [PostgreSQL](https://www.postgresql.org/docs/16/).

