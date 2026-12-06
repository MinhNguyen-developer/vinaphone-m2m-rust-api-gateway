# Chú giải src/sync/store.rs

Ghi và đọc sync run, issue và trạng thái qua PostgreSQL; khôi phục kết quả đã lưu.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/sync/store.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use super::model::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ALL_JOBS, Issue, IssueStatus, Job, Mode, RetryTarget, Run, RunStatus, Scope, Source, Step,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;StepId, StepState, Target, build_plan, safe_message,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>use crate::error::{ApiError, ApiResult};</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 6 | <code>use chrono::{DateTime, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 7 | <code>use serde::Serialize;</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 8 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 9 | <code>use sqlx::{PgPool, Postgres, QueryBuilder, Row, postgres::PgRow};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 10 | <code>use std::collections::BTreeMap;</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 11 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 12 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 13 | <code>const ISSUE_PREVIEW: i64 = 100;</code> | Khai báo `const` `ISSUE_PREVIEW` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 14 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 15 | <code>pub(super) async fn insert_run(db: &amp;PgPool, account: Uuid, run: &amp;Run) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `insert_run`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sync_runs (id, account_id, source, status, jobs, scope, month, details,</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;revision, retry_of_run_id, created_at)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6`, `$7`, `$8`, `$9`, `$10`, `$11` lúc thực thi. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.source.name())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.status.name())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(json!(run.jobs))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(json!(run.scope))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;run.month)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(details(run))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.revision)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.retry_of_run_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.created_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 35 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 36 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 37 | <code>fn details(run: &amp;Run) -&gt; Value {</code> | Khai báo hàm `details`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;json!({</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"steps": run.steps,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"progressPercent": run.progress_percent,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"issueCount": run.issue_count,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 43 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 44 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 45 | <code>pub(super) async fn write_run(db: &amp;PgPool, account: Uuid, run: &amp;Run) -&gt; Result&lt;(), sqlx::Error&gt; {</code> | Khai báo hàm `write_run`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<(), sqlx::Error>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query(</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE sync_runs</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SET status=$3, revision=$4, details=$5, started_at=$6, finished_at=$7</code> | Chọn giá trị cột hoặc cấu hình phiên theo statement. Ứng dụng bind `$3`, `$4`, `$5`, `$6`, `$7` lúc thực thi. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND id=$2 AND revision &lt;= $4",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$4` lúc thực thi. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.status.name())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.revision)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(details(run))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.started_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.finished_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if result.rows_affected() != 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(sqlx::Error::RowNotFound);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 64 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 65 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 66 | <code>pub(super) async fn write_issue(</code> | Khai báo hàm `write_issue`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;key: &amp;str,</code> | Trường hoặc tham số `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) có kiểu `&str` là tham chiếu mượn để đọc. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;issue: &amp;Issue,</code> | Trường hoặc tham số `issue` (lỗi có ngữ cảnh bước và đối tượng để đọc hoặc thử lại) có kiểu `&Issue` là tham chiếu mượn để đọc. |
| 71 | <code>) -&gt; Result&lt;(), sqlx::Error&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sync_run_issues (id, account_id, run_id, step_id, operation, target_key,</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target, code, message, http_status, attempt, max_attempts,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status, retryable, retry_at, first_occurred_at,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_occurred_at, resolved_at)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6`, `$7`, `$8`, `$9`, `$10`, `$11`, `$12`, `$13`, `$14`, `$15`, `$16`, `$17`, `$18` lúc thực thi. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id, run_id, step_id, operation, target_key)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET target=EXCLUDED.target, code=EXCLUDED.code, message=EXCLUDED.message,</code> | Cập nhật hàng đã có thay vì tạo hàng trùng khóa. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http_status=EXCLUDED.http_status, attempt=EXCLUDED.attempt,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;max_attempts=EXCLUDED.max_attempts, status=EXCLUDED.status,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable=EXCLUDED.retryable, retry_at=EXCLUDED.retry_at,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_occurred_at=EXCLUDED.last_occurred_at, resolved_at=EXCLUDED.resolved_at</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sync_run_issues.last_occurred_at &lt;= EXCLUDED.last_occurred_at",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.run_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.step_id.name())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;issue.operation)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(key)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(json!(issue.target))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;issue.code)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;issue.message)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.http_status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.attempt)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.max_attempts)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.status.name())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.retryable)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.retry_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.first_occurred_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.last_occurred_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(issue.resolved_at)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 107 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 108 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 109 | <code>pub(super) async fn cooldown(db: &amp;PgPool, account: Uuid) -&gt; ApiResult&lt;Option&lt;DateTime&lt;Utc&gt;&gt;&gt; {</code> | Khai báo hàm `cooldown`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Option<DateTime<Utc>>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(sqlx::query_scalar(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Tạo truy vấn trả về một cột mỗi hàng. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT MAX(retry_at) FROM sync_run_issues</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND code='RATE_LIMITED' AND retry_at &gt; now()",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1` lúc thực thi. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?)</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 117 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 118 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 119 | <code>pub(super) async fn require_run(db: &amp;PgPool, account: Uuid, id: Uuid) -&gt; ApiResult&lt;Run&gt; {</code> | Khai báo hàm `require_run`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Run>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query("SELECT * FROM sync_runs WHERE account_id=$1 AND id=$2")</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::not_found("Không tìm thấy lượt đồng bộ."))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;hydrate(&amp;row)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 127 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 128 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 129 | <code>pub(super) async fn latest(db: &amp;PgPool, account: Uuid) -&gt; ApiResult&lt;Option&lt;Run&gt;&gt; {</code> | Khai báo hàm `latest`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Option<Run>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query(</code> | `let` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT * FROM sync_runs WHERE account_id=$1 ORDER BY created_at DESC, id DESC LIMIT 1",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1` lúc thực thi. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let Some(row) = row else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(None);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut run = hydrate(&amp;row)?;</code> | `let mut` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run.issues = issues(db, account, run.id, Page::preview(), None, None)</code> | Cập nhật `run.issues` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.data;</code> | Gọi phương thức `data;` trên giá trị của dòng trước trong chuỗi xử lý. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run.issue_count = run.issue_count.max(run.issues.len());</code> | Cập nhật `run.issue_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Some(run))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 145 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 146 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 147 | <code>#[derive(Clone, Copy)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy` cho kiểu kế tiếp. |
| 148 | <code>pub(super) struct Page {</code> | Khai báo `struct` `Page` để nhóm các trường hoặc phần tử thành một kiểu. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub page: i64,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `i64`, số nguyên có dấu 64 bit. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub page_size: i64,</code> | Trường hoặc tham số `page_size` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 151 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 152 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 153 | <code>impl Page {</code> | Bắt đầu khối impl cho `Page`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn preview() -&gt; Self {</code> | Khai báo hàm `preview`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page: 1,</code> | Gán `page` (trang hiện tại của kết quả) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page_size: ISSUE_PREVIEW,</code> | Trường hoặc tham số `page_size` có kiểu `ISSUE_PREVIEW`. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 160 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn offset(self) -&gt; i64 {</code> | Khai báo hàm `offset`. Phần sau -> là kiểu kết quả `i64`, số nguyên có dấu 64 bit. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(self.page - 1).saturating_mul(self.page_size)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 164 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 165 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 166 | <code>#[derive(Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize` cho kiểu kế tiếp. |
| 167 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 168 | <code>pub(super) struct Paged&lt;T&gt; {</code> | Khai báo `struct` `Paged` để nhóm các trường hoặc phần tử thành một kiểu. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub data: Vec&lt;T&gt;,</code> | Trường hoặc tham số `data` (payload nghiệp vụ đang được xử lý) có kiểu `Vec<T>` là danh sách có thể tăng độ dài. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub total: i64,</code> | Trường hoặc tham số `total` (tổng số bản ghi thỏa điều kiện) có kiểu `i64`, số nguyên có dấu 64 bit. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub page: i64,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `i64`, số nguyên có dấu 64 bit. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub page_size: i64,</code> | Trường hoặc tham số `page_size` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 173 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 174 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 175 | <code>#[derive(Default)]</code> | Thuộc tính derive sinh phần cài các trait `Default` cho kiểu kế tiếp. |
| 176 | <code>pub(super) struct RunFilters {</code> | Khai báo `struct` `RunFilters` để nhóm các trường hoặc phần tử thành một kiểu. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub retry_of_run_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `retry_of_run_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub status: Option&lt;RunStatus&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<RunStatus>` cho phép có dữ liệu hoặc None. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub source: Option&lt;Source&gt;,</code> | Trường hoặc tham số `source` có kiểu `Option<Source>` cho phép có dữ liệu hoặc None. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub job: Option&lt;Job&gt;,</code> | Trường hoặc tham số `job` (nhóm việc trong một lượt đồng bộ) có kiểu `Option<Job>` cho phép có dữ liệu hoặc None. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub from: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `from` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub to: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `to` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 183 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 184 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 185 | <code>fn run_query&lt;'a&gt;(</code> | Khai báo hàm `run_query`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;select: &amp;'static str,</code> | Trường hoặc tham số `select` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;filters: &amp;RunFilters,</code> | Trường hoặc tham số `filters` có kiểu `&RunFilters` là tham chiếu mượn để đọc. |
| 189 | <code>) -&gt; QueryBuilder&lt;'a, Postgres&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut query = QueryBuilder::new(select);</code> | `let mut` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" FROM sync_runs WHERE account_id=")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(account);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(parent) = filters.retry_of_run_id {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND retry_of_run_id=").push_bind(parent);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(status) = filters.status {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND status=").push_bind(status.name());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(source) = filters.source {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND source=").push_bind(source.name());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(job) = filters.job {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND jobs @&gt; ").push_bind(json!([job.name()]));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(from) = filters.from {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND created_at &gt;= ").push_bind(from);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(to) = filters.to {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND created_at &lt;= ").push_bind(to);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 213 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 214 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 215 | <code>pub(super) async fn list_runs(</code> | Khai báo hàm `list_runs`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;page: Page,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `Page`. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;filters: RunFilters,</code> | Trường hoặc tham số `filters` có kiểu `RunFilters`. |
| 220 | <code>) -&gt; ApiResult&lt;Paged&lt;Run&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = db.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = run_query("SELECT *", account, &amp;filters)</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" ORDER BY created_at DESC, id DESC LIMIT ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.page_size)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" OFFSET ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.offset())</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build()</code> | Gọi phương thức `build` trên giá trị của dòng trước trong chuỗi xử lý. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;mut *tx)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let total = run_query("SELECT count(*)", account, &amp;filters)</code> | `let` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build_query_scalar()</code> | Gọi phương thức `build_query_scalar` trên giá trị của dòng trước trong chuỗi xử lý. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *tx)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Paged {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data: rows.iter().map(hydrate).collect::&lt;ApiResult&lt;_&gt;&gt;()?,</code> | Gán `data` (payload nghiệp vụ đang được xử lý) từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;total,</code> | Dùng `total` (tổng số bản ghi thỏa điều kiện) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page: page.page,</code> | Gán `page` (trang hiện tại của kết quả) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page_size: page.page_size,</code> | Gán `page_size` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 241 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 242 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 243 | <code>fn issue_query&lt;'a&gt;(</code> | Khai báo hàm `issue_query`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;select: &amp;'static str,</code> | Trường hoặc tham số `select` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run_id: Uuid,</code> | Trường hoặc tham số `run_id` (UUID của lượt sync) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;step: Option&lt;StepId&gt;,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `Option<StepId>` cho phép có dữ liệu hoặc None. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;IssueStatus&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<IssueStatus>` cho phép có dữ liệu hoặc None. |
| 249 | <code>) -&gt; QueryBuilder&lt;'a, Postgres&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut query = QueryBuilder::new(select);</code> | `let mut` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" FROM sync_run_issues WHERE account_id=")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(account)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND run_id=")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(run_id);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(step) = step {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND step_id=").push_bind(step.name());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(status) = status {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND status=").push_bind(status.name());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 263 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 264 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 265 | <code>pub(super) async fn issues(</code> | Khai báo hàm `issues`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run_id: Uuid,</code> | Trường hoặc tham số `run_id` (UUID của lượt sync) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;page: Page,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `Page`. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;step: Option&lt;StepId&gt;,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `Option<StepId>` cho phép có dữ liệu hoặc None. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;IssueStatus&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<IssueStatus>` cho phép có dữ liệu hoặc None. |
| 272 | <code>) -&gt; ApiResult&lt;Paged&lt;Issue&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = db.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = issue_query("SELECT *", account, run_id, step, status)</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" ORDER BY last_occurred_at DESC, id DESC LIMIT ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.page_size)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" OFFSET ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(page.offset())</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build()</code> | Gọi phương thức `build` trên giá trị của dòng trước trong chuỗi xử lý. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(&amp;mut *tx)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let total = issue_query("SELECT count(*)", account, run_id, step, status)</code> | `let` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.build_query_scalar()</code> | Gọi phương thức `build_query_scalar` trên giá trị của dòng trước trong chuỗi xử lý. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *tx)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Paged {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data: rows.iter().map(read_issue).collect::&lt;ApiResult&lt;_&gt;&gt;()?,</code> | Gán `data` (payload nghiệp vụ đang được xử lý) từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;total,</code> | Dùng `total` (tổng số bản ghi thỏa điều kiện) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page: page.page,</code> | Gán `page` (trang hiện tại của kết quả) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page_size: page.page_size,</code> | Gán `page_size` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 293 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 294 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 295 | <code>pub(super) async fn retry_targets(</code> | Khai báo hàm `retry_targets`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run_id: Uuid,</code> | Trường hoặc tham số `run_id` (UUID của lượt sync) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 299 | <code>) -&gt; ApiResult&lt;Vec&lt;RetryTarget&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut targets = Vec::new();</code> | `let mut` gắn tên `targets` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut after: Option&lt;Uuid&gt; = None;</code> | `let mut` gắn tên `after` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// The UI's issue preview does not limit the server-generated retry worklist.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let rows = sqlx::query(</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT id, step_id, operation, target, code FROM sync_run_issues</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND run_id=$2 AND status IN ('failed', 'blocked')</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND ($3::uuid IS NULL OR id&gt;$3)</code> | Bổ sung điều kiện SQL phải đồng thời đúng. Ứng dụng bind `$3`, `$3` lúc thực thi. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY id LIMIT 500",</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(run_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(after)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for row in &amp;rows {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(step_id) = StepId::parse(row.try_get("step_id")?) else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;continue;</code> | Bỏ phần còn lại của lượt này và chuyển sang lượt kế tiếp. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(target) = serde_json::from_value::&lt;Target&gt;(row.try_get("target")?) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;targets.push(RetryTarget {</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step_id,</code> | Dùng `step_id` (tên định danh bước để ghi trạng thái và lỗi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: row.try_get("operation")?,</code> | Gán `operation` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: target.sanitized(),</code> | Gán `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;code: row.try_get("code")?,</code> | Gán `code` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if rows.len() &lt; 500 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;break;</code> | Thoát khỏi vòng lặp hiện tại. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;after = Some(rows.last().expect("full retry-target page").try_get("id")?);</code> | Cập nhật `after` bằng toán tử `=` từ kết quả biểu thức bên phải. Lấy giá trị và panic với thông điệp nếu giả định sai. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(targets)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 334 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 335 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 336 | <code>fn hydrate(row: &amp;PgRow) -&gt; ApiResult&lt;Run&gt; {</code> | Khai báo hàm `hydrate`. Phần sau -> là kiểu kết quả `ApiResult<Run>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let source = Source::parse(row.try_get("source")?)</code> | `let` gắn tên `source` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::internal("Nguồn lượt đồng bộ không hợp lệ."))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = RunStatus::parse(row.try_get("status")?)</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::internal("Trạng thái lượt đồng bộ không hợp lệ."))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let jobs_value: Value = row.try_get("jobs")?;</code> | `let` gắn tên `jobs_value` với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let jobs: Vec&lt;_&gt; = jobs_value</code> | `let` gắn tên `jobs` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_array()</code> | Kiểm JSON là mảng và mượn danh sách phần tử. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;item&#124; item.as_str().and_then(Job::parse))</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let raw_scope: Value = row.try_get("scope")?;</code> | `let` gắn tên `raw_scope` với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let scope = raw_scope</code> | `let` gắn tên `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) với kết quả biểu thức bên phải. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get("mode")</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;_&#124; serde_json::from_value::&lt;Scope&gt;(raw_scope.clone()).ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(Scope {</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;mode: Mode::Selected,</code> | Trường hoặc tham số `mode` có kiểu `Mode::Selected`. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..Scope::default()</code> | Gọi phương thức `.Scope::default` trên giá trị của dòng trước trong chuỗi xử lý. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let details: Value = row.try_get("details")?;</code> | `let` gắn tên `details` với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut steps = build_plan(&amp;jobs);</code> | `let mut` gắn tên `steps` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(stored) = details["steps"].as_array() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Kiểm JSON là mảng và mượn danh sách phần tử. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for step in &amp;mut steps {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(value) = stored.iter().find(&#124;item&#124; item["id"] == step.id.name()) else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;continue;</code> | Bỏ phần còn lại của lượt này và chuyển sang lượt kế tiếp. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Ok(mut restored) = serde_json::from_value::&lt;Step&gt;(value.clone()) else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;continue;</code> | Bỏ phần còn lại của lượt này và chuyển sang lượt kế tiếp. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let counters = [</code> | `let` gắn tên `counters` với kết quả biểu thức bên phải. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;restored.processed,</code> | Dùng `restored.processed` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;restored.saved,</code> | Dùng `restored.saved` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;restored.failed,</code> | Dùng `restored.failed` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;restored.skipped,</code> | Dùng `restored.skipped` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if counters.iter().any(&#124;count&#124; *count &lt; 0) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;continue;</code> | Bỏ phần còn lại của lượt này và chuyển sang lượt kế tiếp. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if step.id == StepId::Members &amp;&amp; restored.state == StepState::Completed {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;restored.total = restored.total.map(&#124;total&#124; total.max(restored.processed));</code> | Cập nhật `restored.total` bằng toán tử `=` từ kết quả biểu thức bên phải. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*step = restored;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut run = Run {</code> | `let mut` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: row.try_get("id")?,</code> | Gán `id` (khóa định danh duy nhất của bản ghi) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source,</code> | Dùng `source` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs,</code> | Dùng `jobs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scope,</code> | Dùng `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;month: row.try_get("month")?,</code> | Gán `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;steps,</code> | Dùng `steps` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress_percent: details["progressPercent"]</code> | Gán `progress_percent` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_i64()</code> | Chỉ đọc JSON ở dạng số nguyên biểu diễn được bằng i64. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(0)</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.clamp(0, 100) as i32,</code> | Gọi phương thức `clamp` trên giá trị của dòng trước trong chuỗi xử lý. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;revision: row.try_get("revision")?,</code> | Gán `revision` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;created_at: row.try_get("created_at")?,</code> | Gán `created_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;started_at: row.try_get("started_at")?,</code> | Gán `started_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;finished_at: row.try_get("finished_at")?,</code> | Gán `finished_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_of_run_id: row.try_get("retry_of_run_id")?,</code> | Gán `retry_of_run_id` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;processed: 0,</code> | Gán `processed` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;saved: 0,</code> | Gán `saved` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failed: 0,</code> | Gán `failed` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;skipped: 0,</code> | Gán `skipped` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issue_count: details["issueCount"].as_u64().unwrap_or(0) as usize,</code> | Gán `issue_count` từ biểu thức bên phải trong struct hoặc tham số có tên. Chỉ đọc JSON ở dạng số nguyên không dấu 64 bit. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues: Vec::new(),</code> | Trường hoặc tham số `issues` có kiểu `Vec::new()`. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_plan: None,</code> | Trường hoặc tham số `retry_plan` có kiểu `None`. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run.recount();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(run)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 408 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 409 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 410 | <code>fn read_issue(row: &amp;PgRow) -&gt; ApiResult&lt;Issue&gt; {</code> | Khai báo hàm `read_issue`. Phần sau -> là kiểu kết quả `ApiResult<Issue>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let step_id = StepId::parse(row.try_get("step_id")?)</code> | `let` gắn tên `step_id` (tên định danh bước để ghi trạng thái và lỗi) với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::internal("Bước đồng bộ không hợp lệ."))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = IssueStatus::parse(row.try_get("status")?)</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::internal("Trạng thái lỗi đồng bộ không hợp lệ."))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let target: Value = row.try_get("target")?;</code> | `let` gắn tên `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let target = serde_json::from_value::&lt;Target&gt;(target)</code> | `let` gắn tên `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) với kết quả biểu thức bên phải. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Target::sanitized)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;_&#124; Target::step(step_id));</code> | Cặp dấu thẳng bao đối số của closure. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Issue {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: row.try_get("id")?,</code> | Gán `id` (khóa định danh duy nhất của bản ghi) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run_id: row.try_get("run_id")?,</code> | Gán `run_id` (UUID của lượt sync) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step_id,</code> | Dùng `step_id` (tên định danh bước để ghi trạng thái và lỗi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: row.try_get("operation")?,</code> | Gán `operation` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;code: row.try_get("code")?,</code> | Gán `code` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message: row.try_get("message")?,</code> | Gán `message` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http_status: row.try_get("http_status")?,</code> | Gán `http_status` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt: row.try_get("attempt")?,</code> | Gán `attempt` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;max_attempts: row.try_get("max_attempts")?,</code> | Gán `max_attempts` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable: row.try_get("retryable")?,</code> | Gán `retryable` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_at: row.try_get("retry_at")?,</code> | Gán `retry_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_occurred_at: row.try_get("first_occurred_at")?,</code> | Gán `first_occurred_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_occurred_at: row.try_get("last_occurred_at")?,</code> | Gán `last_occurred_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resolved_at: row.try_get("resolved_at")?,</code> | Gán `resolved_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 437 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 438 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 439 | <code>#[derive(Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize` cho kiểu kế tiếp. |
| 440 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 441 | <code>pub(super) struct LegacyStatus {</code> | Khai báo `struct` `LegacyStatus` để nhóm các trường hoặc phần tử thành một kiểu. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: String,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;progress: String,</code> | Trường hoặc tham số `progress` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;progress_percent: i32,</code> | Trường hoặc tham số `progress_percent` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "super::model::serialize_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;updated_at: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `updated_at` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;skip_serializing_if = "Option::is_none",</code> | Cập nhật `skip_serializing_if` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serialize_with = "super::model::serialize_optional_at"</code> | Cập nhật `serialize_with` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;last_synced_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `last_synced_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error: Option&lt;String&gt;,</code> | Trường hoặc tham số `error` (lỗi cần chuyển thành mã hoặc ghi log) có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 454 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 455 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 456 | <code>pub(super) async fn legacy_status(</code> | Khai báo hàm `legacy_status`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 459 | <code>) -&gt; ApiResult&lt;BTreeMap&lt;&amp;'static str, LegacyStatus&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let now = Utc::now();</code> | `let` gắn tên `now` với kết quả biểu thức bên phải. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut jobs = BTreeMap::from_iter(ALL_JOBS.map(&#124;job&#124; {</code> | `let mut` gắn tên `jobs` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;job.legacy(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LegacyStatus {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state: "idle".into(),</code> | Gán `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress: String::new(),</code> | Trường hoặc tham số `progress` có kiểu `String::new()`. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress_percent: 0,</code> | Gán `progress_percent` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;updated_at: now,</code> | Gán `updated_at` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_synced_at: None,</code> | Trường hoặc tham số `last_synced_at` có kiểu `None`. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error: None,</code> | Trường hoặc tham số `error` (lỗi cần chuyển thành mã hoặc ghi log) có kiểu `None`. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = sqlx::query("SELECT * FROM sync_job_states WHERE account_id=$1")</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for row in rows {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let name: &amp;str = row.try_get("job")?;</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. Kiểu được khai báo là `&str` là tham chiếu mượn để đọc. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(status) = jobs.get_mut(name) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 481 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*status = LegacyStatus {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 482 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state: row.try_get("state")?,</code> | Gán `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress: row.try_get("progress")?,</code> | Gán `progress` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 484 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress_percent: row.try_get("progress_percent")?,</code> | Gán `progress_percent` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 485 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;updated_at: row.try_get("updated_at")?,</code> | Gán `updated_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 486 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_synced_at: row.try_get("last_synced_at")?,</code> | Gán `last_synced_at` từ biểu thức bên phải trong struct hoặc tham số có tên. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error: row</code> | Gán `error` (lỗi cần chuyển thành mã hoặc ghi log) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 488 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.try_get::&lt;Option&lt;String&gt;, _&gt;("error")?</code> | Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 489 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;error&#124; !error.is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;error&#124; safe_message(&amp;error)),</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(jobs)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 495 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 496 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 497 | <code>pub(super) async fn write_legacy(</code> | Khai báo hàm `write_legacy`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&PgPool` là tham chiếu mượn để đọc. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;job: Job,</code> | Trường hoặc tham số `job` (nhóm việc trong một lượt đồng bộ) có kiểu `Job`. |
| 501 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: &amp;str,</code> | Trường hoặc tham số `status` có kiểu `&str` là tham chiếu mượn để đọc. |
| 502 | <code>&nbsp;&nbsp;&nbsp;&nbsp;progress: &amp;str,</code> | Trường hoặc tham số `progress` có kiểu `&str` là tham chiếu mượn để đọc. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;percent: i32,</code> | Trường hoặc tham số `percent` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 504 | <code>) -&gt; Result&lt;(), sqlx::Error&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let completed = status == "completed";</code> | `let` gắn tên `completed` với kết quả biểu thức bên phải. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sync_job_states (account_id,job,state,progress,progress_percent,updated_at,last_synced_at)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,$5,now(),CASE WHEN $6 THEN now() ELSE NULL END)</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6` lúc thực thi. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ON CONFLICT (account_id,job)</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DO UPDATE SET state=EXCLUDED.state, progress=EXCLUDED.progress,</code> | Cập nhật hàng đã có thay vì tạo hàng trùng khóa. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress_percent=EXCLUDED.progress_percent, updated_at=EXCLUDED.updated_at,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_synced_at=COALESCE(EXCLUDED.last_synced_at,sync_job_states.last_synced_at),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error=NULL",</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(job.legacy())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(status)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(progress)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(if completed { 100 } else { percent })</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(completed)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 524 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 525 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 526 | <code>pub(super) async fn recover(db: &amp;PgPool) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `recover`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Startup recovery assumes the same single API instance as sync admission.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stale = sqlx::query("SELECT * FROM sync_runs WHERE status IN ('queued','running')")</code> | `let` gắn tên `stale` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 529 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for row in stale {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 532 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let account: Uuid = row.try_get("account_id")?;</code> | `let` gắn tên `account` (tài khoản của phiên đã xác thực) với kết quả biểu thức bên phải. Kiểu được khai báo là `Uuid`, UUID có kiểu rõ ràng. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 533 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut run = hydrate(&amp;row)?;</code> | `let mut` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 534 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let interrupted = "Lượt đồng bộ bị gián đoạn khi API khởi động lại.";</code> | `let` gắn tên `interrupted` với kết quả biểu thức bên phải. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let finished = Utc::now();</code> | `let` gắn tên `finished` với kết quả biểu thức bên phải. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut jobs = Vec::new();</code> | `let mut` gắn tên `jobs` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for step in &amp;mut run.steps {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !step.state.terminal() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 539 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.state = if step.state == StepState::Running {</code> | Cập nhật `step.state` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 540 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StepState::Failed</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StepState::Skipped</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.progress = interrupted.into();</code> | Cập nhật `step.progress` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.finished_at = Some(finished);</code> | Cập nhật `step.finished_at` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs.push(step.id.job().legacy());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.status = RunStatus::Interrupted;</code> | Cập nhật `run.status` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.finished_at = Some(finished);</code> | Cập nhật `run.finished_at` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.progress_percent = 100;</code> | Cập nhật `run.progress_percent` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut tx = db.begin().await?;</code> | `let mut` gắn tên `tx` (giao dịch PostgreSQL hiện tại) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let updated = sqlx::query(</code> | `let` gắn tên `updated` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE sync_runs</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. |
| 555 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SET status='interrupted', revision=revision+1, finished_at=$3, details=$4</code> | Chọn giá trị cột hoặc cấu hình phiên theo statement. Ứng dụng bind `$3`, `$4` lúc thực thi. |
| 556 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND id=$2 AND revision=$5 AND status IN ('queued','running')",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$5` lúc thực thi. |
| 557 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(finished)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(details(&amp;run))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(run.revision)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if updated.rows_affected() == 1 &amp;&amp; !jobs.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy số hàng mà statement vừa sửa hoặc tạo. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPDATE sync_job_states SET state='failed', progress=$3, updated_at=$4</code> | Cập nhật các hàng được chọn bởi phần WHERE của statement. Ứng dụng bind `$3`, `$4` lúc thực thi. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND job=ANY($2) AND state='running'",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;jobs)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 572 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(interrupted)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(finished)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 574 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *tx)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 576 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 577 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tx.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 579 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 580 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
