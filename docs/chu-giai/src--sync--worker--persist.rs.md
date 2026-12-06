# Chú giải src/sync/worker/persist.rs

Thành phần của quy trình đồng bộ. Đọc cùng model và coordinator để thấy khi nào bước này được gọi.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/sync/worker/persist.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use super::super::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;coordinator::{Failure, Session},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;model::StepId,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>use super::{SavedSim, Sog, api_phone, integer, scalar};</code> | Đưa tên vào scope từ `super`, module cha. |
| 6 | <code>use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 7 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 8 | <code>use sqlx::Row;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 9 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 10 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 11 | <code>pub(super) async fn catalog(</code> | Khai báo hàm `catalog`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;session: &amp;Session,</code> | Trường hoặc tham số `session` có kiểu `&Session` là tham chiếu mượn để đọc. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;step: StepId,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `StepId`. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: i32,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `i32`, số nguyên có dấu 32 bit. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;name: &amp;str,</code> | Trường hoặc tham số `name` có kiểu `&str` là tham chiếu mượn để đọc. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;key: &amp;str,</code> | Trường hoặc tham số `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) có kiểu `&str` là tham chiếu mượn để đọc. |
| 17 | <code>) -&gt; Result&lt;(), Failure&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let statement = match step {</code> | `let` gắn tên `statement` với kết quả biểu thức bên phải. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StepId::RatingPlans =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO rating_plans (id, account_id, rating_plan_id, name, code, synced_at)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,(now() AT TIME ZONE 'UTC'))</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5` lúc thực thi. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,rating_plan_id)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET name=EXCLUDED.name, code=EXCLUDED.code, synced_at=EXCLUDED.synced_at"</code> | Cập nhật hàng đã có thay vì tạo hàng trùng khóa. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;r#"INSERT INTO "GroupSim" (id, account_id, group_id, name, group_key)</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,group_id)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET name=EXCLUDED.name, group_key=EXCLUDED.group_key"#</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(statement)</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(key)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;session.app.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 41 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 42 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 43 | <code>pub(super) async fn sim(</code> | Khai báo hàm `sim`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;session: &amp;Session,</code> | Trường hoặc tham số `session` có kiểu `&Session` là tham chiếu mượn để đọc. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;item: &amp;Value,</code> | Trường hoặc tham số `item` có kiểu `&Value` là tham chiếu mượn để đọc. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;phone: &amp;str,</code> | Trường hoặc tham số `phone` có kiểu `&str` là tham chiếu mượn để đọc. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;system_status: &amp;str,</code> | Trường hoặc tham số `system_status` có kiểu `&str` là tham chiếu mượn để đọc. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_status: i32,</code> | Trường hoặc tham số `vinaphone_status` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;used: f64,</code> | Trường hoặc tham số `used` có kiểu `f64`, số thực double precision. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sog: Option&lt;&amp;Sog&gt;,</code> | Trường hoặc tham số `sog` có kiểu `Option<&Sog>` cho phép có dữ liệu hoặc None. |
| 51 | <code>) -&gt; Result&lt;SavedSim, Failure&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;check_month(session)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = session.app.db.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let legacy = phone</code> | `let` gắn tên `legacy` với kết quả biểu thức bên phải. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.strip_prefix("84")</code> | Gọi phương thức `strip_prefix` trên giá trị của dòng trước trong chuỗi xử lý. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;suffix&#124; format!("0{suffix}"))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Cặp dấu thẳng bao đối số của closure. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; phone.into());</code> | || mở closure không nhận đối số. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stored_phone: String = sqlx::query_scalar(</code> | `let` gắn tên `stored_phone` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tạo truy vấn trả về một cột mỗi hàng. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT phone_number FROM sims WHERE account_id=$1 AND phone_number IN ($2,$3)</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY (phone_number=$2) DESC LIMIT 1",</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. Ứng dụng bind `$2` lúc thực thi. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(phone)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(legacy)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *tx)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; phone.into());</code> | || mở closure không nhận đối số. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let activated = provider_date(&amp;item["activatedDate"]);</code> | `let` gắn tên `activated` với kết quả biểu thức bên phải. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let contract_date = provider_date(&amp;item["contractDate"]).map(&#124;at&#124; at.date());</code> | `let` gắn tên `contract_date` với kết quả biểu thức bên phải. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let created = activated.unwrap_or_else(&#124;&#124; Utc::now().naive_utc()).date();</code> | `let` gắn tên `created` với kết quả biểu thức bên phải. || mở closure không nhận đối số. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = if used &gt; 0.0 { 2_i32 } else { 1 };</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rating_plan = integer(&amp;item["ratingPlanId"]);</code> | `let` gắn tên `rating_plan` với kết quả biểu thức bên phải. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let product = item["ratingPlanName"]</code> | `let` gắn tên `product` với kết quả biểu thức bên phải. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_str()</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(str::to_owned)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; {</code> | || mở closure không nhận đối số. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rating_plan</code> | Dùng `rating_plan` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;id&#124; id.to_string())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Tạo String từ dạng hiển thị của giá trị. Cặp dấu thẳng bao đối số của closure. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; "unknown".into())</code> | || mở closure không nhận đối số. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let imsi = scalar(&amp;item["imsi"]);</code> | `let` gắn tên `imsi` (mã nhận dạng thuê bao, giữ dạng chuỗi) với kết quả biểu thức bên phải. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let contract = item["contractCode"].as_str();</code> | `let` gắn tên `contract` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim_type = integer(&amp;item["simType"]);</code> | `let` gắn tên `sim_type` với kết quả biểu thức bên phải. |
| 84 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Preserve manual fields and the UUID of an existing zero-prefix SIM. Only NEW SIMs become ACTIVE.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query(</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sims</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(id,account_id,phone_number,product_code,system_status,vinaphone_status,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;used_mb,status,first_used_at,created_at,synced_at,imsi,contract_code,sim_type,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;contract_date,vinaphone_activated_at,customer_name,customer_code,contract_info,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;province_code,rating_plan_id,rating_plan_name,group_name,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_group_id,sog_group_name,sog_ma_goi,sog_is_owner,sog_master)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;($1,$2,$3,$4,$5,$6,$7,$8,CASE WHEN $8=2 THEN (now() AT TIME ZONE 'UTC') ELSE NULL END,$9,(now() AT TIME ZONE 'UTC'),$10,$11,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;COALESCE($12,0),$13,$14,$15-&gt;&gt;'customerName',$15-&gt;&gt;'customerCode',$15-&gt;&gt;'contractInfo',</code> | Trả về đối số khác NULL đầu tiên. Ứng dụng bind `$12`, `$13`, `$14`, `$15`, `$15`, `$15` lúc thực thi. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;$15-&gt;&gt;'provinceCode',$16,$15-&gt;&gt;'ratingPlanName',$15-&gt;&gt;'groupName',$17,$18,$19,$20,$21)</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,phone_number)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET</code> | Cập nhật hàng đã có thay vì tạo hàng trùng khóa. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;system_status=EXCLUDED.system_status, vinaphone_status=EXCLUDED.vinaphone_status,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;used_mb=EXCLUDED.used_mb, synced_at=EXCLUDED.synced_at,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status=CASE WHEN sims.status=1 AND EXCLUDED.used_mb&gt;0 THEN 2 ELSE sims.status END,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_used_at=CASE WHEN sims.status=1 AND EXCLUDED.used_mb&gt;0 THEN (now() AT TIME ZONE 'UTC') ELSE sims.first_used_at END,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;imsi=COALESCE(EXCLUDED.imsi,sims.imsi),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;contract_code=COALESCE(EXCLUDED.contract_code,sims.contract_code),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_type=COALESCE($12,sims.sim_type),</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;contract_date=EXCLUDED.contract_date, vinaphone_activated_at=EXCLUDED.vinaphone_activated_at,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;customer_name=CASE WHEN $15 ? 'customerName' THEN EXCLUDED.customer_name ELSE sims.customer_name END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;customer_code=CASE WHEN $15 ? 'customerCode' THEN EXCLUDED.customer_code ELSE sims.customer_code END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;contract_info=CASE WHEN $15 ? 'contractInfo' THEN EXCLUDED.contract_info ELSE sims.contract_info END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;province_code=CASE WHEN $15 ? 'provinceCode' THEN EXCLUDED.province_code ELSE sims.province_code END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rating_plan_id=CASE WHEN $15 ? 'ratingPlanId' THEN EXCLUDED.rating_plan_id ELSE sims.rating_plan_id END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rating_plan_name=CASE WHEN $15 ? 'ratingPlanName' THEN EXCLUDED.rating_plan_name ELSE sims.rating_plan_name END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;group_name=CASE WHEN $15 ? 'groupName' THEN EXCLUDED.group_name ELSE sims.group_name END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_group_id=COALESCE(EXCLUDED.sog_group_id,sims.sog_group_id),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_group_name=CASE WHEN $17 IS NOT NULL THEN EXCLUDED.sog_group_name ELSE sims.sog_group_name END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_ma_goi=CASE WHEN $17 IS NOT NULL THEN EXCLUDED.sog_ma_goi ELSE sims.sog_ma_goi END,</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_is_owner=COALESCE(EXCLUDED.sog_is_owner,sims.sog_is_owner),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog_master=CASE WHEN $17 IS NOT NULL THEN EXCLUDED.sog_master ELSE sims.sog_master END</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RETURNING id, phone_number, master_sim_code",</code> | Trả dữ liệu từ các hàng vừa thêm, sửa hoặc xóa. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;stored_phone)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(product)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(system_status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(vinaphone_status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(used)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(created)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(imsi)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(contract)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sim_type)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(contract_date)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(activated)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(json!(item))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(rating_plan)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sog.map(&#124;sog&#124; &amp;sog.id))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sog.and_then(&#124;sog&#124; sog.name.as_deref()))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Mượn và dereference nội dung bên trong Option. Cặp dấu thẳng bao đối số của closure. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sog.and_then(&#124;sog&#124; sog.package.as_deref()))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Mượn và dereference nội dung bên trong Option. Cặp dấu thẳng bao đối số của closure. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sog.map(&#124;sog&#124; sog.parent.is_none()))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Kiểm tra Option đang vắng mặt. Cặp dấu thẳng bao đối số của closure. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(sog.and_then(&#124;sog&#124; sog.parent.as_deref()))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Mượn và dereference nội dung bên trong Option. Cặp dấu thẳng bao đối số của closure. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *tx)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id: Uuid = row.try_get("id")?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Kiểu được khai báo là `Uuid`, UUID có kiểu rõ ràng. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO usage_history (id,account_id,sim_id,month,used_mb)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5)</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5` lúc thực thi. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,sim_id,month) DO UPDATE SET used_mb=EXCLUDED.used_mb",</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;session.month)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(used)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// A month rollover rolls back the SIM update together with its usage history.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;check_month(session)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(SavedSim {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;stored_phone: row.try_get("phone_number")?,</code> | Gán `stored_phone` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;provider_phone: phone.into(),</code> | Gán `provider_phone` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sog: sog.cloned(),</code> | Gán `sog` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;master_code: row.try_get("master_sim_code")?,</code> | Gán `master_code` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 167 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 168 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 169 | <code>pub(super) async fn member(session: &amp;Session, group: &amp;str, item: &amp;Value) -&gt; Result&lt;(), Failure&gt; {</code> | Khai báo hàm `member`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<(), Failure>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sim_group_members (id,account_id,group_id,msisdn,rating_plan_name,status,synced_at)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,$6,(now() AT TIME ZONE 'UTC'))</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6` lúc thực thi. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,group_id,msisdn)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET rating_plan_name=EXCLUDED.rating_plan_name,</code> | Cập nhật hàng đã có thay vì tạo hàng trùng khóa. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status=EXCLUDED.status, synced_at=EXCLUDED.synced_at",</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(group)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(api_phone(&amp;item["msisdn"]))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(item["ratingPlanName"].as_str())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(integer(&amp;item["status"]))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;session.app.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 186 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 187 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 188 | <code>pub(super) async fn monthly(</code> | Khai báo hàm `monthly`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;session: &amp;Session,</code> | Trường hoặc tham số `session` có kiểu `&Session` là tham chiếu mượn để đọc. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim: &amp;SavedSim,</code> | Trường hoặc tham số `sim` có kiểu `&SavedSim` là tham chiếu mượn để đọc. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;used: f64,</code> | Trường hoặc tham số `used` có kiểu `f64`, số thực double precision. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;quota: i32,</code> | Trường hoặc tham số `quota` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 193 | <code>) -&gt; Result&lt;(), Failure&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;check_month(session)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = session.app.db.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO monthly_data_usage (id,account_id,msisdn,month,data_used_mb,total_data)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,$6)</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6` lúc thực thi. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,msisdn,month)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET data_used_mb=EXCLUDED.data_used_mb, total_data=EXCLUDED.total_data",</code> | Cập nhật hàng đã có thay vì tạo hàng trùng khóa. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;sim.stored_phone)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;session.month)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(used)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(quota)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;check_month(session)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 213 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 214 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 215 | <code>pub(super) async fn aggregate(session: &amp;Session, master_code: &amp;str) -&gt; Result&lt;(), Failure&gt; {</code> | Khai báo hàm `aggregate`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<(), Failure>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE master_sims AS master</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SET used_mb=(SELECT COALESCE(SUM(sim.used_mb),0) FROM sims AS sim</code> | Chọn giá trị cột hoặc cấu hình phiên theo statement. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sim.account_id=$1 AND sim.master_sim_code=$2), synced_at=(now() AT TIME ZONE 'UTC')</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE master.account_id=$1 AND master.code=$2",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(session.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(master_code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;session.app.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 227 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 228 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 229 | <code>fn check_month(session: &amp;Session) -&gt; Result&lt;(), Failure&gt; {</code> | Khai báo hàm `check_month`. Phần sau -> là kiểu kết quả `Result<(), Failure>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if session.month_current() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(Failure::month_changed())</code> | Bọc lỗi vào Result để caller xử lý theo kiểu. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 236 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 237 | <code>fn provider_date(value: &amp;Value) -&gt; Option&lt;NaiveDateTime&gt; {</code> | Khai báo hàm `provider_date`. Phần sau -> là kiểu kết quả `Option<NaiveDateTime>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let value = value.as_str()?;</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;DateTime::parse_from_rfc3339(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok()</code> | Gọi phương thức `ok` trên giá trị của dòng trước trong chuỗi xử lý. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;at&#124; at.naive_utc())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_else(&#124;&#124; value.parse::&lt;NaiveDateTime&gt;().ok())</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. || mở closure không nhận đối số. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_else(&#124;&#124; {</code> | || mở closure không nhận đối số. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;NaiveDate::parse_from_str(value, "%Y-%m-%d")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok()?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_hms_opt(0, 0, 0)</code> | Gọi phương thức `and_hms_opt` trên giá trị của dòng trước trong chuỗi xử lý. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 248 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
