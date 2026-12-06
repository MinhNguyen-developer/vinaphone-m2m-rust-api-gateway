# Chú giải src/database.rs

Quản lý kết nối, chạy lại lịch sử Prisma bằng checksum và nạp fixture an toàn trong giao dịch.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/database.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::{path::Path, str::FromStr, time::Duration};</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>use anyhow::{Context, Result, bail, ensure};</code> | Đưa tên vào scope từ `anyhow`, kiểu lỗi của CLI và ngữ cảnh lỗi. |
| 4 | <code>use sha2::{Digest, Sha256};</code> | Đưa tên vào scope từ `sha2`, module hoặc crate chỉ rõ trong đường dẫn. |
| 5 | <code>use sqlx::{</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;PgPool, Postgres, Transaction,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;postgres::{PgConnectOptions, PgPoolOptions},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 9 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 10 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 11 | <code>use crate::config::Config;</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 12 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 13 | <code>// Prisma's PostgreSQL migrator uses the same advisory lock key.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 14 | <code>const MIGRATION_LOCK: i64 = 72_707_369;</code> | Khai báo `const` `MIGRATION_LOCK` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 15 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 16 | <code>pub async fn connect(config: &amp;Config) -&gt; Result&lt;PgPool&gt; {</code> | Khai báo hàm `connect`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<PgPool>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let options =</code> | `let` gắn tên `options` với kết quả biểu thức bên phải. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;PgConnectOptions::from_str(&amp;config.database_url).context("Invalid DATABASE_URL")?;</code> | Parse dữ liệu từ tham chiếu chuỗi sang kiểu đích. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let options = if let Some(schema) = database_schema(&amp;config.database_url)? {</code> | `let` gắn tên `options` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;options.options([("search_path", schema.as_str())])</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;options</code> | Dùng `options` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;PgPoolOptions::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.max_connections(config.database_max_connections)</code> | Gọi phương thức `max_connections` trên giá trị của dòng trước trong chuỗi xử lý. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.acquire_timeout(Duration::from_secs(10))</code> | Gọi phương thức `acquire_timeout` trên giá trị của dòng trước trong chuỗi xử lý. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.after_connect(&#124;connection, _&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Box::pin(async move {</code> | Khối async move chuyển các biến được capture vào future. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET TIME ZONE 'UTC'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(connection)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.connect_with(options)</code> | Gọi phương thức `connect_with` trên giá trị của dòng trước trong chuỗi xử lý. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.context("Could not connect to PostgreSQL")</code> | Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. |
| 38 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 39 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 40 | <code>pub(crate) fn database_schema(database_url: &amp;str) -&gt; Result&lt;Option&lt;String&gt;&gt; {</code> | Khai báo hàm `database_schema`. Phần sau -> là kiểu kết quả `Result<Option<String>>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let url = url::Url::parse(database_url).context("Invalid DATABASE_URL")?;</code> | `let` gắn tên `url` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let schema = url.query_pairs().find(&#124;(name, _)&#124; name == "schema");</code> | `let` gắn tên `schema` với kết quả biểu thức bên phải. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let Some((_, schema)) = schema else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(None);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!schema.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; schema</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bytes()</code> | Gọi phương thức `bytes` trên giá trị của dòng trước trong chuỗi xử lý. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.all(&#124;byte&#124; byte.is_ascii_alphanumeric() &#124;&#124; byte == b'_'),</code> | Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Prisma schema in DATABASE_URL must be a plain PostgreSQL identifier"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Some(schema.into_owned()))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 54 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 55 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 56 | <code>pub async fn migrate(pool: &amp;PgPool, directory: &amp;Path) -&gt; Result&lt;usize&gt; {</code> | Khai báo hàm `migrate`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<usize>`. Áp các migration còn thiếu sau khi xác minh ledger và mỗi checksum. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let migrations = read_migrations(directory)?;</code> | `let` gắn tên `migrations` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = pool.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET LOCAL lock_timeout = '10s'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SELECT pg_advisory_xact_lock($1)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(MIGRATION_LOCK)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure_migration_table(&amp;mut tx).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 67 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let history = sqlx::query_as::&lt;_, (String, String, bool)&gt;(</code> | `let` gắn tên `history` với kết quả biểu thức bên phải. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT migration_name, checksum, finished_at IS NOT NULL</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM _prisma_migrations WHERE rolled_back_at IS NULL ORDER BY started_at",</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;mut *tx)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (name, applied_checksum, completed) in &amp;history {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(*completed, "Database has an unfinished migration {name}");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (_, source) = migrations</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;(candidate, _)&#124; candidate == name)</code> | Gọi phương thức `find` trên giá trị của dòng trước trong chuỗi xử lý. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_context(&#124;&#124; format!("Database migration {name} is absent from this release"))?;</code> | Sinh bối cảnh động bằng closure khi có lỗi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches_checksum(source, applied_checksum),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Checksum mismatch for migration {name}"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 85 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut applied = 0;</code> | `let mut` gắn tên `applied` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (name, source) in migrations {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if history</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;(applied_name, _, _)&#124; applied_name == &amp;name)</code> | Gọi phương thức `any` trên giá trị của dòng trước trong chuỗi xử lý. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;continue;</code> | Bỏ phần còn lại của lượt này và chuyển sang lượt kế tiếp. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let statements = migration_statements(&amp;source)?;</code> | `let` gắn tên `statements` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::raw_sql(&amp;statements)</code> | Gửi SQL tĩnh, có thể chứa nhiều statement. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_context(&#124;&#124; format!("Could not apply migration {name}"))?;</code> | Sinh bối cảnh động bằng closure khi có lỗi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO _prisma_migrations</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(id, checksum, finished_at, migration_name, applied_steps_count)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1, $2, now(), $3, 1)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4().to_string())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Tạo String từ dạng hiển thị của giá trị. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(checksum(&amp;source))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;applied += 1;</code> | Cập nhật `applied` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 111 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(applied)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 114 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 115 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 116 | <code>fn read_migrations(directory: &amp;Path) -&gt; Result&lt;Vec&lt;(String, String)&gt;&gt; {</code> | Khai báo hàm `read_migrations`. Phần sau -> là kiểu kết quả `Result<Vec<(String, String)>>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut migrations = Vec::new();</code> | `let mut` gắn tên `migrations` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for item in std::fs::read_dir(directory).context("Could not read the migrations directory")? {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let item = item?;</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !item.file_type()?.is_dir() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;continue;</code> | Bỏ phần còn lại của lượt này và chuyển sang lượt kế tiếp. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let name = item</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.file_name()</code> | Gọi phương thức `file_name` trên giá trị của dòng trước trong chuỗi xử lý. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_string()</code> | Gọi phương thức `into_string` trên giá trị của dòng trước trong chuỗi xử lý. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; anyhow::anyhow!("Invalid migration directory name"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let source = std::fs::read_to_string(item.path().join("migration.sql"))</code> | `let` gắn tên `source` với kết quả biểu thức bên phải. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_context(&#124;&#124; format!("Could not read migration {name}"))?;</code> | Sinh bối cảnh động bằng closure khi có lỗi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. || mở closure không nhận đối số. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;migrations.push((name, source));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(!migrations.is_empty(), "No PostgreSQL migrations found");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. Kiểm chuỗi hoặc collection rỗng. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;migrations.sort_by(&#124;first, second&#124; first.0.cmp(&amp;second.0));</code> | Sắp xếp theo kết quả phép so sánh do closure cung cấp. Cặp dấu thẳng bao đối số của closure. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(migrations)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 134 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 135 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 136 | <code>async fn ensure_migration_table(tx: &amp;mut Transaction&lt;'_, Postgres&gt;) -&gt; Result&lt;()&gt; {</code> | Khai báo hàm `ensure_migration_table`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<()>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::raw_sql(</code> | Gửi SQL tĩnh, có thể chứa nhiều statement. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"CREATE TABLE IF NOT EXISTS _prisma_migrations (</code> | Tạo bảng với các cột và ràng buộc trong nhóm dấu ngoặc. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id VARCHAR(36) PRIMARY KEY NOT NULL,</code> | Cột `id` (khóa định danh duy nhất của bản ghi) dùng kiểu PostgreSQL `VARCHAR` và cấm NULL, tham gia khóa chính. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;checksum VARCHAR(64) NOT NULL,</code> | Cột `checksum` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;finished_at TIMESTAMPTZ,</code> | Cột `finished_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;migration_name VARCHAR(255) NOT NULL,</code> | Cột `migration_name` dùng kiểu PostgreSQL `VARCHAR` và cấm NULL. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;logs TEXT,</code> | Cột `logs` dùng kiểu PostgreSQL `TEXT`. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rolled_back_at TIMESTAMPTZ,</code> | Cột `rolled_back_at` dùng kiểu PostgreSQL `TIMESTAMPTZ`. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;started_at TIMESTAMPTZ NOT NULL DEFAULT now(),</code> | Cột `started_at` dùng kiểu PostgreSQL `TIMESTAMPTZ` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;applied_steps_count INTEGER NOT NULL DEFAULT 0</code> | Cột `applied_steps_count` dùng kiểu PostgreSQL `INTEGER` và cấm NULL, có giá trị mặc định khi INSERT bỏ cột. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)",</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut **tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 152 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 153 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 154 | <code>fn checksum(sql: &amp;str) -&gt; String {</code> | Khai báo hàm `checksum`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;hex::encode(Sha256::digest(sql.as_bytes()))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 156 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 157 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 158 | <code>fn matches_checksum(sql: &amp;str, stored: &amp;str) -&gt; bool {</code> | Khai báo hàm `matches_checksum`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if checksum(sql) == stored {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return true;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let lf = sql.replace("\r\n", "\n");</code> | `let` gắn tên `lf` với kết quả biểu thức bên phải. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;checksum(&amp;lf) == stored &#124;&#124; checksum(&amp;lf.replace('\n', "\r\n")) == stored</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 164 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 165 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 166 | <code>fn migration_statements(sql: &amp;str) -&gt; Result&lt;String&gt; {</code> | Khai báo hàm `migration_statements`. Phần sau -> là kiểu kết quả `Result<String>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Historical files with their own outer transaction use a single BEGIN/COMMIT pair.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// The runner owns this boundary so the SQL and ledger entry commit together.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut lines = sql.lines().peekable();</code> | `let mut` gắn tên `lines` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut result = String::with_capacity(sql.len());</code> | `let mut` gắn tên `result` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;while lines</code> | Lặp lại khi điều kiện còn đúng hoặc pattern còn khớp. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.peek()</code> | Gọi phương thức `peek` trên giá trị của dòng trước trong chuỗi xử lý. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;line&#124; line.trim().is_empty() &#124;&#124; line.trim_start().starts_with("--"))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(line) = lines.next() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result.push_str(line);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result.push('\n');</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !lines</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.peek()</code> | Gọi phương thức `peek` trên giá trị của dòng trước trong chuỗi xử lý. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;line&#124; line.trim().eq_ignore_ascii_case("BEGIN;"))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. So sánh ASCII mà bỏ qua viết hoa hay viết thường. Cặp dấu thẳng bao đối số của closure. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(sql.to_owned());</code> | Kết thúc hàm ngay và trả giá trị cho caller. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;lines.next();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut committed = false;</code> | `let mut` gắn tên `committed` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for line in lines {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if line.trim().eq_ignore_ascii_case("COMMIT;") {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. So sánh ASCII mà bỏ qua viết hoa hay viết thường. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(!committed, "Multiple COMMIT statements in a migration");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;committed = true;</code> | Cập nhật `committed` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if committed &amp;&amp; !line.trim().is_empty() &amp;&amp; !line.trim_start().starts_with("--") {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;bail!("Unexpected statement after COMMIT in a migration");</code> | Trả lỗi ngay với thông điệp trong macro. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result.push_str(line);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result.push('\n');</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(committed, "Migration BEGIN is missing its closing COMMIT");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(result)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 201 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 202 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 203 | <code>pub async fn seed(pool: &amp;PgPool) -&gt; Result&lt;()&gt; {</code> | Khai báo hàm `seed`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<()>`. Bổ sung fixture trong giao dịch có giới hạn tên database. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = pool.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let name: String = sqlx::query_scalar("SELECT current_database()")</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tạo truy vấn trả về một cột mỗi hàng. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *tx)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;name.ends_with("_dev") &#124;&#124; name.ends_with("_test"),</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Seed only runs in a database ending in _dev or _test"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::raw_sql(include_str!("../fixtures/seed.sql"))</code> | Gửi SQL tĩnh, có thể chứa nhiều statement. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 217 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 218 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 219 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 220 | <code>mod tests {</code> | Khai báo module `tests`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use super::*;</code> | Đưa tên vào scope từ `super`, module cha. |
| 222 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn migration_preserves_plpgsql_and_handles_outer_transaction() {</code> | Khai báo hàm `migration_preserves_plpgsql_and_handles_outer_transaction`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let body = "DO $$ BEGIN NULL; END $$;";</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let sql = format!("-- comment\nBEGIN;\n{body}\nCOMMIT;\n");</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;migration_statements(&amp;sql).unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("-- comment\n{body}\n")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(migration_statements(body).unwrap(), body);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(migration_statements("BEGIN;\nSELECT 1;").is_err());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(migration_statements("BEGIN;\nCOMMIT;\nDELETE FROM sims;").is_err());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn honors_prisma_history_checksums_on_windows_and_unix() {</code> | Khai báo hàm `honors_prisma_history_checksums_on_windows_and_unix`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let sql = "SELECT 1;\nSELECT 2;\n";</code> | `let` gắn tên `sql` với kết quả biểu thức bên phải. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(matches_checksum(sql, &amp;checksum(&amp;sql.replace('\n', "\r\n"))));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(!matches_checksum(sql, &amp;checksum("SELECT 3;")));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 242 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
