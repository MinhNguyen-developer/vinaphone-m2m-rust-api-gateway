# Chú giải src/config.rs

Đọc biến môi trường với mặc định có chủ đích và kiểm tra giá trị ngay khi bắt đầu.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/config.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::{</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;collections::HashMap, env, fs, io::ErrorKind, net::IpAddr, path::PathBuf, sync::LazyLock,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time::Duration,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 6 | <code>use anyhow::{Context, Result, ensure};</code> | Đưa tên vào scope từ `anyhow`, kiểu lỗi của CLI và ngữ cảnh lỗi. |
| 7 | <code>use axum::http::HeaderValue;</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 8 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 9 | <code>pub struct Config {</code> | Khai báo `struct` `Config` để nhóm các trường hoặc phần tử thành một kiểu. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub node_env: String,</code> | Trường hoặc tham số `node_env` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub app_env: String,</code> | Trường hoặc tham số `app_env` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub rust_log: String,</code> | Trường hoặc tham số `rust_log` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub host: IpAddr,</code> | Trường hoặc tham số `host` có kiểu `IpAddr`. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub port: u16,</code> | Trường hoặc tham số `port` có kiểu `u16`, số nguyên không dấu 16 bit. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub api_prefix: String,</code> | Trường hoặc tham số `api_prefix` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub frontend_origin: HeaderValue,</code> | Trường hoặc tham số `frontend_origin` có kiểu `HeaderValue`. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub database_url: String,</code> | Trường hoặc tham số `database_url` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub database_max_connections: u32,</code> | Trường hoặc tham số `database_max_connections` có kiểu `u32`, số nguyên không dấu 32 bit. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub jwt_secret: String,</code> | Trường hoặc tham số `jwt_secret` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub token_encryption_key: String,</code> | Trường hoặc tham số `token_encryption_key` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub vinaphone_base_url: String,</code> | Trường hoặc tham số `vinaphone_base_url` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub oneiot_base_url: String,</code> | Trường hoặc tham số `oneiot_base_url` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub vinaphone_email: String,</code> | Trường hoặc tham số `vinaphone_email` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub upstream_timeout: Duration,</code> | Trường hoặc tham số `upstream_timeout` có kiểu `Duration`, khoảng thời gian. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub upstream_data_timeout: Duration,</code> | Trường hoặc tham số `upstream_data_timeout` có kiểu `Duration`, khoảng thời gian. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub sync_cron: String,</code> | Trường hoặc tham số `sync_cron` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub cron_secret: String,</code> | Trường hoặc tham số `cron_secret` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub openai_api_key: String,</code> | Trường hoặc tham số `openai_api_key` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub openai_model: String,</code> | Trường hoặc tham số `openai_model` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub openai_base_url: String,</code> | Trường hoặc tham số `openai_base_url` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub jobs_enabled: bool,</code> | Trường hoặc tham số `jobs_enabled` có kiểu `bool`, giá trị đúng hoặc sai. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub backup: BackupConfig,</code> | Trường hoặc tham số `backup` có kiểu `BackupConfig`. |
| 33 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 34 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 35 | <code>pub struct BackupConfig {</code> | Khai báo `struct` `BackupConfig` để nhóm các trường hoặc phần tử thành một kiểu. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub cron: String,</code> | Trường hoặc tham số `cron` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub timezone: String,</code> | Trường hoặc tham số `timezone` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub recipient: String,</code> | Trường hoặc tham số `recipient` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub artifact_prefix: String,</code> | Trường hoặc tham số `artifact_prefix` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub temp_directory: Option&lt;PathBuf&gt;,</code> | Trường hoặc tham số `temp_directory` có kiểu `Option<PathBuf>` cho phép có dữ liệu hoặc None. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub smtp_host: String,</code> | Trường hoặc tham số `smtp_host` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub smtp_port: u16,</code> | Trường hoặc tham số `smtp_port` có kiểu `u16`, số nguyên không dấu 16 bit. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub smtp_secure: bool,</code> | Trường hoặc tham số `smtp_secure` có kiểu `bool`, giá trị đúng hoặc sai. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub smtp_user: String,</code> | Trường hoặc tham số `smtp_user` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub smtp_password: String,</code> | Trường hoặc tham số `smtp_password` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub smtp_from: String,</code> | Trường hoặc tham số `smtp_from` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 47 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 48 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 49 | <code>impl Config {</code> | Bắt đầu khối impl cho `Config`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn from_env() -&gt; Result&lt;Self&gt; {</code> | Khai báo hàm `from_env`. Phần sau -> là kiểu kết quả `Result<Self>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let file = match fs::read_to_string(".env") {</code> | `let` gắn tên `file` với kết quả biểu thức bên phải. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(text) =&gt; dotenv_values(&amp;text),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) if error.kind() == ErrorKind::NotFound =&gt; HashMap::new(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; return Err(error).context("Could not read the local .env"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::from_lookup(&#124;name&#124; env::var(name).ok().or_else(&#124;&#124; file.get(name).cloned()))</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(crate) fn from_lookup(lookup: impl Fn(&amp;str) -&gt; Option&lt;String&gt;) -&gt; Result&lt;Self&gt; {</code> | Khai báo hàm `from_lookup`. Phần sau -> là kiểu kết quả `Option<String>) -> Result<Self>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let value = &#124;name, default: &amp;str&#124; {</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;lookup(name)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;value&#124; !value.is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; default.to_owned())</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. || mở closure không nhận đối số. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 65 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let node_env = value("NODE_ENV", "development");</code> | `let` gắn tên `node_env` với kết quả biểu thức bên phải. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let app_env = value("APP_ENV", &amp;node_env);</code> | `let` gắn tên `app_env` với kết quả biểu thức bên phải. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let database_url = value("DATABASE_URL", "");</code> | `let` gắn tên `database_url` với kết quả biểu thức bên phải. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(!database_url.is_empty(), "DATABASE_URL is required");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. Kiểm chuỗi hoặc collection rỗng. |
| 70 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let jwt_secret = value("JWT_SECRET", "");</code> | `let` gắn tên `jwt_secret` với kết quả biểu thức bên phải. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!jwt_secret.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; (node_env != "production"</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !matches!(</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. || mở closure không nhận đối số. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jwt_secret.as_str(),</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"changeme" &#124; "change_me_to_a_long_random_string"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"JWT_SECRET must be set to the gateway signing key"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 81 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let prefix = lookup("API_PREFIX").unwrap_or_else(&#124;&#124; "api/v1".to_owned());</code> | `let` gắn tên `prefix` với kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. || mở closure không nhận đối số. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let prefix = prefix.trim_matches('/');</code> | `let` gắn tên `prefix` với kết quả biểu thức bên phải. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;prefix.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; prefix.split('/').all(&#124;part&#124; {</code> | Tách chuỗi thành các phần theo dấu phân cách. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!part.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; part != "."</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; part != ".."</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; part.bytes().all(&#124;byte&#124; {</code> | Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;byte.is_ascii_alphanumeric() &#124;&#124; matches!(byte, b'-' &#124; b'_' &#124; b'.')</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"API_PREFIX must contain plain URL path segments"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 96 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let frontend_origin = value("FRONTEND_URL", "http://localhost:5173");</code> | `let` gắn tên `frontend_origin` với kết quả biểu thức bên phải. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let frontend_url = url::Url::parse(&amp;frontend_origin).context("Invalid FRONTEND_URL")?;</code> | `let` gắn tên `frontend_url` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(frontend_url.scheme(), "http" &#124; "https")</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; frontend_url.origin().ascii_serialization() == frontend_origin,</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"FRONTEND_URL must be an HTTP(S) origin, such as http://localhost:5173"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let database_max_connections = value("DATABASE_MAX_CONNECTIONS", "10")</code> | `let` gắn tên `database_max_connections` với kết quả biểu thức bên phải. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.parse()</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.context("Invalid DATABASE_MAX_CONNECTIONS")?;</code> | Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;database_max_connections &gt; 0,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"DATABASE_MAX_CONNECTIONS must be positive"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 111 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let smtp_user = value("SMTP_USER", "");</code> | `let` gắn tên `smtp_user` với kết quả biểu thức bên phải. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let smtp_from = value("SMTP_FROM", &amp;smtp_user);</code> | `let` gắn tên `smtp_from` với kết quả biểu thức bên phải. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let temp_directory = lookup("BACKUP_TEMP_DIRECTORY")</code> | `let` gắn tên `temp_directory` với kết quả biểu thức bên phải. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;path&#124; !path.is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(PathBuf::from);</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 117 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;node_env,</code> | Dùng `node_env` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app_env,</code> | Dùng `app_env` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rust_log: value("RUST_LOG", "info"),</code> | Gán `rust_log` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;host: value("HOST", "0.0.0.0").parse().context("Invalid HOST")?,</code> | Gán `host` từ biểu thức bên phải trong struct hoặc tham số có tên. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;port: value("PORT", "3000").parse().context("Invalid PORT")?,</code> | Gán `port` từ biểu thức bên phải trong struct hoặc tham số có tên. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;api_prefix: prefix.to_owned(),</code> | Gán `api_prefix` từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;frontend_origin: frontend_origin.parse()?,</code> | Gán `frontend_origin` từ biểu thức bên phải trong struct hoặc tham số có tên. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;database_url,</code> | Dùng `database_url` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;database_max_connections,</code> | Dùng `database_max_connections` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jwt_secret,</code> | Dùng `jwt_secret` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;token_encryption_key: value("VINAPHONE_TOKEN_ENCRYPTION_KEY", ""),</code> | Gán `token_encryption_key` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_base_url: value(</code> | Gán `vinaphone_base_url` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"VINAPHONE_API_BASE_URL",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"https://api-m2m.vinaphone.com.vn/api",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;oneiot_base_url: value(</code> | Gán `oneiot_base_url` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"VINAPHONE_ONEIOT_BASE_URL",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"https://api-m2m.oneiot.com.vn/api",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_email: value("VINAPHONE_API_EMAIL", ""),</code> | Gán `vinaphone_email` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;upstream_timeout: milliseconds(</code> | Gán `upstream_timeout` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value("VINAPHONE_API_TIMEOUT_MS", "10000"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"VINAPHONE_API_TIMEOUT_MS",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)?,</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. Toán tử ? lan truyền lỗi. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;upstream_data_timeout: milliseconds(</code> | Gán `upstream_data_timeout` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value("VINAPHONE_API_DATA_TIMEOUT_MS", "120000"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"VINAPHONE_API_DATA_TIMEOUT_MS",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)?,</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. Toán tử ? lan truyền lỗi. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sync_cron: value("SYNC_CRON", "*/10 * * * *"),</code> | Gán `sync_cron` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cron_secret: value("CRON_SECRET", ""),</code> | Gán `cron_secret` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;openai_api_key: value("OPENAI_API_KEY", ""),</code> | Gán `openai_api_key` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;openai_model: value("OPENAI_MODEL", ""),</code> | Gán `openai_model` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;openai_base_url: value("OPENAI_BASE_URL", "https://api.openai.com/v1"),</code> | Gán `openai_base_url` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs_enabled: boolean(&amp;value("JOBS_ENABLED", "true"), "JOBS_ENABLED")?,</code> | Trường hoặc tham số `jobs_enabled` có kiểu `boolean(&value("JOBS_ENABLED", "true"), "JOBS_ENABLED")?`. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;backup: BackupConfig {</code> | Trường hoặc tham số `backup` có kiểu `BackupConfig {`. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cron: value("BACKUP_CRON", "0 18 * * 1-6"),</code> | Gán `cron` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;timezone: value("BACKUP_TIMEZONE", "Asia/Bangkok"),</code> | Gán `timezone` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;recipient: value("BACKUP_EMAIL_TO", ""),</code> | Gán `recipient` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;artifact_prefix: value("BACKUP_ARTIFACT_PREFIX", "vinaphone-backup"),</code> | Gán `artifact_prefix` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;temp_directory,</code> | Dùng `temp_directory` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_host: value("SMTP_HOST", ""),</code> | Gán `smtp_host` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_port: value("SMTP_PORT", "587")</code> | Gán `smtp_port` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.parse()</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.context("Invalid SMTP_PORT")?,</code> | Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_secure: boolean(&amp;value("SMTP_SECURE", "false"), "SMTP_SECURE")?,</code> | Trường hoặc tham số `smtp_secure` có kiểu `boolean(&value("SMTP_SECURE", "false"), "SMTP_SECURE")?`. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_user,</code> | Dùng `smtp_user` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_password: value("SMTP_PASS", ""),</code> | Gán `smtp_password` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_from,</code> | Dùng `smtp_from` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 170 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 171 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 172 | <code>fn milliseconds(value: String, name: &amp;str) -&gt; Result&lt;Duration&gt; {</code> | Khai báo hàm `milliseconds`. Phần sau -> là kiểu kết quả `Result<Duration>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let number = value.parse().with_context(&#124;&#124; format!("Invalid {name}"))?;</code> | `let` gắn tên `number` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Sinh bối cảnh động bằng closure khi có lỗi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(number &gt; 0, "{name} must be positive");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Duration::from_millis(number))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 176 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 177 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 178 | <code>fn boolean(value: &amp;str, name: &amp;str) -&gt; Result&lt;bool&gt; {</code> | Khai báo hàm `boolean`. Phần sau -> là kiểu kết quả `Result<bool>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;value.parse().with_context(&#124;&#124; format!("Invalid {name}"))</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Sinh bối cảnh động bằng closure khi có lỗi. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 180 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 181 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 182 | <code>fn dotenv_values(text: &amp;str) -&gt; HashMap&lt;String, String&gt; {</code> | Khai báo hàm `dotenv_values`. Phần sau -> là kiểu kết quả `HashMap<String, String>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Match dotenv's KEY=value syntax, including unquoted cron expressions.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Reading a local map avoids changing process-global variables from a runtime thread.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;static ENTRY: LazyLock&lt;regex::Regex&gt; = LazyLock::new(&#124;&#124; {</code> | Khai báo `static` `ENTRY` để giữ một giá trị tồn tại trong toàn thời gian chạy. || mở closure không nhận đối số. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;regex::Regex::new(concat!(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;r#"(?m)^[ \t]*(?:export[ \t]+)?([A-Za-z0-9_.-]+)(?:[ \t]*=[ \t]*&#124;:[ \t]+)"#,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;r#"('(?:\\'&#124;[^'])*'&#124;"(?:\\"&#124;[^"])*"&#124;&#96;(?:\\&#96;&#124;[^&#96;])*&#96;&#124;[^#\r\n]*)[ \t]*(?:\#[^\r\n]*)?\r?$"#,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)).expect("static dotenv pattern")</code> | Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ENTRY</code> | Dùng `ENTRY` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.captures_iter(text)</code> | Gọi phương thức `captures_iter` trên giá trị của dòng trước trong chuỗi xử lý. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;captures&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let name = captures[1].to_owned();</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let value = captures[2].trim();</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let unquoted = ['\'', '"', '&#96;']</code> | `let` gắn tên `unquoted` với kết quả biểu thức bên phải. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find_map(&#124;quote&#124; {</code> | Trả kết quả Some đầu tiên khi áp closure lên từng phần tử. Cặp dấu thẳng bao đối số của closure. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;value</code> | Dùng `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.strip_prefix(quote)</code> | Gọi phương thức `strip_prefix` trên giá trị của dòng trước trong chuỗi xử lý. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;inner&#124; inner.strip_suffix(quote))</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(value);</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let value = if value.starts_with('"') &amp;&amp; value.ends_with('"') {</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;unquoted.replace("\\n", "\n").replace("\\r", "\r")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;unquoted.to_owned()</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(name, value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 212 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 213 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 214 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 215 | <code>mod tests {</code> | Khai báo module `tests`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use super::*;</code> | Đưa tên vào scope từ `super`, module cha. |
| 217 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn reads_existing_node_dotenv_format_after_an_unquoted_cron() {</code> | Khai báo hàm `reads_existing_node_dotenv_format_after_an_unquoted_cron`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let sample = r#"export BACKUP_CRON=0 18 * * 1-6</code> | `let` gắn tên `sample` với kết quả biểu thức bên phải. |
| 221 | <code>SMTP_PASS='fake # literal password'</code> | Cập nhật `SMTP_PASS` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 222 | <code>CREDENTIAL="fake\nsecond"</code> | Cập nhật `CREDENTIAL` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 223 | <code>JWT_SECRET=abc # inline comment</code> | Cập nhật `JWT_SECRET` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 224 | <code>EMPTY=</code> | Cập nhật `EMPTY` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 225 | <code>AFTER_EMPTY=value</code> | Cập nhật `AFTER_EMPTY` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 226 | <code>"#;</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let values = dotenv_values(sample);</code> | `let` gắn tên `values` với kết quả biểu thức bên phải. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(values["BACKUP_CRON"], "0 18 * * 1-6");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(values["SMTP_PASS"], "fake # literal password");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(values["CREDENTIAL"], "fake\nsecond");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(values["JWT_SECRET"], "abc");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(values["EMPTY"], "");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(values["AFTER_EMPTY"], "value");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
