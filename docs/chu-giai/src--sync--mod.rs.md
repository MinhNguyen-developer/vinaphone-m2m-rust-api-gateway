# Chú giải src/sync/mod.rs

Định nghĩa endpoint đồng bộ, phân trang run và phát trạng thái SSE có giới hạn theo tài khoản.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/sync/mod.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>mod coordinator;</code> | Khai báo module `coordinator`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 2 | <code>mod model;</code> | Khai báo module `model`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 3 | <code>mod store;</code> | Khai báo module `store`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 4 | <code>mod worker;</code> | Khai báo module `worker`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 5 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 6 | <code>pub use coordinator::Runtime;</code> | Đưa tên vào scope từ `coordinator`, module hoặc crate chỉ rõ trong đường dẫn. |
| 7 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 8 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::Account,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query::Params,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 13 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 14 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body::HttpBody,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{Path, Request, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{HeaderMap, StatusCode, header},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::sse::{Event, Sse},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::{get, post},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 21 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 22 | <code>use chrono::Utc;</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 23 | <code>use coordinator::{NoticeKind, Origin, Started};</code> | Đưa tên vào scope từ `coordinator`, module hoặc crate chỉ rõ trong đường dẫn. |
| 24 | <code>use futures_util::Stream;</code> | Đưa tên vào scope từ `futures_util`, module hoặc crate chỉ rõ trong đường dẫn. |
| 25 | <code>use model::{</code> | Đưa tên vào scope từ `model`, module hoặc crate chỉ rõ trong đường dẫn. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus, Job, Mode, RetryPlan, RetryTarget, Run, RunStatus, Source, StartInput, StepId,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;current_month, digits, filter_date, make_retry_plan,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 28 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 29 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 30 | <code>use std::{collections::HashSet, convert::Infallible, time::Duration};</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 31 | <code>use store::{Page, RunFilters};</code> | Đưa tên vào scope từ `store`, module hoặc crate chỉ rõ trong đường dẫn. |
| 32 | <code>use subtle::ConstantTimeEq;</code> | Đưa tên vào scope từ `subtle`, module hoặc crate chỉ rõ trong đường dẫn. |
| 33 | <code>use tokio::{</code> | Đưa tên vào scope từ `tokio`, runtime I/O và các primitive chạy bất đồng bộ. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::broadcast,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time::{Instant, MissedTickBehavior, interval_at},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 36 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 37 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 38 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 39 | <code>pub fn routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký nhóm đường dẫn và method lên router. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/status", get(status))</code> | Gắn HTTP `GET` tại `/sync/status` với handler `status`. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/events", get(legacy_events))</code> | Gắn HTTP `GET` tại `/sync/events` với handler `legacy_events`. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/sims", post(trigger_sims))</code> | Gắn HTTP `POST` tại `/sync/sims` với handler `trigger_sims`. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/rating-plans", post(trigger_rating_plans))</code> | Gắn HTTP `POST` tại `/sync/rating-plans` với handler `trigger_rating_plans`. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/group-sims", post(trigger_group_sims))</code> | Gắn HTTP `POST` tại `/sync/group-sims` với handler `trigger_group_sims`. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/monthly-usage", post(trigger_monthly_usage))</code> | Gắn HTTP `POST` tại `/sync/monthly-usage` với handler `trigger_monthly_usage`. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/runs", get(list_runs).post(start_run))</code> | Gắn HTTP `GET` tại `/sync/runs` với handler `list_runs`. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/runs/events", get(run_events))</code> | Gắn HTTP `GET` tại `/sync/runs/events` với handler `run_events`. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/runs/{run_id}", get(run_detail))</code> | Gắn HTTP `GET` tại `/sync/runs/{run_id}` với handler `run_detail`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/runs/{run_id}/issues", get(run_issues))</code> | Gắn HTTP `GET` tại `/sync/runs/{run_id}/issues` với handler `run_issues`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sync/runs/{run_id}/retry", post(retry_run))</code> | Gắn HTTP `POST` tại `/sync/runs/{run_id}/retry` với handler `retry_run`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 52 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 53 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 54 | <code>pub fn public_routes() -&gt; Router&lt;AppState&gt; {</code> | Khai báo hàm `public_routes`. Phần sau -> là kiểu kết quả `Router<AppState>`. Đăng ký các đường dẫn tự xác thực, có thể được gọi trước JWT middleware. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Keep the existing POST endpoint and accept the GET method sent by Vercel Cron.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Router::new().route("/sync/trigger", get(trigger_cron).post(trigger_cron))</code> | Gắn HTTP `GET` tại `/sync/trigger` với handler `trigger_cron`. |
| 57 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 59 | <code>pub async fn recover_interrupted(state: &amp;AppState) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `recover_interrupted`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Dùng thông tin đã lưu để xử lý các lượt đồng bộ bị gián đoạn. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;store::recover(&amp;state.db).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 61 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 62 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 63 | <code>async fn trigger_cron(State(state): State&lt;AppState&gt;, headers: HeaderMap) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `trigger_cron`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let secret = &amp;state.config.cron_secret;</code> | `let` gắn tên `secret` (giá trị cấu hình dùng để xác thực bí mật) với kết quả biểu thức bên phải. Dấu & tạo tham chiếu vào dữ liệu đang tồn tại. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expected = format!("Bearer {secret}");</code> | `let` gắn tên `expected` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let authorized = headers</code> | `let` gắn tên `authorized` với kết quả biểu thức bên phải. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(header::AUTHORIZATION)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;value&#124; bool::from(value.as_bytes().ct_eq(expected.as_bytes())));</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if secret.is_empty() &#124;&#124; !authorized {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::unauthorized("Invalid cron secret"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tokio::spawn(coordinator::dispatch(state));</code> | Đăng ký future chạy nền trên Tokio. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"triggered":true,"timestamp":model::timestamp(Utc::now())}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 77 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 78 | <code>async fn start_run(</code> | Khai báo hàm `start_run`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request: Request,</code> | Trường hoặc tham số `request` có kiểu `Request`. |
| 82 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let input: StartInput = if request.body().size_hint().exact() == Some(0) {</code> | `let` gắn tên `input` với kết quả biểu thức bên phải. Kiểu được khai báo là `StartInput`. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StartInput::default()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;crate::body::read(request, &amp;state).await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (jobs, scope) = input.validate().map_err(ApiError::bad)?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let started = coordinator::admit(&amp;state, account.id, jobs, scope, Origin::Manual).await?;</code> | `let` gắn tên `started` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(accepted(started))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 91 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 92 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 93 | <code>fn accepted(started: Started) -&gt; (StatusCode, Json&lt;Value&gt;) {</code> | Khai báo hàm `accepted`. Phần sau -> là kiểu kết quả `(StatusCode, Json<Value>)`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::ACCEPTED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({"runId":started.run.id, "run":started.run})),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 98 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 99 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 100 | <code>async fn trigger_sims(State(state): State&lt;AppState&gt;, account: Account) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `trigger_sims`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;legacy_trigger(&amp;state, account.id, Job::Sims).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 102 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 103 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 104 | <code>async fn trigger_rating_plans(</code> | Khai báo hàm `trigger_rating_plans`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 107 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;legacy_trigger(&amp;state, account.id, Job::RatingPlans).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 109 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 110 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 111 | <code>async fn trigger_group_sims(</code> | Khai báo hàm `trigger_group_sims`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 114 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;legacy_trigger(&amp;state, account.id, Job::GroupSims).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 116 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 117 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 118 | <code>async fn trigger_monthly_usage(</code> | Khai báo hàm `trigger_monthly_usage`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 121 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;legacy_trigger(&amp;state, account.id, Job::MonthlyUsage).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 123 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 124 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 125 | <code>async fn legacy_trigger(state: &amp;AppState, account: Uuid, job: Job) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `legacy_trigger`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let started = coordinator::admit(</code> | `let` gắn tên `started` với kết quả biểu thức bên phải. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state,</code> | Dùng `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vec![job],</code> | Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Default::default(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Origin::Manual,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!({</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"runId":started.run.id, "triggered":true, "job":job.legacy(), "timestamp":model::timestamp(Utc::now())</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 137 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 138 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 139 | <code>async fn status(State(state): State&lt;AppState&gt;, account: Account) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Khai báo hàm `status`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Json<Value>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;store::legacy_status(&amp;state.db, account.id).await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 143 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 144 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 145 | <code>async fn list_runs(</code> | Khai báo hàm `list_runs`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 149 | <code>) -&gt; ApiResult&lt;Json&lt;store::Paged&lt;Run&gt;&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = page_params(&amp;params)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let filters = RunFilters {</code> | `let` gắn tên `filters` với kết quả biểu thức bên phải. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_of_run_id: optional(&amp;params, "retryOfRunId", parse_uuid)?,</code> | Gán `retry_of_run_id` từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: optional(&amp;params, "status", RunStatus::parse)?,</code> | Gán `status` từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source: optional(&amp;params, "source", Source::parse)?,</code> | Gán `source` từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;job: optional(&amp;params, "job", Job::parse)?,</code> | Gán `job` (nhóm việc trong một lượt đồng bộ) từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;from: optional(&amp;params, "from", &#124;value&#124; filter_date(value, false))?,</code> | Gán `from` từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;to: optional(&amp;params, "to", &#124;value&#124; filter_date(value, true))?,</code> | Gán `to` từ biểu thức bên phải trong struct hoặc tham số có tên. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;store::list_runs(&amp;state.db, account.id, page, filters).await?,</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 162 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 163 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 164 | <code>async fn run_detail(</code> | Khai báo hàm `run_detail`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 168 | <code>) -&gt; ApiResult&lt;Json&lt;Run&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = run_id(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stored = store::require_run(&amp;state.db, account.id, id).await?;</code> | `let` gắn tên `stored` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut run = match state.sync.active(account.id).filter(&#124;run&#124; run.id == id) {</code> | `let mut` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(active) =&gt; active,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut run = stored;</code> | `let mut` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let issues =</code> | `let` gắn tên `issues` với kết quả biểu thức bên phải. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;store::issues(&amp;state.db, account.id, id, Page::preview(), None, None).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.issues = issues.data;</code> | Cập nhật `run.issues` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.issue_count = run.issue_count.max(issues.total as usize);</code> | Cập nhật `run.issue_count` bằng toán tử `=` từ kết quả biểu thức bên phải. Toán tử as chuyển kiểu số tường minh. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run</code> | Dùng `run` (lượt đồng bộ hiện tại và tiến độ đã biết) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let targets = store::retry_targets(&amp;state.db, account.id, id).await?;</code> | `let` gắn tên `targets` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run.retry_plan = Some(retry_plan(&amp;state, account.id, &amp;run, &amp;targets).await?);</code> | Cập nhật `run.retry_plan` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(run.visible(state.config.node_env == "development")))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 185 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 186 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 187 | <code>async fn run_issues(</code> | Khai báo hàm `run_issues`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 192 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = run_id(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = page_params(&amp;params)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let step = optional(&amp;params, "stepId", StepId::parse)?;</code> | `let` gắn tên `step` (bước cụ thể trong kế hoạch sync) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = optional(&amp;params, "status", IssueStatus::parse)?;</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;store::require_run(&amp;state.db, account.id, id).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut result = store::issues(&amp;state.db, account.id, id, page, step, status).await?;</code> | `let mut` gắn tên `result` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let development = state.config.node_env == "development";</code> | `let` gắn tên `development` với kết quả biểu thức bên phải. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;result.data = result</code> | Cập nhật `result.data` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.data</code> | Gọi phương thức `data` trên giá trị của dòng trước trong chuỗi xử lý. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;issue&#124; issue.visible(development))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(json!(result)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 206 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 207 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 208 | <code>async fn retry_run(</code> | Khai báo hàm `retry_run`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 212 | <code>) -&gt; ApiResult&lt;(StatusCode, Json&lt;Value&gt;)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = run_id(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let run = store::require_run(&amp;state.db, account.id, id).await?;</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !run.status.terminal() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict("Lượt này vẫn đang chạy."));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut targets = store::retry_targets(&amp;state.db, account.id, id).await?;</code> | `let mut` gắn tên `targets` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let plan = retry_plan(&amp;state, account.id, &amp;run, &amp;targets).await?;</code> | `let` gắn tên `plan` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !plan.can_retry {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(plan.blocked_reasons.join(" ")));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;targets.retain(&#124;target&#124; target.usable(run.month != plan.month));</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let started = coordinator::admit(</code> | `let` gắn tên `started` với kết quả biểu thức bên phải. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account.id,</code> | Dùng `account.id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.jobs,</code> | Dùng `plan.jobs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.scope,</code> | Dùng `plan.scope` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Origin::Retry {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;previous_run: id,</code> | Gán `previous_run` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;targets,</code> | Dùng `targets` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;replay: plan.replay_steps,</code> | Gán `replay` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(accepted(started))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 237 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 238 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 239 | <code>async fn retry_plan(</code> | Khai báo hàm `retry_plan`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run: &amp;Run,</code> | Trường hoặc tham số `run` (lượt đồng bộ hiện tại và tiến độ đã biết) có kiểu `&Run` là tham chiếu mượn để đọc. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;targets: &amp;[RetryTarget],</code> | Trường hoặc tham số `targets` có kiểu `&[RetryTarget]` là tham chiếu mượn để đọc. |
| 244 | <code>) -&gt; ApiResult&lt;RetryPlan&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut plan = make_retry_plan(run, targets, current_month());</code> | `let mut` gắn tên `plan` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut root = run.clone();</code> | `let mut` gắn tên `root` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut seen = HashSet::new();</code> | `let mut` gắn tên `seen` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;while root.scope.mode == Mode::Retry &amp;&amp; root.scope.identifiers.is_empty() {</code> | Lặp lại khi điều kiện còn đúng hoặc pattern còn khớp. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(previous) = root.retry_of_run_id.filter(&#124;_&#124; seen.insert(root.id)) else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;break;</code> | Thoát khỏi vòng lặp hiện tại. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;root = store::require_run(&amp;state.db, account, previous).await?;</code> | Cập nhật `root` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if (root.scope.mode != Mode::All &amp;&amp; root.scope.identifiers.is_empty())</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; root.scope.identifiers.iter().any(&#124;id&#124; !digits(id, 10, 15))</code> | Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.can_retry = false;</code> | Cập nhật `plan.can_retry` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.blocked_reasons</code> | Dùng `plan.blocked_reasons` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push("Phạm vi gốc không hợp lệ; hãy tạo lượt đồng bộ mới.".into());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(plan);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;plan.scope.identifiers = root.scope.identifiers;</code> | Cập nhật `plan.scope.identifiers` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !plan.replay_steps.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let reason = if root.scope.mode == Mode::All {</code> | `let` gắn tên `reason` với kết quả biểu thức bên phải. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Phạm vi replay: tất cả SIM trong tài khoản.".into()</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Phạm vi replay: {} SIM/định danh đã chọn.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.scope.identifiers.len()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.reasons.push(reason);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let replay_count = run</code> | `let` gắn tên `replay_count` với kết quả biểu thức bên phải. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;step&#124; plan.replay_steps.contains(&amp;step.id))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;step&#124; step.total.unwrap_or(step.processed).max(0) as usize)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Cặp dấu thẳng bao đối số của closure. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.max()</code> | Gọi phương thức `max` trên giá trị của dòng trước trong chuỗi xử lý. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default();</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.target_count = plan.target_count.max(replay_count);</code> | Cập nhật `plan.target_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;plan.scope.target_count = Some(plan.target_count);</code> | Cập nhật `plan.scope.target_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(plan)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 284 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 285 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 286 | <code>fn optional&lt;T&gt;(</code> | Khai báo hàm `optional`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: &amp;Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `&Params` là tham chiếu mượn để đọc. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;key: &amp;str,</code> | Trường hoặc tham số `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) có kiểu `&str` là tham chiếu mượn để đọc. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;parse: impl FnOnce(&amp;str) -&gt; Option&lt;T&gt;,</code> | Gán `parse` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 290 | <code>) -&gt; ApiResult&lt;Option&lt;T&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params</code> | Dùng `params` (tham số đã tách từ query hoặc thiết lập thuật toán) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(key)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;value&#124; parse(value).ok_or_else(&#124;&#124; ApiError::bad(format!("{key} không hợp lệ."))))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Đổi None thành lỗi bằng closure chỉ chạy khi cần. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.transpose()</code> | Đổi vị trí lớp Option và Result để xử lý lỗi mà vẫn giữ khả năng thiếu giá trị. |
| 295 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 296 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 297 | <code>fn parse_uuid(value: &amp;str) -&gt; Option&lt;Uuid&gt; {</code> | Khai báo hàm `parse_uuid`. Phần sau -> là kiểu kết quả `Option<Uuid>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(value.len() == 36)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.then(&#124;&#124; Uuid::parse_str(value).ok())</code> | || mở closure không nhận đối số. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 301 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 302 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 303 | <code>fn run_id(value: &amp;str) -&gt; ApiResult&lt;Uuid&gt; {</code> | Khai báo hàm `run_id`. Phần sau -> là kiểu kết quả `ApiResult<Uuid>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;parse_uuid(value).ok_or_else(&#124;&#124; ApiError::bad("Validation failed (uuid is expected)"))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 305 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 306 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 307 | <code>fn page_params(params: &amp;Params) -&gt; ApiResult&lt;Page&gt; {</code> | Khai báo hàm `page_params`. Phần sau -> là kiểu kết quả `ApiResult<Page>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let number = &#124;value: &amp;str&#124; {</code> | `let` gắn tên `number` với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let value: f64 = value.trim().parse().ok()?;</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. Kiểu được khai báo là `f64`, số thực double precision. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(value.fract() == 0.0 &amp;&amp; (1.0..=9_007_199_254_740_991.0).contains(&amp;value))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.then_some(value as i64)</code> | Toán tử as chuyển kiểu số tường minh. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = optional(params, "page", number)?.unwrap_or(1);</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page_size = optional(params, "pageSize", &#124;value&#124; {</code> | `let` gắn tên `page_size` với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;number(value).filter(&#124;number&#124; *number &lt;= 100)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})?</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Toán tử ? lan truyền lỗi. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(20);</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Page { page, page_size })</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 319 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 320 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 321 | <code>#[derive(Clone, Copy)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy` cho kiểu kế tiếp. |
| 322 | <code>enum Feed {</code> | Khai báo `enum` `Feed` để định nghĩa tập biến thể hữu hạn. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Legacy,</code> | Dùng `Legacy` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Runs,</code> | Dùng `Runs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 325 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 326 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 327 | <code>async fn legacy_events(</code> | Khai báo hàm `legacy_events`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 330 | <code>) -&gt; ApiResult&lt;Sse&lt;impl Stream&lt;Item = Result&lt;Event, Infallible&gt;&gt;&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;events(state, account.id, Feed::Legacy).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 332 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 333 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 334 | <code>async fn run_events(</code> | Khai báo hàm `run_events`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 337 | <code>) -&gt; ApiResult&lt;Sse&lt;impl Stream&lt;Item = Result&lt;Event, Infallible&gt;&gt;&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;events(state, account.id, Feed::Runs).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 339 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 340 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 341 | <code>async fn events(</code> | Khai báo hàm `events`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `AppState`, dữ liệu Axum chia sẻ giữa các request. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;feed: Feed,</code> | Trường hoặc tham số `feed` có kiểu `Feed`. |
| 345 | <code>) -&gt; ApiResult&lt;Sse&lt;impl Stream&lt;Item = Result&lt;Event, Infallible&gt;&gt;&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Subscribe before loading the snapshot so revisions can resolve events during reconnect.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut receiver = state.sync.subscribe();</code> | `let mut` gắn tên `receiver` (đầu nhận thông báo giữa các task) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let first = snapshot(&amp;state, account, feed).await?;</code> | `let` gắn tên `first` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stream = async_stream::stream! {</code> | `let` gắn tên `stream` với kết quả biểu thức bên phải. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield Ok(first);</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let interval = Duration::from_secs(15);</code> | `let` gắn tên `interval` với kết quả biểu thức bên phải. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut heartbeat = interval_at(Instant::now() + interval, interval);</code> | `let mut` gắn tên `heartbeat` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;heartbeat.set_missed_tick_behavior(MissedTickBehavior::Skip);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tokio::select! {</code> | Chờ nhiều nhánh async và xử lý nhánh hoàn tất trước. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ = heartbeat.tick() =&gt; yield Ok(Event::default().event("ping").data("keepalive")),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Đặt tên event để client SSE biết cách xử lý. Gắn dữ liệu vào payload của event SSE. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notice = receiver.recv() =&gt; match notice {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(notice) if notice.account == account =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match (feed, notice.kind) {</code> | Phân nhánh theo pattern của giá trị. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Feed::Runs, NoticeKind::Run(payload)) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield Ok(Event::default().event("sync-run").data(payload.as_ref()));</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. Đặt tên event để client SSE biết cách xử lý. Gắn dữ liệu vào payload của event SSE. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Feed::Runs, NoticeKind::Issue(payload)) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield Ok(Event::default().event("sync-issue").data(payload.as_ref()));</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. Đặt tên event để client SSE biết cách xử lý. Gắn dữ liệu vào payload của event SSE. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Feed::Legacy, NoticeKind::Legacy) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(event) = snapshot(&amp;state, account, feed).await {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield Ok(event);</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; {}</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(_) =&gt; {}</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(broadcast::error::RecvError::Lagged(_)) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(event) = snapshot(&amp;state, account, feed).await {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;yield Ok(event);</code> | Đưa một mục tới consumer của stream rồi tạm dừng để chờ mục kế tiếp. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(broadcast::error::RecvError::Closed) =&gt; break,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Sse::new(stream))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 386 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 387 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 388 | <code>async fn snapshot(state: &amp;AppState, account: Uuid, feed: Feed) -&gt; ApiResult&lt;Event&gt; {</code> | Khai báo hàm `snapshot`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Event>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match feed {</code> | Phân nhánh theo pattern của giá trị. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Feed::Legacy =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status = store::legacy_status(&amp;state.db, account).await?;</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Event::default()</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.event("sync-status")</code> | Đặt tên event để client SSE biết cách xử lý. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.data(json!(status).to_string()))</code> | Gắn dữ liệu vào payload của event SSE. Tạo String từ dạng hiển thị của giá trị. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Feed::Runs =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let run = match state.sync.active(account) {</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(run) =&gt; Some(run),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; store::latest(&amp;state.db, account).await?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let visible = run.map(&#124;run&#124; run.visible(state.config.node_env == "development"));</code> | `let` gắn tên `visible` với kết quả biểu thức bên phải. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let payload = coordinator::run_event(visible);</code> | `let` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Event::default().event("sync-run").data(payload.as_ref()))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Đặt tên event để client SSE biết cách xử lý. Gắn dữ liệu vào payload của event SSE. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 406 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
