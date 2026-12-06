# Chú giải src/sync/coordinator.rs

Nhận yêu cầu sync, điều phối tác vụ theo tenant, tính tiến độ và retry có giới hạn.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/sync/coordinator.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use super::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;model::{</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Issue, IssueStatus, Job, RetryTarget, Run, RunStatus, Scope, Source, StepId, StepState,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Target, current_month, safe_message, truncate,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;store, worker,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 8 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState, auth,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 11 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 12 | <code>use axum::http::StatusCode;</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 13 | <code>use chrono::{DateTime, Duration as ChronoDuration, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 14 | <code>use serde_json::json;</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 15 | <code>use sha2::{Digest, Sha256};</code> | Đưa tên vào scope từ `sha2`, module hoặc crate chỉ rõ trong đường dẫn. |
| 16 | <code>use std::{</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;collections::{HashMap, HashSet},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;future::Future,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::{</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Arc, Mutex,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;atomic::{AtomicBool, Ordering},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time::{Duration, Instant},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 24 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 25 | <code>use tokio::{</code> | Đưa tên vào scope từ `tokio`, runtime I/O và các primitive chạy bất đồng bộ. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::{Mutex as AsyncMutex, broadcast},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;task::JoinHandle,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time::sleep,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 29 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 30 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 31 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 32 | <code>const MAX_ATTEMPTS: i32 = 3;</code> | Khai báo `const` `MAX_ATTEMPTS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 33 | <code>const MAX_RETRY_WAIT: Duration = Duration::from_secs(60);</code> | Khai báo `const` `MAX_RETRY_WAIT` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 34 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 35 | <code>#[derive(Clone)]</code> | Thuộc tính derive sinh phần cài các trait `Clone` cho kiểu kế tiếp. |
| 36 | <code>pub struct Runtime(Arc&lt;RuntimeInner&gt;);</code> | Khai báo `struct` `Runtime` để nhóm các trường hoặc phần tử thành một kiểu. |
| 37 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 38 | <code>struct RuntimeInner {</code> | Khai báo `struct` `RuntimeInner` để nhóm các trường hoặc phần tử thành một kiểu. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;data: Mutex&lt;RuntimeData&gt;,</code> | Trường hoặc tham số `data` (payload nghiệp vụ đang được xử lý) có kiểu `Mutex<RuntimeData>`. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;updates: broadcast::Sender&lt;Notice&gt;,</code> | Gán `updates` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 41 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 42 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 43 | <code>#[derive(Default)]</code> | Thuộc tính derive sinh phần cài các trait `Default` cho kiểu kế tiếp. |
| 44 | <code>struct RuntimeData {</code> | Khai báo `struct` `RuntimeData` để nhóm các trường hoặc phần tử thành một kiểu. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;locks: HashSet&lt;Uuid&gt;,</code> | Trường hoặc tham số `locks` có kiểu `HashSet<Uuid>`. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;active: HashMap&lt;Uuid, Run&gt;,</code> | Trường hoặc tham số `active` có kiểu `HashMap<Uuid, Run>`. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;cooldowns: HashMap&lt;Uuid, DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `cooldowns` có kiểu `HashMap<Uuid, DateTime<Utc>>`. |
| 48 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 49 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 50 | <code>#[derive(Clone)]</code> | Thuộc tính derive sinh phần cài các trait `Clone` cho kiểu kế tiếp. |
| 51 | <code>pub(super) struct Notice {</code> | Khai báo `struct` `Notice` để nhóm các trường hoặc phần tử thành một kiểu. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub kind: NoticeKind,</code> | Trường hoặc tham số `kind` có kiểu `NoticeKind`. |
| 54 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 55 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 56 | <code>#[derive(Clone)]</code> | Thuộc tính derive sinh phần cài các trait `Clone` cho kiểu kế tiếp. |
| 57 | <code>pub(super) enum NoticeKind {</code> | Khai báo `enum` `NoticeKind` để định nghĩa tập biến thể hữu hạn. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Run(Arc&lt;str&gt;),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Issue(Arc&lt;str&gt;),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Legacy,</code> | Dùng `Legacy` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 61 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 62 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 63 | <code>impl Default for Runtime {</code> | Bắt đầu khối impl cho `Default for Runtime`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn default() -&gt; Self {</code> | Khai báo hàm `default`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (updates, _) = broadcast::channel(128);</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self(Arc::new(RuntimeInner {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data: Mutex::new(RuntimeData::default()),</code> | Trường hoặc tham số `data` (payload nghiệp vụ đang được xử lý) có kiểu `Mutex::new(RuntimeData::default())`. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;updates,</code> | Dùng `updates` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 73 | <code>impl Runtime {</code> | Bắt đầu khối impl cho `Runtime`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn subscribe(&amp;self) -&gt; broadcast::Receiver&lt;Notice&gt; {</code> | Khai báo hàm `subscribe`. Phần sau -> là kiểu kết quả `broadcast::Receiver<Notice>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.0.updates.subscribe()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 77 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn active(&amp;self, account: Uuid) -&gt; Option&lt;Run&gt; {</code> | Khai báo hàm `active`. Phần sau -> là kiểu kết quả `Option<Run>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.0.data.lock().unwrap().active.get(&amp;account).cloned()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 81 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn claim(&amp;self, account: Uuid) -&gt; ApiResult&lt;Lease&gt; {</code> | Khai báo hàm `claim`. Phần sau -> là kiểu kết quả `ApiResult<Lease>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !self.0.data.lock().unwrap().locks.insert(account) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict("Tài khoản đang có một lượt đồng bộ."));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Lease {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;runtime: self.clone(),</code> | Gán `runtime` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 91 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn cooldown(&amp;self, account: Uuid) -&gt; Option&lt;DateTime&lt;Utc&gt;&gt; {</code> | Khai báo hàm `cooldown`. Phần sau -> là kiểu kết quả `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut data = self.0.data.lock().unwrap();</code> | `let mut` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let cooldown = data.cooldowns.get(&amp;account).copied();</code> | `let` gắn tên `cooldown` với kết quả biểu thức bên phải. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if cooldown.is_some_and(&#124;until&#124; until &lt;= Utc::now()) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data.cooldowns.remove(&amp;account);</code> | Bỏ mục khỏi collection và có thể nhận lại giá trị cũ. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cooldown</code> | Dùng `cooldown` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 101 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn extend_cooldown(&amp;self, account: Uuid, until: DateTime&lt;Utc&gt;) {</code> | Khai báo hàm `extend_cooldown`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut data = self.0.data.lock().unwrap();</code> | `let mut` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data.cooldowns</code> | Dùng `data.cooldowns` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.entry(account)</code> | Gọi phương thức `entry` trên giá trị của dòng trước trong chuỗi xử lý. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_modify(&#124;previous&#124; *previous = (*previous).max(until))</code> | Cặp dấu thẳng bao đối số của closure. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_insert(until);</code> | Gọi phương thức `or_insert` trên giá trị của dòng trước trong chuỗi xử lý. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 109 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn snapshot(&amp;self, account: Uuid, run: &amp;Run) {</code> | Khai báo hàm `snapshot`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.0</code> | Dùng `self.0` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.data</code> | Gọi phương thức `data` trên giá trị của dòng trước trong chuỗi xử lý. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.lock()</code> | Gọi phương thức `lock` trên giá trị của dòng trước trong chuỗi xử lý. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.active</code> | Gọi phương thức `active` trên giá trị của dòng trước trong chuỗi xử lý. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.insert(account, run.clone());</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 118 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn send(&amp;self, account: Uuid, kind: NoticeKind) {</code> | Khai báo hàm `send`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let _ = self.0.updates.send(Notice { account, kind });</code> | `let` gắn tên `_` với kết quả biểu thức bên phải. Gửi thông điệp, HTTP request hay email tùy loại receiver. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 123 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 124 | <code>// The admission lock covers the queued row, every step, and final persistence.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 125 | <code>struct Lease {</code> | Khai báo `struct` `Lease` để nhóm các trường hoặc phần tử thành một kiểu. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;runtime: Runtime,</code> | Trường hoặc tham số `runtime` có kiểu `Runtime`. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 128 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 129 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 130 | <code>impl Drop for Lease {</code> | Bắt đầu khối impl cho `Drop for Lease`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn drop(&amp;mut self) {</code> | Khai báo hàm `drop`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut data = self.runtime.0.data.lock().unwrap();</code> | `let mut` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data.active.remove(&amp;self.account);</code> | Bỏ mục khỏi collection và có thể nhận lại giá trị cũ. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data.locks.remove(&amp;self.account);</code> | Bỏ mục khỏi collection và có thể nhận lại giá trị cũ. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 136 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 137 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 138 | <code>pub(super) struct Started {</code> | Khai báo `struct` `Started` để nhóm các trường hoặc phần tử thành một kiểu. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub run: Run,</code> | Trường hoặc tham số `run` (lượt đồng bộ hiện tại và tiến độ đã biết) có kiểu `Run`. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub completion: JoinHandle&lt;()&gt;,</code> | Trường hoặc tham số `completion` có kiểu `JoinHandle<()>`. |
| 141 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 142 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 143 | <code>pub(super) enum Origin {</code> | Khai báo `enum` `Origin` để định nghĩa tập biến thể hữu hạn. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Manual,</code> | Dùng `Manual` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Cron,</code> | Dùng `Cron` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Retry {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;previous_run: Uuid,</code> | Trường hoặc tham số `previous_run` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;targets: Vec&lt;RetryTarget&gt;,</code> | Trường hoặc tham số `targets` có kiểu `Vec<RetryTarget>` là danh sách có thể tăng độ dài. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;replay: Vec&lt;StepId&gt;,</code> | Trường hoặc tham số `replay` có kiểu `Vec<StepId>` là danh sách có thể tăng độ dài. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 151 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 152 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 153 | <code>pub(super) async fn admit(</code> | Khai báo hàm `admit`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;jobs: Vec&lt;Job&gt;,</code> | Trường hoặc tham số `jobs` có kiểu `Vec<Job>` là danh sách có thể tăng độ dài. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;scope: Scope,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Scope`. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;origin: Origin,</code> | Trường hoặc tham số `origin` có kiểu `Origin`. |
| 159 | <code>) -&gt; ApiResult&lt;Started&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let lease = state.sync.claim(account)?;</code> | `let` gắn tên `lease` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if auth::upstream_token(state, account).await?.is_none() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option đang vắng mặt. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::unauthorized(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Token Vinaphone hết hạn; hãy đăng nhập lại.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let in_memory = state.sync.cooldown(account);</code> | `let` gắn tên `in_memory` với kết quả biểu thức bên phải. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let persisted = store::cooldown(&amp;state.db, account).await?;</code> | `let` gắn tên `persisted` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(until) = in_memory.max(persisted) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::with_status(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Chọn status code HTTP cùng thông điệp lỗi. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::TOO_MANY_REQUESTS,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Vinaphone đang giới hạn request; thử lại sau thời gian chờ.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_field("retryAt", json!(super::model::timestamp(until))));</code> | Bổ sung một khóa JSON vào lỗi trả cho client. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (source, retry_of, targets, replay) = match origin {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Origin::Manual =&gt; (Source::Manual, None, Vec::new(), Vec::new()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Origin::Cron =&gt; (Source::Cron, None, Vec::new(), Vec::new()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Origin::Retry {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;previous_run,</code> | Dùng `previous_run` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;targets,</code> | Dùng `targets` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;replay,</code> | Dùng `replay` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} =&gt; (Source::Retry, Some(previous_run), targets, replay),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let run = Run::new(source, jobs, scope, retry_of);</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;store::insert_run(&amp;state.db, account, &amp;run).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state.sync.snapshot(account, &amp;run);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let development = state.config.node_env == "development";</code> | `let` gắn tên `development` với kết quả biểu thức bên phải. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if state.sync.0.updates.receiver_count() &gt; 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state.sync.send(</code> | Gửi thông điệp, HTTP request hay email tùy loại receiver. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;NoticeKind::Run(run_event(Some(run.visible(development)))),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let session = Session {</code> | `let` gắn tên `session` với kết quả biểu thức bên phải. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app: state.clone(),</code> | Gán `app` (router HTTP đang được ghép) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run_id: run.id,</code> | Gán `run_id` (UUID của lượt sync) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;month: run.month.clone(),</code> | Gán `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs: run.jobs.clone(),</code> | Gán `jobs` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scope: run.scope.clone(),</code> | Gán `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;targets,</code> | Dùng `targets` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;replay,</code> | Dùng `replay` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active: Mutex::new(Active {</code> | Trường hoặc tham số `active` có kiểu `Mutex::new(Active {`. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run: run.clone(),</code> | Gán `run` (lượt đồng bộ hiện tại và tiến độ đã biết) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issue_counts: HashMap::new(),</code> | Trường hoặc tham số `issue_counts` có kiểu `HashMap::new()`. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_update: None,</code> | Trường hoặc tham số `last_update` có kiểu `None`. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_flush: None,</code> | Trường hoặc tham số `last_flush` có kiểu `None`. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;snapshot_write: AsyncMutex::new(()),</code> | Trường hoặc tham số `snapshot_write` có kiểu `AsyncMutex::new(())`. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;auth_blocked: AtomicBool::new(false),</code> | Trường hoặc tham số `auth_blocked` có kiểu `AtomicBool::new(false)`. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db_blocked: AtomicBool::new(false),</code> | Trường hoặc tham số `db_blocked` có kiểu `AtomicBool::new(false)`. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;development,</code> | Dùng `development` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let completion = tokio::spawn(async move {</code> | `let` gắn tên `completion` với kết quả biểu thức bên phải. Đăng ký future chạy nền trên Tokio. Khối async move chuyển các biến được capture vào future. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let final_run = session.execute().await;</code> | `let` gắn tên `final_run` với kết quả biểu thức bên phải. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;drop(lease);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if session.app.sync.0.updates.receiver_count() &gt; 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;session.app.sync.send(</code> | Gửi thông điệp, HTTP request hay email tùy loại receiver. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;NoticeKind::Run(run_event(Some(final_run.visible(development)))),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Started { run, completion })</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 225 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 226 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 227 | <code>pub(super) fn run_event(run: Option&lt;Run&gt;) -&gt; Arc&lt;str&gt; {</code> | Khai báo hàm `run_event`. Phần sau -> là kiểu kết quả `Arc<str>` chia sẻ quyền sở hữu bằng đếm tham chiếu thread-safe. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"sync-run", "run":run}).to_string().into()</code> | Tạo String từ dạng hiển thị của giá trị. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 229 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 230 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 231 | <code>pub(super) async fn dispatch(state: AppState) {</code> | Khai báo hàm `dispatch`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let accounts = match auth::eligible_accounts(&amp;state).await {</code> | `let` gắn tên `accounts` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(accounts) =&gt; accounts,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(status = %error.status, "Could not list eligible sync accounts");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for account in accounts {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match admit(</code> | Phân nhánh theo pattern của giá trị. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vec![Job::RatingPlans, Job::GroupSims, Job::Sims],</code> | Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::default(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Origin::Cron,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(started) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Err(error) = started.completion.await {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::error!(%account, %error, "Scheduled sync task exited");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(%account, status = %error.status, "Scheduled sync admission failed");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 259 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 260 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 261 | <code>struct Active {</code> | Khai báo `struct` `Active` để nhóm các trường hoặc phần tử thành một kiểu. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;run: Run,</code> | Trường hoặc tham số `run` (lượt đồng bộ hiện tại và tiến độ đã biết) có kiểu `Run`. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;issue_counts: HashMap&lt;(StepId, String, String), IssueCount&gt;,</code> | Trường hoặc tham số `issue_counts` có kiểu `HashMap<(StepId, String, String), IssueCount>`. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;last_update: Option&lt;Instant&gt;,</code> | Trường hoặc tham số `last_update` có kiểu `Option<Instant>` cho phép có dữ liệu hoặc None. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;last_flush: Option&lt;Instant&gt;,</code> | Trường hoặc tham số `last_flush` có kiểu `Option<Instant>` cho phép có dữ liệu hoặc None. |
| 266 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 267 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 268 | <code>struct IssueCount {</code> | Khai báo `struct` `IssueCount` để nhóm các trường hoặc phần tử thành một kiểu. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;first_occurrence: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `first_occurrence` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: IssueStatus,</code> | Trường hoặc tham số `status` có kiểu `IssueStatus`. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;count: i64,</code> | Trường hoặc tham số `count` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 273 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 274 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 275 | <code>pub(super) struct Session {</code> | Khai báo `struct` `Session` để nhóm các trường hoặc phần tử thành một kiểu. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub app: AppState,</code> | Trường hoặc tham số `app` (router HTTP đang được ghép) có kiểu `AppState`, dữ liệu Axum chia sẻ giữa các request. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub run_id: Uuid,</code> | Trường hoặc tham số `run_id` (UUID của lượt sync) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub month: String,</code> | Trường hoặc tham số `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub jobs: Vec&lt;Job&gt;,</code> | Trường hoặc tham số `jobs` có kiểu `Vec<Job>` là danh sách có thể tăng độ dài. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub scope: Scope,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Scope`. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub targets: Vec&lt;RetryTarget&gt;,</code> | Trường hoặc tham số `targets` có kiểu `Vec<RetryTarget>` là danh sách có thể tăng độ dài. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub replay: Vec&lt;StepId&gt;,</code> | Trường hoặc tham số `replay` có kiểu `Vec<StepId>` là danh sách có thể tăng độ dài. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;active: Mutex&lt;Active&gt;,</code> | Trường hoặc tham số `active` có kiểu `Mutex<Active>`. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;snapshot_write: AsyncMutex&lt;()&gt;,</code> | Trường hoặc tham số `snapshot_write` có kiểu `AsyncMutex<()>`. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth_blocked: AtomicBool,</code> | Trường hoặc tham số `auth_blocked` có kiểu `AtomicBool`. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db_blocked: AtomicBool,</code> | Trường hoặc tham số `db_blocked` có kiểu `AtomicBool`. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;development: bool,</code> | Trường hoặc tham số `development` có kiểu `bool`, giá trị đúng hoặc sai. |
| 289 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 290 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 291 | <code>#[derive(Default)]</code> | Thuộc tính derive sinh phần cài các trait `Default` cho kiểu kế tiếp. |
| 292 | <code>pub(super) struct Advance {</code> | Khai báo `struct` `Advance` để nhóm các trường hoặc phần tử thành một kiểu. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub processed: usize,</code> | Trường hoặc tham số `processed` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub saved: usize,</code> | Trường hoặc tham số `saved` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub skipped: usize,</code> | Trường hoặc tham số `skipped` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub total: Option&lt;usize&gt;,</code> | Trường hoặc tham số `total` (tổng số bản ghi thỏa điều kiện) có kiểu `Option<usize>` cho phép có dữ liệu hoặc None. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub progress: Option&lt;String&gt;,</code> | Trường hoặc tham số `progress` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 298 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 299 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 300 | <code>#[derive(Clone, Copy)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy` cho kiểu kế tiếp. |
| 301 | <code>pub(super) struct Policy {</code> | Khai báo `struct` `Policy` để nhóm các trường hoặc phần tử thành một kiểu. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http: bool,</code> | Trường hoặc tham số `http` có kiểu `bool`, giá trị đúng hoặc sai. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;monthly: bool,</code> | Trường hoặc tham số `monthly` có kiểu `bool`, giá trị đúng hoặc sai. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;count: usize,</code> | Trường hoặc tham số `count` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 305 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 306 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 307 | <code>impl Policy {</code> | Bắt đầu khối impl cho `Policy`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const HTTP: Self = Self {</code> | Khai báo `const` `HTTP` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http: true,</code> | Gán `http` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;monthly: false,</code> | Gán `monthly` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count: 1,</code> | Gán `count` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const DB: Self = Self {</code> | Khai báo `const` `DB` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http: false,</code> | Gán `http` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;monthly: false,</code> | Gán `monthly` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count: 1,</code> | Gán `count` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 318 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn count(self, count: usize) -&gt; Self {</code> | Khai báo hàm `count`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self { count, ..self }</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 322 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn monthly(self, monthly: bool) -&gt; Self {</code> | Khai báo hàm `monthly`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self { monthly, ..self }</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 326 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 327 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 328 | <code>#[derive(Clone)]</code> | Thuộc tính derive sinh phần cài các trait `Clone` cho kiểu kế tiếp. |
| 329 | <code>pub(super) struct Failure {</code> | Khai báo `struct` `Failure` để nhóm các trường hoặc phần tử thành một kiểu. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;code: &amp;'static str,</code> | Trường hoặc tham số `code` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;message: String,</code> | Trường hoặc tham số `message` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;i32&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;retryable: bool,</code> | Trường hoặc tham số `retryable` có kiểu `bool`, giá trị đúng hoặc sai. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;retry_after: Duration,</code> | Trường hoặc tham số `retry_after` có kiểu `Duration`, khoảng thời gian. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fatal_db: bool,</code> | Trường hoặc tham số `fatal_db` có kiểu `bool`, giá trị đúng hoặc sai. |
| 336 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 337 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 338 | <code>impl Failure {</code> | Bắt đầu khối impl cho `Failure`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn domain(code: &amp;'static str, message: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `domain`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;code,</code> | Dùng `code` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message: message.into(),</code> | Gán `message` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: None,</code> | Trường hoặc tham số `status` có kiểu `None`. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable: false,</code> | Gán `retryable` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_after: Duration::ZERO,</code> | Trường hoặc tham số `retry_after` có kiểu `Duration::ZERO`. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fatal_db: false,</code> | Gán `fatal_db` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 349 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn http(</code> | Khai báo hàm `http`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;StatusCode&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<StatusCode>` cho phép có dữ liệu hoặc None. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_after: Option&lt;&amp;str&gt;,</code> | Trường hoặc tham số `retry_after` có kiểu `Option<&str>` cho phép có dữ liệu hoặc None. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message: impl Into&lt;String&gt;,</code> | Gán `message` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let code = match status {</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(StatusCode::UNAUTHORIZED) =&gt; "TOKEN_EXPIRED",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(StatusCode::TOO_MANY_REQUESTS) =&gt; "RATE_LIMITED",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(StatusCode::FORBIDDEN) =&gt; "UPSTREAM_FORBIDDEN",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(StatusCode::NOT_FOUND) =&gt; "NOT_FOUND",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(status) if status.as_u16() &lt; 500 =&gt; "INVALID_REQUEST",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; "UPSTREAM_UNAVAILABLE",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: status.map(&#124;status&#124; i32::from(status.as_u16())),</code> | Gán `status` từ biểu thức bên phải trong struct hoặc tham số có tên. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable: status</code> | Gán `retryable` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none_or(&#124;s&#124; s.is_server_error() &#124;&#124; s == StatusCode::TOO_MANY_REQUESTS),</code> | Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_after: retry_after.map(retry_delay).unwrap_or_default(),</code> | Gán `retry_after` từ biểu thức bên phải trong struct hoặc tham số có tên. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..Self::domain(code, message)</code> | Gọi phương thức `.Self::domain` trên giá trị của dòng trước trong chuỗi xử lý. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 371 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn api(error: ApiError) -&gt; Self {</code> | Khai báo hàm `api`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status = error.status;</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if status == StatusCode::UNAUTHORIZED {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Self::http(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(status),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Token Vinaphone đã hết hạn; đăng nhập lại.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable: status.is_server_error(),</code> | Gán `retryable` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fatal_db: status.is_server_error(),</code> | Gán `fatal_db` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..Self::domain(</code> | Gọi phương thức `.Self::domain` trên giá trị của dòng trước trong chuỗi xử lý. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"PERSISTENCE_ERROR",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error</code> | Dùng `error` (lỗi cần chuyển thành mã hoặc ghi log) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.message()</code> | Gọi phương thức `message` trên giá trị của dòng trước trong chuỗi xử lý. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_str()</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or("Không thể truy cập dữ liệu."),</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 393 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn month_changed() -&gt; Self {</code> | Khai báo hàm `month_changed`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::domain(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"MONTH_CHANGED",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Tháng dữ liệu đã thay đổi; giữ nguyên dữ liệu cũ.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 400 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 401 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 402 | <code>impl From&lt;sqlx::Error&gt; for Failure {</code> | Bắt đầu khối impl cho `From<sqlx::Error> for Failure`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from(error: sqlx::Error) -&gt; Self {</code> | Khai báo hàm `from`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let code = error.as_database_error().and_then(&#124;error&#124; error.code());</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let connection = matches!(</code> | `let` gắn tên `connection` với kết quả biểu thức bên phải. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error,</code> | Dùng `error` (lỗi cần chuyển thành mã hoặc ghi log) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::Error::Io(_)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; sqlx::Error::Tls(_)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; sqlx::Error::Protocol(_)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; sqlx::Error::PoolTimedOut</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; sqlx::Error::PoolClosed</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;) &#124;&#124; code.as_deref().is_some_and(&#124;code&#124; code.starts_with("08"));</code> | Mượn và dereference nội dung bên trong Option. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let retryable =</code> | `let` gắn tên `retryable` với kết quả biểu thức bên phải. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;connection &#124;&#124; matches!(code.as_deref(), Some("40001" &#124; "40P01" &#124; "57P01" &#124; "53300"));</code> | Mượn và dereference nội dung bên trong Option. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let fatal_db = connection &#124;&#124; matches!(code.as_deref(), Some("57P01" &#124; "42P01" &#124; "42703"));</code> | `let` gắn tên `fatal_db` với kết quả biểu thức bên phải. Mượn và dereference nội dung bên trong Option. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let message = code</code> | `let` gắn tên `message` với kết quả biểu thức bên phải. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;code&#124; format!("Không thể lưu dữ liệu (PostgreSQL {code})."))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Cặp dấu thẳng bao đối số của closure. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; "Không thể lưu dữ liệu đồng bộ.".into());</code> | || mở closure không nhận đối số. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable,</code> | Dùng `retryable` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fatal_db,</code> | Dùng `fatal_db` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..Self::domain("PERSISTENCE_ERROR", message)</code> | Gọi phương thức `.Self::domain` trên giá trị của dòng trước trong chuỗi xử lý. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 425 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 426 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 427 | <code>fn retry_delay(value: &amp;str) -&gt; Duration {</code> | Khai báo hàm `retry_delay`. Phần sau -> là kiểu kết quả `Duration`, khoảng thời gian. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(seconds) = value.trim().parse::&lt;f64&gt;() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Duration::try_from_secs_f64(seconds).unwrap_or_default();</code> | Kết thúc hàm ngay và trả giá trị cho caller. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;DateTime::parse_from_rfc2822(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok()</code> | Gọi phương thức `ok` trên giá trị của dòng trước trong chuỗi xử lý. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;at&#124; (at.to_utc() - Utc::now()).to_std().ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default()</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 435 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 436 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 437 | <code>fn retry_at(delay: Duration) -&gt; DateTime&lt;Utc&gt; {</code> | Khai báo hàm `retry_at`. Phần sau -> là kiểu kết quả `DateTime<Utc>`, thời điểm gắn múi giờ UTC. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let delay = ChronoDuration::from_std(delay).unwrap_or(ChronoDuration::MAX);</code> | `let` gắn tên `delay` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Utc::now()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.checked_add_signed(delay)</code> | Gọi phương thức `checked_add_signed` trên giá trị của dòng trước trong chuỗi xử lý. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(DateTime::&lt;Utc&gt;::MAX_UTC)</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 442 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 443 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 444 | <code>fn backoff(attempt: i32) -&gt; Duration {</code> | Khai báo hàm `backoff`. Phần sau -> là kiểu kết quả `Duration`, khoảng thời gian. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Duration::from_millis(2000_u64 &lt;&lt; (attempt - 1))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 446 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 447 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 448 | <code>impl Session {</code> | Bắt đầu khối impl cho `Session`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn execute(&amp;self) -&gt; Run {</code> | Khai báo hàm `execute`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Run`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.edit(true, &#124;run&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.status = RunStatus::Running;</code> | Cập nhật `run.status` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.started_at = Some(Utc::now());</code> | Cập nhật `run.started_at` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.flush(true).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::info!(account = %self.account, run_id = %self.run_id, "Sync run started");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut worker = worker::Worker::default();</code> | `let mut` gắn tên `worker` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let ids: Vec&lt;_&gt; = self</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.active</code> | Gọi phương thức `active` trên giá trị của dòng trước trong chuỗi xử lý. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.lock()</code> | Gọi phương thức `lock` trên giá trị của dòng trước trong chuỗi xử lý. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.run</code> | Gọi phương thức `run` trên giá trị của dòng trước trong chuỗi xử lý. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;step&#124; step.id)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for id in ids {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.edit(true, &#124;run&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let step = run.steps.iter_mut().find(&#124;step&#124; step.id == id).unwrap();</code> | `let` gắn tên `step` (bước cụ thể trong kế hoạch sync) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Cặp dấu thẳng bao đối số của closure. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.state = StepState::Running;</code> | Cập nhật `step.state` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.started_at = Some(Utc::now());</code> | Cập nhật `step.started_at` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.progress = format!("Đang đồng bộ {}...", step.title.to_lowercase());</code> | Cập nhật `step.progress` bằng toán tử `=` từ kết quả biểu thức bên phải. Chuẩn hóa chữ thường theo Unicode. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.flush(true).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.legacy(id, true).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::info!(account = %self.account, run_id = %self.run_id, step = id.name(), "Sync step started");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 476 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(error) = self.dependency_failure(true) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"dependency",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 481 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Target::step(id),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 482 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;error,</code> | Dùng `error` (lỗi cần chuyển thành mã hoặc ghi log) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 484 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 485 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 486 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 488 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 489 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;worker.step(self, id).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 492 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.edit(true, &#124;run&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let step = run.steps.iter_mut().find(&#124;step&#124; step.id == id).unwrap();</code> | `let` gắn tên `step` (bước cụ thể trong kế hoạch sync) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Cặp dấu thẳng bao đối số của closure. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.finished_at = Some(Utc::now());</code> | Cập nhật `step.finished_at` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 496 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.state = match (step.failed &gt; 0, step.skipped &gt; 0, step.saved &gt; 0) {</code> | Cập nhật `step.state` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 497 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(true, _, true) &#124; (_, true, true) =&gt; StepState::Partial,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(true, _, false) =&gt; StepState::Failed,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(false, true, false) =&gt; StepState::Skipped,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; StepState::Completed,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 501 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 502 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.progress = format!(</code> | Cập nhật `step.progress` bằng toán tử `=` từ kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{}: đã lưu {}, lỗi {}, bỏ qua {}.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.title, step.saved, step.failed, step.skipped</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.flush(true).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.legacy(id, false).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut active = self.active.lock().unwrap();</code> | `let mut` gắn tên `active` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let run = &amp;mut active.run;</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Dấu & tạo tham chiếu vào dữ liệu đang tồn tại. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let has_failure = run.steps.iter().any(&#124;step&#124; {</code> | `let` gắn tên `has_failure` với kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.state,</code> | Dùng `step.state` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StepState::Failed &#124; StepState::Partial &#124; StepState::Skipped</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let requested_saved = run</code> | `let` gắn tên `requested_saved` với kết quả biểu thức bên phải. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;step&#124; step.saved &gt; 0 &amp;&amp; run.jobs.contains(&amp;step.id.job()));</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.status = match (has_failure, requested_saved) {</code> | Cập nhật `run.status` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 524 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(false, _) =&gt; RunStatus::Completed,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 525 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(true, true) =&gt; RunStatus::Partial,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 526 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(true, false) =&gt; RunStatus::Failed,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.finished_at = Some(Utc::now());</code> | Cập nhật `run.finished_at` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 529 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.recount();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.revision += 1;</code> | Cập nhật `run.revision` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 532 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.flush(true).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 533 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let run = self.active.lock().unwrap().run.clone();</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 534 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::info!(</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account = %self.account, run_id = %self.run_id, status = run.status.name(),</code> | Cập nhật `account` (tài khoản của phiên đã xác thực) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;saved = run.saved, failed = run.failed, skipped = run.skipped, "Sync run finished"</code> | Cập nhật `saved` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run</code> | Dùng `run` (lượt đồng bộ hiện tại và tiến độ đã biết) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 539 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 540 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn edit(&amp;self, force_emit: bool, update: impl FnOnce(&amp;mut Run)) {</code> | Khai báo hàm `edit`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut active = self.active.lock().unwrap();</code> | `let mut` gắn tên `active` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;update(&amp;mut active.run);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.recount();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.revision += 1;</code> | Cập nhật `active.run.revision` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if force_emit</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; active</code> | || mở closure không nhận đối số. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.last_update</code> | Gọi phương thức `last_update` trên giá trị của dòng trước trong chuỗi xử lý. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none_or(&#124;at&#124; at.elapsed() &gt;= Duration::from_millis(250))</code> | Cặp dấu thẳng bao đối số của closure. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.last_update = Some(Instant::now());</code> | Cập nhật `active.last_update` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.publish(&amp;active.run, None);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 555 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 556 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn publish(&amp;self, run: &amp;Run, issue: Option&lt;&amp;Issue&gt;) {</code> | Khai báo hàm `publish`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 557 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.app.sync.snapshot(self.account, run);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.app.sync.0.updates.receiver_count() == 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let visible = run.visible(self.development);</code> | `let` gắn tên `visible` với kết quả biểu thức bên phải. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match issue {</code> | Phân nhánh theo pattern của giá trị. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(issue) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let payload = json!({</code> | `let` gắn tên `payload` (dữ liệu có cấu trúc đi kèm bản ghi hay response) với kết quả biểu thức bên phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"type":"sync-issue", "run":visible, "issue":issue.visible(self.development)</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.app</code> | Dùng `self.app` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.sync</code> | Gọi phương thức `sync` trên giá trị của dòng trước trong chuỗi xử lý. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.send(self.account, NoticeKind::Issue(payload.to_string().into()));</code> | Gửi thông điệp, HTTP request hay email tùy loại receiver. Tạo String từ dạng hiển thị của giá trị. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; self</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 572 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.app</code> | Gọi phương thức `app` trên giá trị của dòng trước trong chuỗi xử lý. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.sync</code> | Gọi phương thức `sync` trên giá trị của dòng trước trong chuỗi xử lý. |
| 574 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.send(self.account, NoticeKind::Run(run_event(Some(visible)))),</code> | Gửi thông điệp, HTTP request hay email tùy loại receiver. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 576 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 577 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn legacy(&amp;self, id: StepId, running: bool) {</code> | Khai báo hàm `legacy`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 579 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let run = self.active.lock().unwrap().run.clone();</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 580 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(step) = run.steps.iter().find(&#124;item&#124; item.id == id) else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 581 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 582 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 583 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let siblings = &#124;&#124; run.steps.iter().filter(&#124;item&#124; item.id.job() == id.job());</code> | `let` gắn tên `siblings` với kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 584 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let state = if running {</code> | `let` gắn tên `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) với kết quả biểu thức bên phải. |
| 585 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"running"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 586 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if step.state != StepState::Completed {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 587 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"failed"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 588 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if siblings().any(&#124;item&#124; !item.state.terminal()) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Cặp dấu thẳng bao đối số của closure. |
| 589 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"running"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 590 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if siblings().all(&#124;item&#124; item.state == StepState::Completed) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Cặp dấu thẳng bao đối số của closure. |
| 591 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"completed"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 592 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 593 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"failed"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 594 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 595 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match store::write_legacy(</code> | Phân nhánh theo pattern của giá trị. |
| 596 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self.app.db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 597 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.account,</code> | Dùng `self.account` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 598 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id.job(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 599 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state,</code> | Dùng `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 600 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;step.progress,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 601 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.progress_percent,</code> | Dùng `run.progress_percent` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 602 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 603 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 604 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 605 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(()) =&gt; self.app.sync.send(self.account, NoticeKind::Legacy),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Gửi thông điệp, HTTP request hay email tùy loại receiver. |
| 606 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 607 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(run_id = %self.run_id, code = Failure::from(error).code, "Could not save legacy sync status")</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 608 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 609 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 610 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 611 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 612 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn month_current(&amp;self) -&gt; bool {</code> | Khai báo hàm `month_current`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 613 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;current_month() == self.month</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 614 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 615 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 616 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn provider_available(&amp;self) -&gt; bool {</code> | Khai báo hàm `provider_available`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 617 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!self.auth_blocked.load(Ordering::Relaxed) &amp;&amp; !self.db_blocked.load(Ordering::Relaxed)</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 618 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 619 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 620 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn dependency_failure(&amp;self, http: bool) -&gt; Option&lt;Failure&gt; {</code> | Khai báo hàm `dependency_failure`. Phần sau -> là kiểu kết quả `Option<Failure>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 621 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.db_blocked.load(Ordering::Relaxed) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 622 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Failure::domain(</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 623 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"PERSISTENCE_ERROR",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 624 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không thể ghi DB an toàn sau retry.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 625 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 626 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if http &amp;&amp; self.auth_blocked.load(Ordering::Relaxed) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 627 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Failure::domain(</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 628 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"TOKEN_EXPIRED",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 629 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Token Vinaphone đã hết hạn.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 630 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 631 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 632 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 633 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 634 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 635 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 636 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) async fn advance(&amp;self, step_id: StepId, change: Advance) {</code> | Khai báo hàm `advance`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 637 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.edit(false, &#124;run&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 638 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let step = run</code> | `let` gắn tên `step` (bước cụ thể trong kế hoạch sync) với kết quả biểu thức bên phải. |
| 639 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 640 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter_mut()</code> | Gọi phương thức `iter_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 641 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;step&#124; step.id == step_id)</code> | Cặp dấu thẳng bao đối số của closure. |
| 642 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 643 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.processed += change.processed as i64;</code> | Cập nhật `step.processed` bằng toán tử `+=` từ kết quả biểu thức bên phải. Toán tử as chuyển kiểu số tường minh. |
| 644 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.saved += change.saved as i64;</code> | Cập nhật `step.saved` bằng toán tử `+=` từ kết quả biểu thức bên phải. Toán tử as chuyển kiểu số tường minh. |
| 645 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.skipped += change.skipped as i64;</code> | Cập nhật `step.skipped` bằng toán tử `+=` từ kết quả biểu thức bên phải. Toán tử as chuyển kiểu số tường minh. |
| 646 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(total) = change.total {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 647 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.total = Some(total as i64);</code> | Cập nhật `step.total` bằng toán tử `=` từ kết quả biểu thức bên phải. Toán tử as chuyển kiểu số tường minh. |
| 648 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 649 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(progress) = change.progress {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 650 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.progress = progress;</code> | Cập nhật `step.progress` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 651 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 652 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 653 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.flush(false).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 654 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 655 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 656 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) async fn issue(</code> | Khai báo hàm `issue`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 657 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 658 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step: StepId,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `StepId`. |
| 659 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: &amp;str,</code> | Trường hoặc tham số `operation` có kiểu `&str` là tham chiếu mượn để đọc. |
| 660 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: Target,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Target`. |
| 661 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;code: &amp;'static str,</code> | Trường hoặc tham số `code` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 662 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message: impl Into&lt;String&gt;,</code> | Gán `message` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 663 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 664 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 665 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 666 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation,</code> | Dùng `operation` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 667 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 668 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Failure::domain(code, message),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 669 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Failed,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 670 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 671 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 672 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 673 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 674 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 675 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 676 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 677 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) async fn ensure_month(&amp;self, step: StepId, target: Target, count: usize) -&gt; bool {</code> | Khai báo hàm `ensure_month`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 678 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.month_current() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 679 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return true;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 680 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 681 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 682 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 683 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"validate-month",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 684 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 685 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Failure::month_changed(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 686 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 687 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 688 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count,</code> | Dùng `count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 689 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 690 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 691 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 692 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false</code> | Dùng `false` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 693 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 694 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 695 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) async fn attempt&lt;T, F, Fut&gt;(</code> | Khai báo hàm `attempt`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 696 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 697 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step: StepId,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `StepId`. |
| 698 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: &amp;str,</code> | Trường hoặc tham số `operation` có kiểu `&str` là tham chiếu mượn để đọc. |
| 699 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: Target,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Target`. |
| 700 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;policy: Policy,</code> | Trường hoặc tham số `policy` có kiểu `Policy`. |
| 701 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;work: F,</code> | Trường hoặc tham số `work` có kiểu `F`. |
| 702 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Option&lt;T&gt;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 703 | <code>&nbsp;&nbsp;&nbsp;&nbsp;where</code> | Dùng `where` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 704 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;F: Fn() -&gt; Fut,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 705 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Fut: Future&lt;Output = Result&lt;T, Failure&gt;&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 706 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 707 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let target = target.sanitized();</code> | `let` gắn tên `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) với kết quả biểu thức bên phải. |
| 708 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut waited = Duration::ZERO;</code> | `let mut` gắn tên `waited` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 709 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut last_failure: Option&lt;Failure&gt; = None;</code> | `let mut` gắn tên `last_failure` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Option<Failure>` cho phép có dữ liệu hoặc None. |
| 710 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for attempt in 1..=MAX_ATTEMPTS {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 711 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let dependency = if policy.monthly &amp;&amp; !self.month_current() {</code> | `let` gắn tên `dependency` với kết quả biểu thức bên phải. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 712 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Failure::month_changed())</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 713 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 714 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.dependency_failure(policy.http)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 715 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 716 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(failure) = dependency {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 717 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 718 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 719 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation,</code> | Dùng `operation` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 720 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 721 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure,</code> | Dùng `failure` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 722 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 723 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 724 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;policy.count,</code> | Dùng `policy.count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 725 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 726 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 727 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 728 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 729 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 730 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let cooldown = policy</code> | `let` gắn tên `cooldown` với kết quả biểu thức bên phải. |
| 731 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.http</code> | Gọi phương thức `http` trên giá trị của dòng trước trong chuỗi xử lý. |
| 732 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.then(&#124;&#124; self.app.sync.cooldown(self.account))</code> | || mở closure không nhận đối số. |
| 733 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten();</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 734 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(until) = cooldown {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 735 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let waiting = (until - Utc::now()).to_std().unwrap_or_default();</code> | `let` gắn tên `waiting` với kết quả biểu thức bên phải. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 736 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if waited.saturating_add(waiting) &gt; MAX_RETRY_WAIT {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 737 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let failure = Failure::http(</code> | `let` gắn tên `failure` với kết quả biểu thức bên phải. |
| 738 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(StatusCode::TOO_MANY_REQUESTS),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 739 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 740 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đang chờ Vinaphone cho phép request trở lại.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 741 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 742 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 743 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 744 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation,</code> | Dùng `operation` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 745 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 746 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure,</code> | Dùng `failure` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 747 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 748 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 749 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;policy.count,</code> | Dùng `policy.count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 750 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(until),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 751 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 752 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 753 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 754 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 755 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sleep(waiting).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 756 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;waited += waiting;</code> | Cập nhật `waited` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 757 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 758 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let dependency = if policy.monthly &amp;&amp; !self.month_current() {</code> | `let` gắn tên `dependency` với kết quả biểu thức bên phải. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 759 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Failure::month_changed())</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 760 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 761 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.dependency_failure(policy.http)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 762 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 763 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(failure) = dependency {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 764 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 765 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 766 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation,</code> | Dùng `operation` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 767 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 768 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure,</code> | Dùng `failure` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 769 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 770 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 771 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;policy.count,</code> | Dùng `policy.count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 772 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 773 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 774 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 775 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 776 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 777 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 778 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match work().await {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 779 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(value) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 780 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(mut failure) = last_failure.take() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 781 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure.message = "Đã thử lại thành công.".into();</code> | Cập nhật `failure.message` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 782 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 783 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 784 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation,</code> | Dùng `operation` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 785 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 786 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure,</code> | Dùng `failure` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 787 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Recovered,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 788 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 789 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;0,</code> | Dùng `0` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 790 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 791 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 792 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 793 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 794 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Some(value);</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 795 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 796 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(failure) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 797 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if failure.status == Some(401) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 798 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.auth_blocked.store(true, Ordering::Relaxed);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 799 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 800 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if failure.code == "RATE_LIMITED" &amp;&amp; !failure.retry_after.is_zero() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 801 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.app</code> | Dùng `self.app` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 802 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.sync</code> | Gọi phương thức `sync` trên giá trị của dòng trước trong chuỗi xử lý. |
| 803 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.extend_cooldown(self.account, retry_at(failure.retry_after));</code> | Gọi phương thức `extend_cooldown` trên giá trị của dòng trước trong chuỗi xử lý. |
| 804 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 805 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let jitter = Duration::from_millis((Uuid::new_v4().as_u128() % 200) as u64);</code> | `let` gắn tên `jitter` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 806 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let delay = failure.retry_after.max(backoff(attempt) + jitter);</code> | `let` gắn tên `delay` với kết quả biểu thức bên phải. |
| 807 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let retry = failure.retryable</code> | `let` gắn tên `retry` với kết quả biểu thức bên phải. |
| 808 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; attempt &lt; MAX_ATTEMPTS</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 809 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; waited.saturating_add(delay) &lt;= MAX_RETRY_WAIT;</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 810 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status = if retry {</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 811 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Retrying</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 812 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if failure.code == "MONTH_CHANGED"</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 813 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; waited.saturating_add(failure.retry_after) &gt; MAX_RETRY_WAIT</code> | || mở closure không nhận đối số. |
| 814 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 815 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 816 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 817 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Failed</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 818 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 819 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if failure.fatal_db &amp;&amp; !retry {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 820 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.db_blocked.store(true, Ordering::Relaxed);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 821 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 822 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let until = (retry &#124;&#124; !failure.retry_after.is_zero()).then(&#124;&#124; retry_at(delay));</code> | `let` gắn tên `until` với kết quả biểu thức bên phải. || mở closure không nhận đối số. |
| 823 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_failure = retry.then(&#124;&#124; failure.clone());</code> | Cập nhật `last_failure` bằng toán tử `=` từ kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. || mở closure không nhận đối số. |
| 824 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.report(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 825 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 826 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation,</code> | Dùng `operation` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 827 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target.clone(),</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 828 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure,</code> | Dùng `failure` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 829 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 830 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 831 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;policy.count,</code> | Dùng `policy.count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 832 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;until,</code> | Dùng `until` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 833 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 834 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 835 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !retry {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 836 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 837 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 838 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sleep(delay).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 839 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;waited += delay;</code> | Cập nhật `waited` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 840 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 841 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 842 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 843 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 844 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 845 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 846 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[allow(clippy::too_many_arguments)]</code> | Thuộc tính điều khiển việc biên dịch hoặc bộ macro áp vào mục tiếp theo. |
| 847 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn report(</code> | Khai báo hàm `report`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 848 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 849 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step: StepId,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `StepId`. |
| 850 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: &amp;str,</code> | Trường hoặc tham số `operation` có kiểu `&str` là tham chiếu mượn để đọc. |
| 851 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: Target,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Target`. |
| 852 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure: Failure,</code> | Trường hoặc tham số `failure` có kiểu `Failure`. |
| 853 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: IssueStatus,</code> | Trường hoặc tham số `status` có kiểu `IssueStatus`. |
| 854 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt: i32,</code> | Trường hoặc tham số `attempt` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 855 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count: usize,</code> | Trường hoặc tham số `count` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 856 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;until: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `until` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 857 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 858 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// Publish the issue before attempting to store it so retries remain observable during a DB outage.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 859 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (key, issue) = self.add_issue(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 860 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step, operation, target, failure, status, attempt, count, until,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 861 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 862 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.write_issue(&amp;key, &amp;issue).await {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 863 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.flush(true).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 864 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 865 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.db_blocked.store(true, Ordering::Relaxed);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 866 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.add_issue(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 867 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 868 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"persist-issue",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 869 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Target::step(step),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 870 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Failure::domain(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 871 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"PERSISTENCE_ERROR",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 872 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không thể lưu trạng thái lỗi; các phần ghi DB còn lại bị chặn.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 873 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 874 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 875 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 876 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 877 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 878 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 879 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 880 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 881 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 882 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[allow(clippy::too_many_arguments)]</code> | Thuộc tính điều khiển việc biên dịch hoặc bộ macro áp vào mục tiếp theo. |
| 883 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn add_issue(</code> | Khai báo hàm `add_issue`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 884 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 885 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step: StepId,</code> | Trường hoặc tham số `step` (bước cụ thể trong kế hoạch sync) có kiểu `StepId`. |
| 886 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: &amp;str,</code> | Trường hoặc tham số `operation` có kiểu `&str` là tham chiếu mượn để đọc. |
| 887 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: Target,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Target`. |
| 888 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure: Failure,</code> | Trường hoặc tham số `failure` có kiểu `Failure`. |
| 889 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: IssueStatus,</code> | Trường hoặc tham số `status` có kiểu `IssueStatus`. |
| 890 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt: i32,</code> | Trường hoặc tham số `attempt` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 891 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count: usize,</code> | Trường hoặc tham số `count` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 892 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;until: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `until` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 893 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; (String, Issue) {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 894 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let target = target.sanitized();</code> | `let` gắn tên `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) với kết quả biểu thức bên phải. |
| 895 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let key = hex::encode(Sha256::digest(target.key.as_bytes()));</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. |
| 896 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let issue_key = (step, operation.to_owned(), key.clone());</code> | `let` gắn tên `issue_key` với kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 897 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut active = self.active.lock().unwrap();</code> | `let mut` gắn tên `active` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 898 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let now = Utc::now();</code> | `let` gắn tên `now` với kết quả biểu thức bên phải. |
| 899 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut id = Uuid::new_v4();</code> | `let mut` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 900 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut first_occurrence = now;</code> | `let mut` gắn tên `first_occurrence` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 901 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let item = active</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. |
| 902 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.run</code> | Gọi phương thức `run` trên giá trị của dòng trước trong chuỗi xử lý. |
| 903 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 904 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter_mut()</code> | Gọi phương thức `iter_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 905 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;item&#124; item.id == step)</code> | Cặp dấu thẳng bao đối số của closure. |
| 906 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 907 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let count = if matches!(status, IssueStatus::Failed &#124; IssueStatus::Blocked) {</code> | `let` gắn tên `count` với kết quả biểu thức bên phải. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 908 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count as i64</code> | Toán tử as chuyển kiểu số tường minh. |
| 909 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 910 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;0</code> | Dùng `0` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 911 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 912 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// Retry attempts for one target replace its counters instead of counting as new failures.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 913 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if status == IssueStatus::Failed {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 914 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;item.failed += count;</code> | Cập nhật `item.failed` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 915 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if status == IssueStatus::Blocked {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 916 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;item.skipped += count;</code> | Cập nhật `item.skipped` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 917 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 918 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(previous) = active.issue_counts.remove(&amp;issue_key) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Bỏ mục khỏi collection và có thể nhận lại giá trị cũ. |
| 919 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let item = active</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. |
| 920 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.run</code> | Gọi phương thức `run` trên giá trị của dòng trước trong chuỗi xử lý. |
| 921 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 922 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter_mut()</code> | Gọi phương thức `iter_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 923 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;item&#124; item.id == step)</code> | Cặp dấu thẳng bao đối số của closure. |
| 924 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 925 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if previous.status == IssueStatus::Blocked {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 926 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;item.skipped -= previous.count;</code> | Cập nhật `item.skipped` bằng toán tử `-=` từ kết quả biểu thức bên phải. |
| 927 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if previous.status == IssueStatus::Failed {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 928 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;item.failed -= previous.count;</code> | Cập nhật `item.failed` bằng toán tử `-=` từ kết quả biểu thức bên phải. |
| 929 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 930 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id = previous.id;</code> | Cập nhật `id` (khóa định danh duy nhất của bản ghi) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 931 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_occurrence = previous.first_occurrence;</code> | Cập nhật `first_occurrence` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 932 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 933 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.issue_counts.insert(</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 934 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issue_key,</code> | Dùng `issue_key` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 935 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueCount {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 936 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 937 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_occurrence,</code> | Dùng `first_occurrence` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 938 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 939 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;count,</code> | Dùng `count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 940 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 941 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 942 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let issue = Issue {</code> | `let` gắn tên `issue` (lỗi có ngữ cảnh bước và đối tượng để đọc hoặc thử lại) với kết quả biểu thức bên phải. |
| 943 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 944 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run_id: self.run_id,</code> | Gán `run_id` (UUID của lượt sync) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 945 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step_id: step,</code> | Gán `step_id` (tên định danh bước để ghi trạng thái và lỗi) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 946 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: truncate(operation, 120),</code> | Gán `operation` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 947 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 948 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;code: failure.code.into(),</code> | Gán `code` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 949 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message: safe_message(&amp;failure.message),</code> | Gán `message` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 950 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;http_status: failure.status,</code> | Gán `http_status` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 951 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 952 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;max_attempts: MAX_ATTEMPTS,</code> | Trường hoặc tham số `max_attempts` có kiểu `MAX_ATTEMPTS`. |
| 953 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status,</code> | Dùng `status` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 954 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retryable: failure.retryable,</code> | Gán `retryable` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 955 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_at: until,</code> | Gán `retry_at` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 956 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_occurred_at: first_occurrence,</code> | Gán `first_occurred_at` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 957 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;last_occurred_at: now,</code> | Gán `last_occurred_at` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 958 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resolved_at: (status == IssueStatus::Recovered).then_some(now),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 959 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 960 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.issues.retain(&#124;previous&#124; previous.id != id);</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 961 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.issues.insert(0, issue.clone());</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 962 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if active.run.issues.len() &gt; 100 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 963 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let last = active</code> | `let` gắn tên `last` với kết quả biểu thức bên phải. |
| 964 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.run</code> | Gọi phương thức `run` trên giá trị của dòng trước trong chuỗi xử lý. |
| 965 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.issues</code> | Gọi phương thức `issues` trên giá trị của dòng trước trong chuỗi xử lý. |
| 966 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 967 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rposition(&#124;item&#124; item.status != IssueStatus::Retrying)</code> | Cặp dấu thẳng bao đối số của closure. |
| 968 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(100);</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 969 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.issues.remove(last.max(1));</code> | Bỏ mục khỏi collection và có thể nhận lại giá trị cũ. |
| 970 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 971 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.issue_count = active.issue_counts.len();</code> | Cập nhật `active.run.issue_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 972 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.revision += 1;</code> | Cập nhật `active.run.revision` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 973 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.recount();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 974 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.publish(&amp;active.run, Some(&amp;issue));</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 975 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 976 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account = %self.account, run_id = %self.run_id, issue_id = %issue.id,</code> | Cập nhật `account` (tài khoản của phiên đã xác thực) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 977 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step = step.name(), operation, code = issue.code, status = status.name(), attempt,</code> | Cập nhật `step` (bước cụ thể trong kế hoạch sync) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 978 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message = issue.message, "Sync issue"</code> | Cập nhật `message` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 979 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 980 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(key, issue)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 981 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 982 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 983 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn write_issue(&amp;self, key: &amp;str, issue: &amp;Issue) -&gt; bool {</code> | Khai báo hàm `write_issue`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 984 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for attempt in 1..=MAX_ATTEMPTS {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 985 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match store::write_issue(&amp;self.app.db, self.account, key, issue).await {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 986 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(()) =&gt; return true,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 987 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 988 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if attempt == MAX_ATTEMPTS &#124;&#124; !Failure::from(error).retryable {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 989 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return false;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 990 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 991 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 992 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 993 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sleep(backoff(attempt)).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 994 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 995 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false</code> | Dùng `false` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 996 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 997 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 998 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn flush(&amp;self, force: bool) {</code> | Khai báo hàm `flush`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 999 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !force</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1000 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 1001 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.active</code> | Gọi phương thức `active` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1002 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.lock()</code> | Gọi phương thức `lock` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1003 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 1004 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.last_flush</code> | Gọi phương thức `last_flush` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1005 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;at&#124; at.elapsed() &lt; Duration::from_secs(1))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 1006 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1007 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1008 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1009 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let _writer = self.snapshot_write.lock().await;</code> | `let` gắn tên `_writer` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1010 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let initial = {</code> | `let` gắn tên `initial` với kết quả biểu thức bên phải. |
| 1011 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut active = self.active.lock().unwrap();</code> | `let mut` gắn tên `active` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 1012 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !force</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1013 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; active</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 1014 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.last_flush</code> | Gọi phương thức `last_flush` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1015 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;at&#124; at.elapsed() &lt; Duration::from_secs(1))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 1016 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1017 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1018 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1019 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.last_flush = Some(Instant::now());</code> | Cập nhật `active.last_flush` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 1020 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 1021 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1022 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(step) = initial</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 1023 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1024 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 1025 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;item&#124; item.state == StepState::Running)</code> | Cặp dấu thẳng bao đối số của closure. |
| 1026 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_else(&#124;&#124; initial.steps.last())</code> | || mở closure không nhận đối số. |
| 1027 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;step&#124; step.id)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 1028 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;else {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1029 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1030 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1031 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for attempt in 1..=MAX_ATTEMPTS {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1032 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let run = if attempt == 1 {</code> | `let` gắn tên `run` (lượt đồng bộ hiện tại và tiến độ đã biết) với kết quả biểu thức bên phải. |
| 1033 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;initial.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 1034 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1035 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.active.lock().unwrap().run.clone()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 1036 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1037 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match store::write_run(&amp;self.app.db, self.account, &amp;run).await {</code> | Phân nhánh theo pattern của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1038 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(()) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1039 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if attempt &gt; 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1040 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut recovered = Failure::domain(</code> | `let mut` gắn tên `recovered` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1041 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"PERSISTENCE_ERROR",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1042 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Kết nối DB đã phục hồi; trạng thái được lưu.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1043 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1044 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;recovered.retryable = true;</code> | Cập nhật `recovered.retryable` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 1045 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (key, issue) = self.add_issue(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 1046 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1047 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"persist-run",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1048 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Target::step(step),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1049 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;recovered,</code> | Dùng `recovered` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1050 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Recovered,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1051 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1052 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;0,</code> | Dùng `0` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1053 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 1054 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1055 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let _ = self.write_issue(&amp;key, &amp;issue).await;</code> | `let` gắn tên `_` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1056 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let final_snapshot = self.active.lock().unwrap().run.clone();</code> | `let` gắn tên `final_snapshot` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 1057 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Err(error) =</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1058 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;store::write_run(&amp;self.app.db, self.account, &amp;final_snapshot).await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1059 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1060 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::warn!(run_id = %self.run_id, code = Failure::from(error).code, "Could not persist recovered sync snapshot");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 1061 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1062 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1063 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1064 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1065 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(error) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1066 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let failure = Failure::from(error);</code> | `let` gắn tên `failure` với kết quả biểu thức bên phải. |
| 1067 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let retry = failure.retryable &amp;&amp; attempt &lt; MAX_ATTEMPTS;</code> | `let` gắn tên `retry` với kết quả biểu thức bên phải. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 1068 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let delay = backoff(attempt);</code> | `let` gắn tên `delay` với kết quả biểu thức bên phải. |
| 1069 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !retry {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1070 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.db_blocked.store(true, Ordering::Relaxed);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1071 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut active = self.active.lock().unwrap();</code> | `let mut` gắn tên `active` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 1072 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if active.run.status.terminal() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1073 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;active.run.status = if active.run.saved &gt; 0 {</code> | Cập nhật `active.run.status` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 1074 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RunStatus::Partial</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1075 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1076 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RunStatus::Failed</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1077 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1078 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1079 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1080 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.add_issue(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1081 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step,</code> | Dùng `step` (bước cụ thể trong kế hoạch sync) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1082 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"persist-run",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1083 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Target::step(step),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1084 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failure,</code> | Dùng `failure` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1085 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if retry {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1086 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Retrying</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1087 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1088 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;IssueStatus::Blocked</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1089 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 1090 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;attempt,</code> | Dùng `attempt` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1091 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1,</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1092 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry.then(&#124;&#124; retry_at(delay)),</code> | || mở closure không nhận đối số. |
| 1093 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1094 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !retry {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1095 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1096 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1097 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sleep(delay).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1098 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1099 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1102 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
