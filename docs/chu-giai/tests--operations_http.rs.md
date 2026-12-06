# Chú giải tests/operations_http.rs

Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../tests/operations_http.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router,</code> | Đưa tên `Router` từ nhóm use vào scope của file. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body::{Body, to_bytes},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{Method, Request, StatusCode},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 5 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 6 | <code>use chrono::Utc;</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 7 | <code>use gateway::{</code> | Đưa tên vào scope từ `gateway`, module hoặc crate chỉ rõ trong đường dẫn. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::{Account, issue_token},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;config::Config,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;router,</code> | Đưa tên `router` từ nhóm use vào scope của file. |
| 12 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 13 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 14 | <code>use sqlx::{</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;PgPool,</code> | Đưa tên `PgPool` từ nhóm use vào scope của file. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;postgres::{PgConnectOptions, PgPoolOptions},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 17 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 18 | <code>use tower::ServiceExt;</code> | Đưa tên vào scope từ `tower`, module hoặc crate chỉ rõ trong đường dẫn. |
| 19 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 20 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 21 | <code>struct Fixture {</code> | Khai báo `struct` `Fixture` để nhóm các trường hoặc phần tử thành một kiểu. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;app: Router,</code> | Trường hoặc tham số `app` (router HTTP đang được ghép) có kiểu `Router`. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `PgPool`, pool chia sẻ kết nối PostgreSQL. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;other: Uuid,</code> | Trường hoặc tham số `other` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ours: [Uuid; 2],</code> | Trường hoặc tham số `ours` có kiểu `[Uuid; 2]`. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;theirs: Uuid,</code> | Trường hoặc tham số `theirs` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;token: String,</code> | Trường hoặc tham số `token` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 29 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 30 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 31 | <code>impl Fixture {</code> | Bắt đầu khối impl cho `Fixture`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn new() -&gt; Self {</code> | Khai báo hàm `new`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let database = std::env::var("OPERATIONS_TEST_DATABASE_URL")</code> | `let` gắn tên `database` với kết quả biểu thức bên phải. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.expect("point OPERATIONS_TEST_DATABASE_URL at a disposable migrated database");</code> | Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let options = database.parse::&lt;PgConnectOptions&gt;().unwrap();</code> | `let` gắn tên `options` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(matches!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;options.get_host(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"localhost" &#124; "127.0.0.1" &#124; "::1"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;options</code> | Dùng `options` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get_database()</code> | Gọi phương thức `get_database` trên giá trị của dòng trước trong chuỗi xử lý. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;name&#124; name.ends_with("_test"))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let db = PgPoolOptions::new()</code> | `let` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.max_connections(4)</code> | Gọi phương thức `max_connections` trên giá trị của dòng trước trong chuỗi xử lý. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.connect_with(options)</code> | Gọi phương thức `connect_with` trên giá trị của dòng trước trong chuỗi xử lý. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut config = Config::from_env().unwrap();</code> | `let mut` gắn tên `config` (cấu hình runtime đã được parse) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config.api_prefix = "api/v1".into();</code> | Cập nhật `config.api_prefix` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let state = AppState::new(db.clone(), config).unwrap();</code> | `let` gắn tên `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let account = Uuid::new_v4();</code> | `let` gắn tên `account` (tài khoản của phiên đã xác thực) với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let other = Uuid::new_v4();</code> | `let` gắn tên `other` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let ours = [Uuid::new_v4(), Uuid::new_v4()];</code> | `let` gắn tên `ours` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let theirs = Uuid::new_v4();</code> | `let` gắn tên `theirs` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let email = format!("{account}@fixture.invalid");</code> | `let` gắn tên `email` (địa chỉ tài khoản dùng tại bước xác thực) với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (id, address) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(account, email.clone()),</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(other, format!("{other}@fixture.invalid")),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO accounts (id,email,updated_at) VALUES ($1,$2,now())")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(address)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (id, tenant, phone, data) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(ours[0], account, "841000000001", 10.75),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(ours[1], account, "841000000002", 11.5),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(theirs, other, "841000000001", 49.25),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO sims (id,account_id,phone_number,imsi,product_code,used_mb,status,sog_is_owner,created_at) VALUES ($1,$2,$3,'12345' &#124;&#124; right($3,10),'TEST',$4,2,true,CURRENT_DATE)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id).bind(tenant).bind(phone).bind(data).execute(&amp;db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let token = issue_token(</code> | `let` gắn tên `token` với kết quả biểu thức bên phải. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;Account { id: account, email },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Utc::now().timestamp() + 300,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app: router(state),</code> | Gán `app` (router HTTP đang được ghép) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db,</code> | Dùng `db` (pool kết nối PostgreSQL) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;other,</code> | Dùng `other` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ours,</code> | Dùng `ours` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;theirs,</code> | Dùng `theirs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;token,</code> | Dùng `token` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 93 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn call(</code> | Khai báo hàm `call`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;method: Method,</code> | Trường hoặc tham số `method` có kiểu `Method`. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;path: &amp;str,</code> | Trường hoặc tham số `path` có kiểu `&str` là tham chiếu mượn để đọc. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;body: Option&lt;Value&gt;,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expected: StatusCode,</code> | Trường hoặc tham số `expected` có kiểu `StatusCode`, mã trạng thái HTTP. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Value {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let body = body</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; Body::from(value.to_string()))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Tạo String từ dạng hiển thị của giá trị. Cặp dấu thẳng bao đối số của closure. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default();</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.call_payload(method, path, "application/json", body, expected)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 107 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn call_payload(</code> | Khai báo hàm `call_payload`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;method: Method,</code> | Trường hoặc tham số `method` có kiểu `Method`. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;path: &amp;str,</code> | Trường hoặc tham số `path` có kiểu `&str` là tham chiếu mượn để đọc. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;media_type: &amp;str,</code> | Trường hoặc tham số `media_type` có kiểu `&str` là tham chiếu mượn để đọc. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;body: Body,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Body`. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expected: StatusCode,</code> | Trường hoặc tham số `expected` có kiểu `StatusCode`, mã trạng thái HTTP. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Value {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let request = Request::builder()</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.method(method)</code> | Gọi phương thức `method` trên giá trị của dòng trước trong chuỗi xử lý. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri(format!("/api/v1{path}"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("authorization", format!("Bearer {}", self.token))</code> | Đọc hoặc thêm một header của giao thức HTTP. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header("content-type", media_type)</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(body)</code> | Gọi phương thức `body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let response = self.app.clone().oneshot(request).await.unwrap();</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status = response.status();</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();</code> | `let` gắn tên `bytes` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expected,</code> | Dùng `expected` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{path}: {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;String::from_utf8_lossy(&amp;bytes)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if bytes.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Null</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serde_json::from_slice(&amp;bytes).unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 138 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn cleanup(self) {</code> | Khai báo hàm `cleanup`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let accounts = vec![self.account, self.other];</code> | `let` gắn tên `accounts` với kết quả biểu thức bên phải. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM sims WHERE account_id = ANY($1)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;accounts)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;self.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM accounts WHERE id = ANY($1)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;accounts)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;self.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 152 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 153 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 154 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 155 | <code>#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]</code> | Test này cần phụ thuộc ngoài, thường là DB test. Chạy tường minh với tham số --ignored. |
| 156 | <code>async fn operations_fractional_quota_usage_and_reset() {</code> | Khai báo hàm `operations_fractional_quota_usage_and_reset`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let fixture = Fixture::new().await;</code> | `let` gắn tên `fixture` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (account, phone, month, usage) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.account, "841000000001", "2026-08", 2.5),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.account, "841000000001", "2026-09", 3.25),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.account, "841000000001", "2026-10", 4.125),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.account, "841000000001", "2026-11", 0.125),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.account, "841000000002", "2026-09", 3.5),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.other, "841000000001", "2026-09", 9.75),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO monthly_data_usage(id,account_id,msisdn,month,data_used_mb,total_data) VALUES ($1,$2,$3,$4,$5,20)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(account).bind(phone).bind(month).bind(usage)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;fixture.db).await.unwrap();</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = fixture</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/master-sims?month=2026-09&amp;sort=currentUsedMB:desc&amp;pageSize=1",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["total"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["data"][0]["phoneNumber"], "841000000002");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["data"][0]["monthlyDataUsages"][0]["dataUsedMB"], 3.5);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = fixture</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/master-sims?month=2026-09&amp;page=10",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["data"], json!([]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["total"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let history = fixture</code> | `let` gắn tên `history` với kết quả biểu thức bên phải. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/841000000001/usage-history?fromMonth=2026-09&amp;toMonth=2026-10",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(history["history"].as_array().unwrap().len(), 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(history["history"][0]["dataUsedMB"], 3.25);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(history["history"][1]["dataUsedMB"], 4.125);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let patched = fixture</code> | `let` gắn tên `patched` với kết quả biểu thức bên phải. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sims/{}", fixture.ours[0]),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"usedMB": 0.25})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(patched["usedMB"], 0.25);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sims/{}", fixture.ours[0]),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"usedMB": 0.125})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::BAD_REQUEST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (account, sim) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.account, fixture.ours[0]),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(fixture.other, fixture.theirs),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO usage_history(id,account_id,sim_id,month,used_mb) VALUES ($1,$2,$3,'2026-10',0.75)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(account).bind(sim).execute(&amp;fixture.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let reset = fixture</code> | `let` gắn tên `reset` với kết quả biểu thức bên phải. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/bulk-reset",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"imsis": ["1000000001"]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(reset, json!({"reset":1,"requested":1,"notFound":0}));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let history = fixture</code> | `let` gắn tên `history` với kết quả biểu thức bên phải. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/841000000001/usage-history",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(history["history"], json!([]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let other_usage: f64 = sqlx::query_scalar(</code> | `let` gắn tên `other_usage` với kết quả biểu thức bên phải. Kiểu được khai báo là `f64`, số thực double precision. Tạo truy vấn trả về một cột mỗi hàng. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT data_used_mb FROM monthly_data_usage WHERE account_id=$1 AND msisdn='841000000001'",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1` lúc thực thi. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(fixture.other)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;fixture.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(other_usage, 9.75);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let retained: Vec&lt;Uuid&gt; =</code> | `let` gắn tên `retained` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<Uuid>` là danh sách có thể tăng độ dài. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar("SELECT account_id FROM usage_history WHERE account_id = ANY($1)")</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind([fixture.account, fixture.other].as_slice())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;fixture.db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(retained, vec![fixture.other]);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture.cleanup().await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 260 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 261 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 262 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 263 | <code>#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]</code> | Test này cần phụ thuộc ngoài, thường là DB test. Chạy tường minh với tham số --ignored. |
| 264 | <code>async fn operations_group_code_and_alerts_remain_tenant_scoped() {</code> | Khai báo hàm `operations_group_code_and_alerts_remain_tenant_scoped`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let fixture = Fixture::new().await;</code> | `let` gắn tên `fixture` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group = fixture</code> | `let` gắn tên `group` với kết quả biểu thức bên phải. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/groups",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"name":"Fleet","simIdentifiers":["841000000001"]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_id = group["id"].as_str().unwrap();</code> | `let` gắn tên `group_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(group["simCount"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/groups/{group_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"name":"Wrong","simIds":[fixture.theirs]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::BAD_REQUEST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let groups = fixture</code> | `let` gắn tên `groups` với kết quả biểu thức bên phải. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/groups?sort=totalUsedMB:desc",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(groups["data"][0]["name"], "Fleet");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(groups["data"][0]["totalUsedMB"], 10.75);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let own_code = fixture</code> | `let` gắn tên `own_code` với kết quả biểu thức bên phải. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sim-codes",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"code":"CLASS","simIds":[fixture.ours[0], fixture.theirs]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code_id = own_code["id"].as_str().unwrap();</code> | `let` gắn tên `code_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let own_sim_ids = fixture</code> | `let` gắn tên `own_sim_ids` với kết quả biểu thức bên phải. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sim-codes/{code_id}/sims"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(own_sim_ids["data"], json!([fixture.ours[0]]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sim-codes/{code_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"code":"CLASS-NEW","simIds":[fixture.ours[1]]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let updated_ids = fixture</code> | `let` gắn tên `updated_ids` với kết quả biểu thức bên phải. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sim-codes/{code_id}/sims"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(updated_ids["data"], json!([fixture.ours[1]]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert = fixture</code> | `let` gắn tên `alert` với kết quả biểu thức bên phải. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"label":"Quota","thresholdMB":10,"groupId":group_id})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert_id = alert["id"].as_str().unwrap();</code> | `let` gắn tên `alert_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let new_checks = gateway::operations::sync_triggered_alerts_by_sim_ids(</code> | `let` gắn tên `new_checks` với kết quả biểu thức bên phải. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;fixture.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture.account,</code> | Dùng `fixture.account` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[fixture.ours[0], fixture.theirs],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(new_checks, 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let new_checks = gateway::operations::sync_triggered_alerts_by_sim_ids(</code> | `let` gắn tên `new_checks` với kết quả biểu thức bên phải. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;fixture.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture.account,</code> | Dùng `fixture.account` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[fixture.ours[0]],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(new_checks, 0);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let triggered = fixture</code> | `let` gắn tên `triggered` với kết quả biểu thức bên phải. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts/triggered?sort=usedMB:desc",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(triggered["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(triggered["data"][0]["sim"]["id"], json!(fixture.ours[0]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(triggered["data"][0]["triggeredAt"].is_string());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let checked = fixture</code> | `let` gắn tên `checked` với kết quả biểu thức bên phải. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts/triggered/bulk-check",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"phoneNumbers":["841000000001","absent"]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(checked["checked"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(checked["notFoundPhones"], json!(["absent"]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(checked["results"][0]["groupNames"], json!(["Fleet"]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let triggered = fixture</code> | `let` gắn tên `triggered` với kết quả biểu thức bên phải. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/alerts/triggered", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(triggered["total"], 0);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/alerts/triggered/{}/{alert_id}/check", fixture.theirs),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"checked":false})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::DELETE,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/groups/{group_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NO_CONTENT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::DELETE,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sim-codes/{code_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NO_CONTENT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture.cleanup().await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 405 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 406 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 407 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 408 | <code>#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]</code> | Test này cần phụ thuộc ngoài, thường là DB test. Chạy tường minh với tham số --ignored. |
| 409 | <code>async fn operations_catalogs_filters_and_legacy_views() {</code> | Khai báo hàm `operations_catalogs_filters_and_legacy_views`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let f = Fixture::new().await;</code> | `let` gắn tên `f` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let contract_id = Uuid::new_v4();</code> | `let` gắn tên `contract_id` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let external_contract = Uuid::new_v4();</code> | `let` gắn tên `external_contract` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (tenant, id, name) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.account, contract_id, "Ours"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.other, external_contract, "Theirs"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO contracts(id,account_id,contract_id,contract_code,customer_name) VALUES ($1,$2,77,'SHARED-CONTRACT',$3)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id).bind(tenant).bind(name).execute(&amp;f.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO rating_plans(id,account_id,rating_plan_id,code,name) VALUES ($1,$2,77,'SHARED-PLAN',$3)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(tenant).bind(name).execute(&amp;f.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(r#"INSERT INTO "GroupSim"(id,account_id,group_id,group_key,name) VALUES ($1,$2,77,'SHARED-GROUP',$3)"#)</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(tenant).bind(name).execute(&amp;f.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for id in [f.ours[0], f.theirs] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(r#"INSERT INTO "_ContractSims"("A","B") VALUES ($1,$2)"#)</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(contract_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;f.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = f.call(Method::GET, "/contracts?contractCode=shared&amp;populate=contractCode&amp;populate=sims&amp;sort=contractCode:desc", None, StatusCode::OK).await;</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(result["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(result["data"][0]["contractCode"], "SHARED-CONTRACT");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(result["data"][0].get("customerName").is_none());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm tra Option đang vắng mặt. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(result["data"][0]["sims"].as_array().unwrap().len(), 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(result["data"][0]["sims"][0]["id"], json!(f.ours[0]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let foreign_contract = f</code> | `let` gắn tên `foreign_contract` với kết quả biểu thức bên phải. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/contracts/{external_contract}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(foreign_contract, json!({"data": null}));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let catalog = f</code> | `let` gắn tên `catalog` với kết quả biểu thức bên phải. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/sim-group?search=ours", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(catalog["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(catalog["data"][0]["groupId"], 77);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(catalog.get("page").is_none());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm tra Option đang vắng mặt. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let plan = f</code> | `let` gắn tên `plan` với kết quả biểu thức bên phải. |
| 454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/rating-plans/77", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(plan["name"], "Ours");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let missing_plan = f</code> | `let` gắn tên `missing_plan` với kết quả biểu thức bên phải. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/rating-plans/999", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(missing_plan, Value::Null);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let plans = f</code> | `let` gắn tên `plans` với kết quả biểu thức bên phải. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/rating-plans?search=ours&amp;pageSize=1",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(plans["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(plans["pageSize"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for tenant in [f.account, f.other] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO master_sims(id,account_id,code,phone_number,package_name,package_capacity_mb) VALUES ($1,$2,'SHARED-MASTER','841000000001','Test',100)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(tenant).execute(&amp;f.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET imsi='123451234567890', master_sim_code='SHARED-MASTER', sog_group_id='sog-1',</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_is_owner=false, vinaphone_activated_at=timestamp '2026-10-31 18:00:00' WHERE account_id=$1 AND id=$2")</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.account).bind(f.ours[0]).execute(&amp;f.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let members = f</code> | `let` gắn tên `members` với kết quả biểu thức bên phải. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 481 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/master-sims/SHARED-MASTER/members",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 482 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 484 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 485 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 486 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(members["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sog = f</code> | `let` gắn tên `sog` với kết quả biểu thức bên phải. |
| 488 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 489 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/group-members/sog-1?msisdn=841000&amp;sort=usedMB:desc",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(sog["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 496 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let first_use = f</code> | `let` gắn tên `first_use` với kết quả biểu thức bên phải. |
| 497 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sims/{}/first-used-at", f.ours[0]),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"firstUsedAt": "2026-11-01 01:15"})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 501 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 502 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(first_use["firstUsedAt"], "2026-10-31T18:15:00.000Z");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let filtered = f</code> | `let` gắn tên `filtered` với kết quả biểu thức bên phải. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims?activeDateFrom=2026-11-01&amp;activeDateTo=2026-11-01&amp;sort=usedMB:desc",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(filtered["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(filtered["data"][0]["internalImsi"], "1234567890");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(filtered["data"][0]["firstUsedAt"], "2026-11-01 01:15");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;filtered["data"][0]["vinaphoneActivatedAt"],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"2026-11-01 01:00"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let picker = f.call(Method::GET, "/sims/all", None, StatusCode::OK).await;</code> | `let` gắn tên `picker` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(picker.as_array().unwrap().len(), 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let picker = f</code> | `let` gắn tên `picker` với kết quả biểu thức bên phải. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/sims/all?pageSize=1", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 524 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 525 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(picker["total"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 526 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(picker["data"].as_array().unwrap().len(), 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let overview = f</code> | `let` gắn tên `overview` với kết quả biểu thức bên phải. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/statistics/overview", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 529 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(overview["totalSims"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(overview["needConfirmationSims"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 532 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.cleanup().await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 533 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 534 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 535 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 536 | <code>#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]</code> | Test này cần phụ thuộc ngoài, thường là DB test. Chạy tường minh với tham số --ignored. |
| 537 | <code>async fn operations_status_routes_and_related_list_shapes() {</code> | Khai báo hàm `operations_status_routes_and_related_list_shapes`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let f = Fixture::new().await;</code> | `let` gắn tên `f` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 539 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim = format!("/sims/{}", f.ours[0]);</code> | `let` gắn tên `sim` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 540 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status_path = format!("{sim}/status");</code> | `let` gắn tên `status_path` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let confirmed = f</code> | `let` gắn tên `confirmed` với kết quả biểu thức bên phải. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;status_path,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"action":"confirm"})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(confirmed["status"], 3);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(confirmed["confirmedAt"].is_string());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.call(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;status_path,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"action":"confirm"})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 555 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::BAD_REQUEST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 556 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 557 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let batched = f</code> | `let` gắn tên `batched` với kết quả biểu thức bên phải. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/batch-update-status",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"ids":[f.ours[0],f.theirs],"status":2})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(batched, json!({"count":1}));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let note = f</code> | `let` gắn tên `note` với kết quả biểu thức bên phải. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{sim}/note"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"note":"Port fixture"})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 572 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 574 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(note["note"], "Port fixture");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 576 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (endpoint, count_key, status) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 577 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("bulk-cancel", "cancelled", 4),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("bulk-lock", "locked", 5),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 579 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("bulk-pending-cancel", "pendingCancelled", 6),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 580 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("bulk-pending-lock", "pendingLocked", 8),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 581 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("bulk-pending-revoke", "pendingRevoked", 7),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 582 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 583 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let bulk = f</code> | `let` gắn tên `bulk` với kết quả biểu thức bên phải. |
| 584 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 585 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 586 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sims/{endpoint}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 587 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"numbers":841000000001_f64})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 588 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 589 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 590 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 591 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(bulk[count_key], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 592 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let detail = f.call(Method::GET, &amp;sim, None, StatusCode::OK).await;</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 593 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(detail["status"], status);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 594 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 595 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for data in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 596 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"numbers=841000000001&amp;numbers=missing",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 597 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"numbers%5B%5D=841000000001&amp;numbers%5B%5D=missing",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 598 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"numbers%5B0%5D=841000000001&amp;numbers%5B1%5D=missing",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 599 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 600 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let urlencoded = f</code> | `let` gắn tên `urlencoded` với kết quả biểu thức bên phải. |
| 601 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call_payload(</code> | Gọi phương thức `call_payload` trên giá trị của dòng trước trong chuỗi xử lý. |
| 602 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 603 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/bulk-lock",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 604 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"application/x-www-form-urlencoded",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 605 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Body::from(data),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 606 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 607 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 608 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 609 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(urlencoded, json!({"locked":1, "requested":2, "notFound":1}));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 610 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 611 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let external_status: i32 =</code> | `let` gắn tên `external_status` với kết quả biểu thức bên phải. Kiểu được khai báo là `i32`, số nguyên có dấu 32 bit. |
| 612 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar("SELECT status FROM sims WHERE account_id=$1 AND id=$2")</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 613 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.other)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 614 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.theirs)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 615 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;f.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 616 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 617 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 618 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(external_status, 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 619 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.call(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 620 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 621 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sims/{}", f.theirs),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 622 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 623 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 624 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 625 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 626 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let plans = f</code> | `let` gắn tên `plans` với kết quả biểu thức bên phải. |
| 627 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 628 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 629 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sims/group/rating-plans",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 630 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 631 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 632 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 633 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 634 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(plans[0]["_sum"]["usedMB"], 22.25);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 635 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group = f</code> | `let` gắn tên `group` với kết quả biểu thức bên phải. |
| 636 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 637 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 638 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/groups",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 639 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"name":"Fleet","simIds":[f.ours[0]]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 640 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 641 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 642 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 643 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_id = group["id"].as_str().unwrap();</code> | `let` gắn tên `group_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 644 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let groups = f</code> | `let` gắn tên `groups` với kết quả biểu thức bên phải. |
| 645 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/groups/all", None, StatusCode::OK)</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 646 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 647 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(groups["data"][0]["id"], group_id);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 648 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_sims = f</code> | `let` gắn tên `group_sims` với kết quả biểu thức bên phải. |
| 649 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 650 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 651 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/groups/{group_id}/sims"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 652 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 653 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 654 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 655 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 656 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(group_sims["data"], json!([f.ours[0]]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 657 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = f</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. |
| 658 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 659 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 660 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sim-codes",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 661 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"code":"SMOKE","simIds":[f.ours[0]]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 662 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 663 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 664 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 665 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code_id = code["id"].as_str().unwrap();</code> | `let` gắn tên `code_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 666 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.call(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 667 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 668 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sim-codes",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 669 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"code":"SMOKE"})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 670 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CONFLICT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 671 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 672 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 673 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let codes = f</code> | `let` gắn tên `codes` với kết quả biểu thức bên phải. |
| 674 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 675 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 676 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sim-codes?sort=simCount:desc",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 677 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 678 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 679 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 680 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 681 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(codes["data"][0]["_count"]["sims"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 682 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let code = f</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. |
| 683 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 684 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 685 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sim-codes/{code_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 686 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 687 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 688 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 689 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 690 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(code["_count"]["sims"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 691 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let members = f</code> | `let` gắn tên `members` với kết quả biểu thức bên phải. |
| 692 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 693 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 694 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sim-codes/{code_id}/sims-detail?sort=usedMB:desc"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 695 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 696 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 697 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 698 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 699 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(members["data"][0]["usedMB"], 10.75);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 700 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let detail = f.call(Method::GET, &amp;format!("/sims?groupId={}&amp;groupId={group_id}&amp;simCode={}&amp;simCode={code_id}&amp;sort=simGroups:desc", Uuid::new_v4(), Uuid::new_v4()), None, StatusCode::OK).await;</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 701 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(detail["data"][0]["simCode"]["id"], code_id);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 702 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(detail["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 703 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert = f</code> | `let` gắn tên `alert` với kết quả biểu thức bên phải. |
| 704 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 705 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 706 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 707 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"label":"Fleet quota","thresholdMB":10,"groupId":group_id})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 708 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 709 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 710 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 711 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert_id = alert["id"].as_str().unwrap();</code> | `let` gắn tên `alert_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 712 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let checked = f</code> | `let` gắn tên `checked` với kết quả biểu thức bên phải. |
| 713 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 714 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 715 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/alerts/triggered/{}/{alert_id}/check", f.ours[0]),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 716 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"checked":true})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 717 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 718 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 719 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 720 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(checked["checked"], true);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 721 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let toggled = f</code> | `let` gắn tên `toggled` với kết quả biểu thức bên phải. |
| 722 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 723 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 724 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/alerts/{alert_id}/toggle-active"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 725 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 726 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 727 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 728 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 729 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(toggled["status"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 730 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alerts = f</code> | `let` gắn tên `alerts` với kết quả biểu thức bên phải. |
| 731 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 732 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 733 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts?status=2&amp;label=quota",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 734 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 735 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 736 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 737 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 738 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(alerts["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 739 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(alerts.get("page").is_none());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm tra Option đang vắng mặt. |
| 740 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let changed = f</code> | `let` gắn tên `changed` với kết quả biểu thức bên phải. |
| 741 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 742 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 743 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/alerts/{alert_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 744 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"status":1,"label":"Updated","groupId":null})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 745 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 746 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 747 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 748 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(changed["groupId"], Value::Null);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 749 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(changed["label"], "Updated");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 750 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let checked = f</code> | `let` gắn tên `checked` với kết quả biểu thức bên phải. |
| 751 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 752 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 753 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/alerts/bulk-check-status",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 754 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"ids":[alert_id, alert_id]})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 755 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 756 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 757 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 758 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(checked, json!({"checked":1,"requested":2}));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 759 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.call(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 760 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::DELETE,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 761 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/alerts/{alert_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 762 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 763 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NO_CONTENT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 764 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 765 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 766 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.cleanup().await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 767 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 768 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 769 | <code>#[tokio::test]</code> | Đánh dấu ca kiểm thử bất đồng bộ dùng runtime Tokio. |
| 770 | <code>#[ignore = "requires OPERATIONS_TEST_DATABASE_URL and DATABASE_URL for a disposable migrated PostgreSQL"]</code> | Chỉ chạy ca này tường minh vì cần PostgreSQL thử nghiệm. |
| 771 | <code>async fn statistics_overview_counts_each_matching_sim_once() {</code> | Test một SIM chỉ tăng bộ đếm cảnh báo một lần, dù khớp nhiều cấu hình. |
| 772 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let f = Fixture::new().await;</code> | Tạo fixture gồm hai tài khoản và dữ liệu SIM riêng của test. |
| 773 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET status = 1 WHERE account_id = $1 AND id = $2")</code> | Đặt SIM đầu tiên thành trạng thái Mới để kiểm nhóm status 1. |
| 774 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 775 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.ours[0])</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 776 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;f.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 777 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 778 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 779 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET product_code = 'EXCLUDED' WHERE account_id = $1 AND id = $2")</code> | Gán mã EXCLUDED cho SIM thứ hai để kiểm loại cảnh báo tắt và cảnh báo từ tài khoản khác. |
| 780 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 781 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.ours[1])</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 782 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;f.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 783 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 784 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 785 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 786 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let only_product = Uuid::new_v4();</code> | Tạo định danh cho SIM chỉ khớp cảnh báo sản phẩm. |
| 787 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let only_group = Uuid::new_v4();</code> | Tạo định danh cho SIM chỉ khớp theo nhóm. |
| 788 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let only_direct = Uuid::new_v4();</code> | Tạo định danh cho SIM chỉ khớp theo UUID. |
| 789 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (id, phone, product, status) in [</code> | Tạo ba SIM để từng loại đích cảnh báo có thể được kiểm độc lập. |
| 790 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(only_product, "841000000003", "TEST", 3),</code> | SIM trạng thái 3 dùng mã TEST để chỉ khớp cảnh báo sản phẩm. |
| 791 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(only_group, "841000000004", "GROUP", 4),</code> | SIM status 4 sẽ thuộc nhóm có cảnh báo, ngoài ba trạng thái được đếm riêng. |
| 792 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(only_direct, "841000000005", "DIRECT", 2),</code> | SIM status 2 mang mã DIRECT và có cấu hình theo UUID. |
| 793 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 794 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 795 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sims (id,account_id,phone_number,product_code,status,created_at)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 796 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,CURRENT_DATE)",</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 797 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 798 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 799 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 800 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(phone)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 801 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(product)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 802 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 803 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;f.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 804 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 805 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 806 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 807 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group = f</code> | Tạo nhóm SIM bằng chính API đang kiểm thử. |
| 808 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(</code> | Gọi phương thức `call` trên giá trị của dòng trước trong chuỗi xử lý. |
| 809 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 810 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/groups",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 811 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"name":"Overview group","simIds":[f.ours[0],only_group]})),</code> | Đưa SIM đầu tiên và SIM kiểm nhánh nhóm vào cùng nhóm. |
| 812 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 813 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 814 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 815 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_id = Uuid::parse_str(group["id"].as_str().unwrap()).unwrap();</code> | Lấy UUID nhóm từ phản hồi để tạo cấu hình có đích là nhóm. |
| 816 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (tenant, sim, group, product, status) in [</code> | Tạo các cấu hình phủ trường hợp nhiều cảnh báo cùng khớp, cảnh báo tắt và tài khoản khác. |
| 817 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.account, Some(f.ours[0]), Some(group_id), Some("TEST"), 1),</code> | Cấu hình này khớp SIM đầu tiên theo cả UUID, nhóm và mã sản phẩm. |
| 818 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.account, None, None, Some("TEST"), 1),</code> | Cấu hình thứ hai dùng cùng mã TEST để kiểm loại trùng mã sản phẩm. |
| 819 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.account, Some(only_direct), None, None, 1),</code> | Cấu hình này nhắm riêng vào UUID của SIM DIRECT. |
| 820 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.account, Some(f.ours[1]), None, Some("EXCLUDED"), 2),</code> | Cấu hình tắt dù có UUID và mã EXCLUDED đúng vẫn phải bỏ qua. |
| 821 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(f.other, None, None, Some("EXCLUDED"), 1),</code> | Cấu hình mang mã EXCLUDED của tài khoản khác phải nằm ngoài phép đếm. |
| 822 | <code>&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 823 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 824 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO alert_configs</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 825 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(id,account_id,label,threshold_mb,sim_id,group_id,product_code,status)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 826 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,'Overview test',999999,$3,$4,$5,$6)",</code> | Dùng ngưỡng cao để thấy phép đếm này dựa vào phạm vi cảnh báo được cấu hình, còn ngưỡng sử dụng thuộc luồng cảnh báo khác. |
| 827 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 828 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 829 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(tenant)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 830 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(sim)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 831 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(group)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 832 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(product)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 833 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 834 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;f.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 835 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 836 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 837 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 838 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 839 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let overview = f</code> | `let` gắn tên `overview` với kết quả biểu thức bên phải. |
| 840 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/statistics/overview", None, StatusCode::OK)</code> | Đọc tổng quan qua HTTP bằng phiên của tài khoản fixture. |
| 841 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 842 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 843 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;overview,</code> | Dùng `overview` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 844 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"totalSims":5,"newSims":1,"needConfirmationSims":2,"confirmedSims":1,"simsWithAlert":4})</code> | Kiểm đủ năm số đếm. Có năm SIM và bốn SIM khớp ít nhất một cảnh báo hợp lệ. |
| 845 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 846 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 847 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM sims WHERE account_id = $1")</code> | Bỏ SIM của tài khoản fixture để kiểm trường hợp không còn bản ghi. |
| 848 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(f.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 849 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;f.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 850 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 851 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 852 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let empty = f</code> | `let` gắn tên `empty` với kết quả biểu thức bên phải. |
| 853 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.call(Method::GET, "/statistics/overview", None, StatusCode::OK)</code> | Gọi lại cùng API và yêu cầu HTTP 200 khi danh sách SIM trống. |
| 854 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 855 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 856 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;empty,</code> | Dùng `empty` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 857 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"totalSims":0,"newSims":0,"needConfirmationSims":0,"confirmedSims":0,"simsWithAlert":0})</code> | Kiểm tất cả số đếm bằng 0 khi tài khoản không có SIM. |
| 858 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 859 | <code>&nbsp;&nbsp;&nbsp;&nbsp;f.cleanup().await;</code> | Xóa dữ liệu thử nghiệm đã tạo trong fixture. |
| 860 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
