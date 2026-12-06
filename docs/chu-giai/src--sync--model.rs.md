# Chú giải src/sync/model.rs

Mô hình dữ liệu sync, thứ tự các bước, phân loại đối tượng thử lại và quy đổi byte sang MB.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/sync/model.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, SecondsFormat, TimeZone, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 2 | <code>use regex::Regex;</code> | Đưa tên vào scope từ `regex`, module hoặc crate chỉ rõ trong đường dẫn. |
| 3 | <code>use serde::{Deserialize, Serialize, Serializer};</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 4 | <code>use serde_json::Value;</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 5 | <code>use std::{collections::HashSet, sync::OnceLock};</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 6 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 7 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 8 | <code>macro_rules! wire_enum {</code> | Khai báo macro khai triển cú pháp khi biên dịch. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;($name:ident { $($variant:ident =&gt; $value:literal),+ $(,)? }) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy`, `Debug`, `Deserialize`, `Eq`, `Hash`, `PartialEq`, `Serialize` cho kiểu kế tiếp. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pub(super) enum $name {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;$(#[serde(rename = $value)] $variant),+</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 14 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;impl $name {</code> | Bắt đầu khối impl cho `$name`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn name(self) -&gt; &amp;'static str {</code> | Khai báo hàm `name`. Phần sau -> là kiểu kết quả `&'static str` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self { $(Self::$variant =&gt; $value),+ }</code> | Phân nhánh theo pattern của giá trị. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 19 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn parse(value: &amp;str) -&gt; Option&lt;Self&gt; {</code> | Khai báo hàm `parse`. Phần sau -> là kiểu kết quả `Option<Self>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match value { $($value =&gt; Some(Self::$variant),)+ _ =&gt; None }</code> | Phân nhánh theo pattern của giá trị. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 25 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 26 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 27 | <code>wire_enum!(Job {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;RatingPlans =&gt; "ratingPlans",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;GroupSims =&gt; "groupSims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Sims =&gt; "sims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;MonthlyUsage =&gt; "monthlyUsage",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 32 | <code>});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 33 | <code>wire_enum!(StepId {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;RatingPlans =&gt; "ratingPlans",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;GroupSims =&gt; "groupSims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Sims =&gt; "sims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Members =&gt; "members",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;MasterUsage =&gt; "masterUsage",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SimUsage =&gt; "simUsage",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Finalize =&gt; "finalize",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 41 | <code>});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 42 | <code>wire_enum!(RunStatus {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Queued =&gt; "queued",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Running =&gt; "running",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Completed =&gt; "completed",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Partial =&gt; "partial",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Failed =&gt; "failed",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Interrupted =&gt; "interrupted",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 49 | <code>});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 50 | <code>wire_enum!(Source { Manual =&gt; "manual", Cron =&gt; "cron", Retry =&gt; "retry" });</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 51 | <code>wire_enum!(IssueStatus {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Retrying =&gt; "retrying",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Recovered =&gt; "recovered",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Failed =&gt; "failed",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Blocked =&gt; "blocked",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 56 | <code>});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 57 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 58 | <code>pub(super) const ALL_JOBS: [Job; 4] = [</code> | Khai báo `const` `ALL_JOBS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Job::RatingPlans,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Job::GroupSims,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Job::Sims,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Job::MonthlyUsage,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 63 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 64 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 65 | <code>impl Job {</code> | Bắt đầu khối impl cho `Job`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn legacy(self) -&gt; &amp;'static str {</code> | Khai báo hàm `legacy`. Phần sau -> là kiểu kết quả `&'static str` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::RatingPlans =&gt; "syncRatingPlans",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::GroupSims =&gt; "syncGroupSims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Sims =&gt; "syncSims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::MonthlyUsage =&gt; "syncMonthlyUsage",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 74 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 76 | <code>impl StepId {</code> | Bắt đầu khối impl cho `StepId`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn title(self) -&gt; &amp;'static str {</code> | Khai báo hàm `title`. Phần sau -> là kiểu kết quả `&'static str` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::RatingPlans =&gt; "Gói cước",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::GroupSims =&gt; "Nhóm thuê bao",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Sims =&gt; "SIM",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Members =&gt; "Thành viên nhóm",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::MasterUsage =&gt; "Dung lượng SIM chủ",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::SimUsage =&gt; "Dung lượng tháng SIM thường",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Finalize =&gt; "Cảnh báo và tổng hợp",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 88 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn job(self) -&gt; Job {</code> | Khai báo hàm `job`. Phần sau -> là kiểu kết quả `Job`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::RatingPlans =&gt; Job::RatingPlans,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::GroupSims =&gt; Job::GroupSims,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::MasterUsage &#124; Self::SimUsage =&gt; Job::MonthlyUsage,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Sims &#124; Self::Members &#124; Self::Finalize =&gt; Job::Sims,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 97 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn is_monthly(self) -&gt; bool {</code> | Khai báo hàm `is_monthly`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(self, Self::MasterUsage &#124; Self::SimUsage)</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 101 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 102 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 103 | <code>impl RunStatus {</code> | Bắt đầu khối impl cho `RunStatus`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn terminal(self) -&gt; bool {</code> | Khai báo hàm `terminal`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!matches!(self, Self::Queued &#124; Self::Running)</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 107 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 108 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 109 | <code>#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy`, `Debug`, `Deserialize`, `Eq`, `PartialEq`, `Serialize` cho kiểu kế tiếp. |
| 110 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 111 | <code>pub(super) enum StepState {</code> | Khai báo `enum` `StepState` để định nghĩa tập biến thể hữu hạn. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Queued,</code> | Dùng `Queued` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Running,</code> | Dùng `Running` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Completed,</code> | Dùng `Completed` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Partial,</code> | Dùng `Partial` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Failed,</code> | Dùng `Failed` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Skipped,</code> | Dùng `Skipped` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 118 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 119 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 120 | <code>impl StepState {</code> | Bắt đầu khối impl cho `StepState`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) const fn terminal(self) -&gt; bool {</code> | Khai báo hàm `terminal`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!matches!(self, Self::Queued &#124; Self::Running)</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 124 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 125 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 126 | <code>#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy`, `Debug`, `Default`, `Deserialize`, `Eq`, `PartialEq`, `Serialize` cho kiểu kế tiếp. |
| 127 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 128 | <code>pub(super) enum Mode {</code> | Khai báo `enum` `Mode` để định nghĩa tập biến thể hữu hạn. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[default]</code> | Thuộc tính điều khiển việc biên dịch hoặc bộ macro áp vào mục tiếp theo. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;All,</code> | Dùng `All` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Selected,</code> | Dùng `Selected` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Retry,</code> | Dùng `Retry` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 133 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 134 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 135 | <code>#[derive(Clone, Debug, Default, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Default`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 136 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 137 | <code>pub(super) struct Scope {</code> | Khai báo `struct` `Scope` để nhóm các trường hoặc phần tử thành một kiểu. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default)]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub mode: Mode,</code> | Trường hoặc tham số `mode` có kiểu `Mode`. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Vec::is_empty")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub identifiers: Vec&lt;String&gt;,</code> | Trường hoặc tham số `identifiers` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub source_run_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `source_run_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub target_count: Option&lt;usize&gt;,</code> | Trường hoặc tham số `target_count` có kiểu `Option<usize>` cho phép có dữ liệu hoặc None. |
| 146 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 147 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 148 | <code>#[derive(Default, Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Default`, `Deserialize` cho kiểu kế tiếp. |
| 149 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 150 | <code>pub(super) struct StartInput {</code> | Khai báo `struct` `StartInput` để nhóm các trường hoặc phần tử thành một kiểu. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub jobs: Option&lt;Vec&lt;Job&gt;&gt;,</code> | Trường hoặc tham số `jobs` có kiểu `Option<Vec<Job>>` cho phép có dữ liệu hoặc None. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub scope: Option&lt;StartScope&gt;,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Option<StartScope>` cho phép có dữ liệu hoặc None. |
| 153 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 154 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 155 | <code>#[derive(Deserialize)]</code> | Thuộc tính derive sinh phần cài các trait `Deserialize` cho kiểu kế tiếp. |
| 156 | <code>pub(super) struct StartScope {</code> | Khai báo `struct` `StartScope` để nhóm các trường hoặc phần tử thành một kiểu. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default)]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;mode: Mode,</code> | Trường hoặc tham số `mode` có kiểu `Mode`. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;identifiers: Option&lt;Vec&lt;String&gt;&gt;,</code> | Trường hoặc tham số `identifiers` có kiểu `Option<Vec<String>>` cho phép có dữ liệu hoặc None. |
| 160 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 161 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 162 | <code>impl StartInput {</code> | Bắt đầu khối impl cho `StartInput`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn validate(self) -&gt; Result&lt;(Vec&lt;Job&gt;, Scope), &amp;'static str&gt; {</code> | Khai báo hàm `validate`. Phần sau -> là kiểu kết quả `Result<(Vec<Job>, Scope), &'static str>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut jobs = self.jobs.unwrap_or_else(&#124;&#124; ALL_JOBS.to_vec());</code> | `let mut` gắn tên `jobs` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. || mở closure không nhận đối số. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if jobs.is_empty() &#124;&#124; jobs.len() &gt; ALL_JOBS.len() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err("Danh sách tác vụ không hợp lệ.");</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut seen = HashSet::new();</code> | `let mut` gắn tên `seen` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs.retain(&#124;job&#124; seen.insert(*job));</code> | Bỏ các phần tử không đáp ứng điều kiện. Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. |
| 170 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let Some(input) = self.scope else {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((jobs, Scope::default()));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut identifiers = input.identifiers.unwrap_or_default();</code> | `let mut` gắn tên `identifiers` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match input.mode {</code> | Phân nhánh theo pattern của giá trị. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Mode::All if identifiers.is_empty() =&gt; return Ok((jobs, Scope::default())),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Kiểm chuỗi hoặc collection rỗng. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Mode::All =&gt; return Err("Định danh SIM cần phạm vi được chọn."),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Mode::Retry =&gt; return Err("Phạm vi đồng bộ không hợp lệ."),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Mode::Selected =&gt; {}</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if identifiers.is_empty()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; identifiers.len() &gt; 100</code> | || mở closure không nhận đối số. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; identifiers</code> | || mở closure không nhận đối số. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;id&#124; !digits(id.strip_prefix('+').unwrap_or(id), 10, 15))</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Cặp dấu thẳng bao đối số của closure. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err("Chọn từ 1 đến 100 SĐT/IMSI hợp lệ.");</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for identifier in &amp;mut identifiers {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*identifier = normalize_identifier(identifier);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut seen = HashSet::new();</code> | `let mut` gắn tên `seen` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;identifiers.retain(&#124;identifier&#124; seen.insert(identifier.clone()));</code> | Bỏ các phần tử không đáp ứng điều kiện. Ghi mục mới theo khóa hoặc vị trí vào collection. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok((</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs,</code> | Dùng `jobs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;mode: Mode::Selected,</code> | Trường hoặc tham số `mode` có kiểu `Mode::Selected`. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;identifiers,</code> | Dùng `identifiers` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..Scope::default()</code> | Gọi phương thức `.Scope::default` trên giá trị của dòng trước trong chuỗi xử lý. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 203 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 204 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 205 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 206 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 207 | <code>pub(super) struct Step {</code> | Khai báo `struct` `Step` để nhóm các trường hoặc phần tử thành một kiểu. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub id: StepId,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `StepId`. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub title: String,</code> | Trường hoặc tham số `title` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub state: StepState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `StepState`. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub processed: i64,</code> | Trường hoặc tham số `processed` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub saved: i64,</code> | Trường hoặc tham số `saved` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub failed: i64,</code> | Trường hoặc tham số `failed` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub skipped: i64,</code> | Trường hoặc tham số `skipped` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub total: Option&lt;i64&gt;,</code> | Trường hoặc tham số `total` (tổng số bản ghi thỏa điều kiện) có kiểu `Option<i64>` cho phép có dữ liệu hoặc None. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub progress: String,</code> | Trường hoặc tham số `progress` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_optional_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub started_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `started_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_optional_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub finished_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `finished_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 221 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 222 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 223 | <code>pub(super) fn build_plan(jobs: &amp;[Job]) -&gt; Vec&lt;Step&gt; {</code> | Khai báo hàm `build_plan`. Phần sau -> là kiểu kết quả `Vec<Step>` là danh sách có thể tăng độ dài. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use StepId::*;</code> | Đưa tên vào scope từ `StepId`, module hoặc crate chỉ rõ trong đường dẫn. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sims = jobs.contains(&amp;Job::Sims) &#124;&#124; jobs.contains(&amp;Job::MonthlyUsage);</code> | `let` gắn tên `sims` (danh sách SIM phải thuộc cùng tenant) với kết quả biểu thức bên phải. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let steps = [</code> | `let` gắn tên `steps` với kết quả biểu thức bên phải. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(RatingPlans, sims &#124;&#124; jobs.contains(&amp;Job::RatingPlans)),</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(GroupSims, jobs.contains(&amp;Job::GroupSims)),</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Sims, sims),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Members, sims),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(MasterUsage, jobs.contains(&amp;Job::MonthlyUsage)),</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(SimUsage, jobs.contains(&amp;Job::MonthlyUsage)),</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(Finalize, sims),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;steps</code> | Dùng `steps` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;(_, include)&#124; *include)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(id, _)&#124; Step {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;title: id.title().into(),</code> | Gán `title` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state: StepState::Queued,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `StepState::Queued`. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;processed: 0,</code> | Gán `processed` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;saved: 0,</code> | Gán `saved` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failed: 0,</code> | Gán `failed` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;skipped: 0,</code> | Gán `skipped` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;total: None,</code> | Trường hoặc tham số `total` (tổng số bản ghi thỏa điều kiện) có kiểu `None`. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress: "Đang chờ".into(),</code> | Gán `progress` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;started_at: None,</code> | Trường hoặc tham số `started_at` có kiểu `None`. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;finished_at: None,</code> | Trường hoặc tham số `finished_at` có kiểu `None`. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 252 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 253 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 254 | <code>#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy`, `Debug`, `Deserialize`, `Eq`, `Hash`, `PartialEq`, `Serialize` cho kiểu kế tiếp. |
| 255 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 256 | <code>pub(super) enum TargetKind {</code> | Khai báo `enum` `TargetKind` để định nghĩa tập biến thể hữu hạn. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Sim,</code> | Dùng `Sim` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Identifier,</code> | Dùng `Identifier` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Group,</code> | Dùng `Group` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Page,</code> | Dùng `Page` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Step,</code> | Dùng `Step` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 262 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 263 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 264 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 265 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 266 | <code>pub(super) struct Target {</code> | Khai báo `struct` `Target` để nhóm các trường hoặc phần tử thành một kiểu. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub kind: TargetKind,</code> | Trường hoặc tham số `kind` có kiểu `TargetKind`. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub key: String,</code> | Trường hoặc tham số `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Vec::is_empty")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub identifiers: Vec&lt;String&gt;,</code> | Trường hoặc tham số `identifiers` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Vec::is_empty")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub msisdns: Vec&lt;String&gt;,</code> | Trường hoặc tham số `msisdns` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub group_id: Option&lt;String&gt;,</code> | Trường hoặc tham số `group_id` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub endpoint: Option&lt;String&gt;,</code> | Trường hoặc tham số `endpoint` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub page: Option&lt;u64&gt;,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `Option<u64>` cho phép có dữ liệu hoặc None. |
| 279 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 280 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 281 | <code>impl Target {</code> | Bắt đầu khối impl cho `Target`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn new(kind: TargetKind, key: impl Into&lt;String&gt;) -&gt; Self {</code> | Khai báo hàm `new`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;kind,</code> | Dùng `kind` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;key: key.into(),</code> | Gán `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;identifiers: Vec::new(),</code> | Trường hoặc tham số `identifiers` có kiểu `Vec::new()`. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;msisdns: Vec::new(),</code> | Trường hoặc tham số `msisdns` có kiểu `Vec::new()`. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;group_id: None,</code> | Trường hoặc tham số `group_id` có kiểu `None`. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;endpoint: None,</code> | Trường hoặc tham số `endpoint` có kiểu `None`. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;page: None,</code> | Trường hoặc tham số `page` (trang hiện tại của kết quả) có kiểu `None`. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 293 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn step(step: StepId) -&gt; Self {</code> | Khai báo hàm `step`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::new(TargetKind::Step, step.name())</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 297 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn sim(phone: &amp;str) -&gt; Self {</code> | Khai báo hàm `sim`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::new(TargetKind::Sim, phone)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 301 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn sanitized(mut self) -&gt; Self {</code> | Khai báo hàm `sanitized`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.key = truncate(&amp;safe_message(&amp;self.key), 256);</code> | Cập nhật `self.key` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.identifiers</code> | Dùng `self.identifiers` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.retain(&#124;id&#124; digits(id.strip_prefix('+').unwrap_or(id), 10, 15));</code> | Bỏ các phần tử không đáp ứng điều kiện. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Cặp dấu thẳng bao đối số của closure. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.msisdns.retain(&#124;phone&#124; digits(phone, 10, 15));</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.group_id = self.group_id.map(&#124;id&#124; truncate(&amp;safe_message(&amp;id), 100));</code> | Cập nhật `self.group_id` bằng toán tử `=` từ kết quả biểu thức bên phải. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.endpoint = self</code> | Cập nhật `self.endpoint` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.endpoint</code> | Gọi phương thức `endpoint` trên giá trị của dòng trước trong chuỗi xử lý. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;url&#124; truncate(&amp;safe_message(url.split('?').next().unwrap_or("")), 120));</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Tách chuỗi thành các phần theo dấu phân cách. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Cặp dấu thẳng bao đối số của closure. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self</code> | Dùng `self` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 313 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 314 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 315 | <code>#[derive(Clone, Debug, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Serialize` cho kiểu kế tiếp. |
| 316 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 317 | <code>pub(super) struct Issue {</code> | Khai báo `struct` `Issue` để nhóm các trường hoặc phần tử thành một kiểu. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub run_id: Uuid,</code> | Trường hoặc tham số `run_id` (UUID của lượt sync) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub step_id: StepId,</code> | Trường hoặc tham số `step_id` (tên định danh bước để ghi trạng thái và lỗi) có kiểu `StepId`. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub operation: String,</code> | Trường hoặc tham số `operation` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub target: Target,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Target`. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub code: String,</code> | Trường hoặc tham số `code` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub message: String,</code> | Trường hoặc tham số `message` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub http_status: Option&lt;i32&gt;,</code> | Trường hoặc tham số `http_status` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub attempt: i32,</code> | Trường hoặc tham số `attempt` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub max_attempts: i32,</code> | Trường hoặc tham số `max_attempts` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub status: IssueStatus,</code> | Trường hoặc tham số `status` có kiểu `IssueStatus`. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub retryable: bool,</code> | Trường hoặc tham số `retryable` có kiểu `bool`, giá trị đúng hoặc sai. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_optional_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub retry_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `retry_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub first_occurred_at: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `first_occurred_at` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub last_occurred_at: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `last_occurred_at` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_optional_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub resolved_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `resolved_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 338 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 339 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 340 | <code>impl Issue {</code> | Bắt đầu khối impl cho `Issue`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn visible(&amp;self, development: bool) -&gt; Self {</code> | Khai báo hàm `visible`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let source = match self.code.as_str() {</code> | `let` gắn tên `source` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"MONTH_CHANGED" &#124; "INVALID_INPUT" &#124; "AMBIGUOUS_IDENTIFIER" &#124; "IDENTIFIER_AMBIGUOUS" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Điều kiện đồng bộ"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"DATA_MISSING" &#124; "SOG_UNVERIFIED" =&gt; "Dữ liệu Vinaphone",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"NOT_FOUND" if self.http_status.is_none() =&gt; "Dữ liệu Vinaphone",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Kiểm tra Option đang vắng mặt. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"UPSTREAM_UNAVAILABLE"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; "UPSTREAM_FORBIDDEN"</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; "INVALID_REQUEST"</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; "NOT_FOUND"</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; "RATE_LIMITED"</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; "TOKEN_EXPIRED" =&gt; "API Vinaphone",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; "Server",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let detail = if development {</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;safe_message(&amp;self.message)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if self.status == IssueStatus::Recovered {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đã thử lại thành công.".into()</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("Đồng bộ gặp lỗi ({}).", self.code)</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message: format!("{source}: {detail}"),</code> | Gán `message` từ biểu thức bên phải trong struct hoặc tham số có tên. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..self.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 368 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 369 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 370 | <code>#[derive(Clone, Debug)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug` cho kiểu kế tiếp. |
| 371 | <code>pub(super) struct RetryTarget {</code> | Khai báo `struct` `RetryTarget` để nhóm các trường hoặc phần tử thành một kiểu. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub step_id: StepId,</code> | Trường hoặc tham số `step_id` (tên định danh bước để ghi trạng thái và lỗi) có kiểu `StepId`. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub operation: String,</code> | Trường hoặc tham số `operation` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub target: Target,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Target`. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub code: String,</code> | Trường hoặc tham số `code` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 376 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 377 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 378 | <code>impl RetryTarget {</code> | Bắt đầu khối impl cho `RetryTarget`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn usable(&amp;self, old_month: bool) -&gt; bool {</code> | Khai báo hàm `usable`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!matches!(</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.code.as_str(),</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INVALID_INPUT" &#124; "AMBIGUOUS_IDENTIFIER" &#124; "IDENTIFIER_AMBIGUOUS"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;) &amp;&amp; (!old_month &#124;&#124; !self.step_id.is_monthly())</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 385 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 386 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 387 | <code>#[derive(Clone, Debug, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Serialize` cho kiểu kế tiếp. |
| 388 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 389 | <code>pub(super) struct RetryPlan {</code> | Khai báo `struct` `RetryPlan` để nhóm các trường hoặc phần tử thành một kiểu. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub can_retry: bool,</code> | Trường hoặc tham số `can_retry` có kiểu `bool`, giá trị đúng hoặc sai. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub jobs: Vec&lt;Job&gt;,</code> | Trường hoặc tham số `jobs` có kiểu `Vec<Job>` là danh sách có thể tăng độ dài. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub scope: Scope,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Scope`. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub target_count: usize,</code> | Trường hoặc tham số `target_count` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub replay_steps: Vec&lt;StepId&gt;,</code> | Trường hoặc tham số `replay_steps` có kiểu `Vec<StepId>` là danh sách có thể tăng độ dài. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub reasons: Vec&lt;String&gt;,</code> | Trường hoặc tham số `reasons` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub month: String,</code> | Trường hoặc tham số `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub blocked_reasons: Vec&lt;String&gt;,</code> | Trường hoặc tham số `blocked_reasons` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 398 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 399 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 400 | <code>#[derive(Clone, Debug, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Serialize` cho kiểu kế tiếp. |
| 401 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 402 | <code>pub(super) struct Run {</code> | Khai báo `struct` `Run` để nhóm các trường hoặc phần tử thành một kiểu. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub source: Source,</code> | Trường hoặc tham số `source` có kiểu `Source`. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub status: RunStatus,</code> | Trường hoặc tham số `status` có kiểu `RunStatus`. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub jobs: Vec&lt;Job&gt;,</code> | Trường hoặc tham số `jobs` có kiểu `Vec<Job>` là danh sách có thể tăng độ dài. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub scope: Scope,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Scope`. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub month: String,</code> | Trường hoặc tham số `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub steps: Vec&lt;Step&gt;,</code> | Trường hoặc tham số `steps` có kiểu `Vec<Step>` là danh sách có thể tăng độ dài. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub progress_percent: i32,</code> | Trường hoặc tham số `progress_percent` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub revision: i32,</code> | Trường hoặc tham số `revision` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub created_at: DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `created_at` có kiểu `DateTime<Utc>`, thời điểm gắn múi giờ UTC. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_optional_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub started_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `started_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(serialize_with = "serialize_optional_at")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub finished_at: Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `finished_at` có kiểu `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub retry_of_run_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `retry_of_run_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub processed: i64,</code> | Trường hoặc tham số `processed` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub saved: i64,</code> | Trường hoặc tham số `saved` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub failed: i64,</code> | Trường hoặc tham số `failed` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub skipped: i64,</code> | Trường hoặc tham số `skipped` có kiểu `i64`, số nguyên có dấu 64 bit. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub issue_count: usize,</code> | Trường hoặc tham số `issue_count` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub issues: Vec&lt;Issue&gt;,</code> | Trường hoặc tham số `issues` có kiểu `Vec<Issue>` là danh sách có thể tăng độ dài. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(skip_serializing_if = "Option::is_none")]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub retry_plan: Option&lt;RetryPlan&gt;,</code> | Trường hoặc tham số `retry_plan` có kiểu `Option<RetryPlan>` cho phép có dữ liệu hoặc None. |
| 427 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 428 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 429 | <code>impl Run {</code> | Bắt đầu khối impl cho `Run`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn new(</code> | Khai báo hàm `new`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source: Source,</code> | Trường hoặc tham số `source` có kiểu `Source`. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs: Vec&lt;Job&gt;,</code> | Trường hoặc tham số `jobs` có kiểu `Vec<Job>` là danh sách có thể tăng độ dài. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scope: Scope,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Scope`. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_of: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `retry_of` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let created_at = Utc::now();</code> | `let` gắn tên `created_at` với kết quả biểu thức bên phải. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid::new_v4(),</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid::new_v4()`. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source,</code> | Dùng `source` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: RunStatus::Queued,</code> | Trường hoặc tham số `status` có kiểu `RunStatus::Queued`. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;steps: build_plan(&amp;jobs),</code> | Gán `steps` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs,</code> | Dùng `jobs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scope,</code> | Dùng `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;month: month_at(created_at),</code> | Gán `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;progress_percent: 0,</code> | Gán `progress_percent` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;revision: 1,</code> | Gán `revision` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;created_at,</code> | Dùng `created_at` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;started_at: None,</code> | Trường hoặc tham số `started_at` có kiểu `None`. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;finished_at: None,</code> | Trường hoặc tham số `finished_at` có kiểu `None`. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_of_run_id: retry_of,</code> | Gán `retry_of_run_id` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;processed: 0,</code> | Gán `processed` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;saved: 0,</code> | Gán `saved` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;failed: 0,</code> | Gán `failed` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;skipped: 0,</code> | Gán `skipped` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issue_count: 0,</code> | Gán `issue_count` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues: Vec::new(),</code> | Trường hoặc tham số `issues` có kiểu `Vec::new()`. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;retry_plan: None,</code> | Trường hoặc tham số `retry_plan` có kiểu `None`. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 460 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn recount(&amp;mut self) {</code> | Khai báo hàm `recount`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.processed = self.steps.iter().map(&#124;step&#124; step.processed).sum();</code> | Cập nhật `self.processed` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.saved = self.steps.iter().map(&#124;step&#124; step.saved).sum();</code> | Cập nhật `self.saved` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.failed = self.steps.iter().map(&#124;step&#124; step.failed).sum();</code> | Cập nhật `self.failed` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.skipped = self.steps.iter().map(&#124;step&#124; step.skipped).sum();</code> | Cập nhật `self.skipped` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let complete = self</code> | `let` gắn tên `complete` với kết quả biểu thức bên phải. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;step&#124; step.state.terminal())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.count();</code> | Gọi phương thức `count` trên giá trị của dòng trước trong chuỗi xử lý. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let fraction = self</code> | `let` gắn tên `fraction` với kết quả biểu thức bên phải. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.steps</code> | Gọi phương thức `steps` trên giá trị của dòng trước trong chuỗi xử lý. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;step&#124; step.state == StepState::Running)</code> | Cặp dấu thẳng bao đối số của closure. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;step&#124; {</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.total</code> | Dùng `step.total` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;total&#124; *total &gt; 0)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;total&#124; (step.processed as f64 / total as f64).min(0.99))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Toán tử as chuyển kiểu số tường minh. Cặp dấu thẳng bao đối số của closure. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or(0.0);</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 481 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.progress_percent = if self.status.terminal() {</code> | Cập nhật `self.progress_percent` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 482 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;100</code> | Dùng `100` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 484 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.progress_percent</code> | Dùng `self.progress_percent` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 485 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.max((100.0 * (complete as f64 + fraction) / self.steps.len().max(1) as f64) as i32)</code> | Toán tử as chuyển kiểu số tường minh. |
| 486 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.min(99)</code> | Gọi phương thức `min` trên giá trị của dòng trước trong chuỗi xử lý. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 488 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 489 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn visible(&amp;self, development: bool) -&gt; Self {</code> | Khai báo hàm `visible`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues: self</code> | Gán `issues` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.issues</code> | Gọi phương thức `issues` trên giá trị của dòng trước trong chuỗi xử lý. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;issue&#124; issue.visible(development))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 496 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect(),</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 497 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..self.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 500 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 501 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 502 | <code>pub(super) fn make_retry_plan(run: &amp;Run, targets: &amp;[RetryTarget], month: String) -&gt; RetryPlan {</code> | Khai báo hàm `make_retry_plan`. Phần sau -> là kiểu kết quả `RetryPlan`. Chọn đối tượng và bước cần chạy lại từ lỗi, phạm vi và tháng. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut blocked_reasons = Vec::new();</code> | `let mut` gắn tên `blocked_reasons` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut reasons = Vec::new();</code> | `let mut` gắn tên `reasons` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut replay_steps = Vec::new();</code> | `let mut` gắn tên `replay_steps` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut jobs = Vec::new();</code> | `let mut` gắn tên `jobs` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let old_month = run.month != month;</code> | `let` gắn tên `old_month` với kết quả biểu thức bên phải. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let usable: Vec&lt;_&gt; = targets</code> | `let` gắn tên `usable` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;target&#124; target.usable(old_month))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if old_month &amp;&amp; run.jobs.contains(&amp;Job::MonthlyUsage) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;blocked_reasons.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không thể lấy lại dung lượng tháng {}; lượt mới chỉ có dữ liệu tháng {}.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;run.month, month</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for target in &amp;usable {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;push_unique(&amp;mut jobs, target.step_id.job());</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if matches!(target.target.kind, TargetKind::Page &#124; TargetKind::Step) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;push_unique(&amp;mut replay_steps, target.step_id);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 524 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !old_month</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 525 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; run.jobs.contains(&amp;Job::MonthlyUsage)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 526 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; usable</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;target&#124; matches!(target.step_id, StepId::Sims &#124; StepId::Members))</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. Cặp dấu thẳng bao đối số của closure. |
| 529 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;push_unique(&amp;mut jobs, Job::MonthlyUsage);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 532 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if run.status == RunStatus::Interrupted {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 533 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for step in &amp;run.steps {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 534 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if step.state != StepState::Completed &amp;&amp; (!old_month &#124;&#124; !step.id.is_monthly()) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;push_unique(&amp;mut replay_steps, step.id);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;push_unique(&amp;mut jobs, step.id.job());</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 539 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 540 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !replay_steps.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reasons.push("Chạy lại các bước chưa hoàn tất trong phạm vi gốc; một số bản ghi đã lưu có thể được cập nhật lại từ nguồn mới.".into());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if old_month &amp;&amp; jobs.contains(&amp;Job::Sims) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reasons.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Lịch sử dung lượng mới của bước SIM thuộc tháng {month}, không thay đổi lịch sử tháng cũ."</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !run.status.terminal() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;blocked_reasons.push("Lượt này vẫn đang chạy.".into());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if jobs.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;blocked_reasons.push("Không có phần lỗi phù hợp để thử lại.".into());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let target_count = usable.len();</code> | `let` gắn tên `target_count` với kết quả biểu thức bên phải. |
| 555 | <code>&nbsp;&nbsp;&nbsp;&nbsp;RetryPlan {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 556 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;can_retry: !jobs.is_empty() &amp;&amp; run.status.terminal(),</code> | Gán `can_retry` từ biểu thức bên phải trong struct hoặc tham số có tên. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 557 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs,</code> | Dùng `jobs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scope: Scope {</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Scope {`. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;mode: Mode::Retry,</code> | Trường hoặc tham số `mode` có kiểu `Mode::Retry`. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source_run_id: Some(run.id),</code> | Trường hoặc tham số `source_run_id` có kiểu `Some(run.id)`. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target_count: Some(target_count),</code> | Trường hoặc tham số `target_count` có kiểu `Some(target_count)`. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;..Scope::default()</code> | Gọi phương thức `.Scope::default` trên giá trị của dòng trước trong chuỗi xử lý. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target_count,</code> | Dùng `target_count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;replay_steps,</code> | Dùng `replay_steps` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reasons,</code> | Dùng `reasons` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;month,</code> | Dùng `month` (tháng hiện tại hoặc được yêu cầu, định dạng YYYY-MM) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;blocked_reasons,</code> | Dùng `blocked_reasons` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 570 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 571 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 572 | <code>pub(super) fn push_unique&lt;T: PartialEq&gt;(values: &amp;mut Vec&lt;T&gt;, value: T) {</code> | Khai báo hàm `push_unique`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !values.contains(&amp;value) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 574 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;values.push(value);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 576 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 577 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 578 | <code>pub(super) fn digits(value: &amp;str, min: usize, max: usize) -&gt; bool {</code> | Khai báo hàm `digits`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 579 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(min..=max).contains(&amp;value.len()) &amp;&amp; value.bytes().all(&#124;byte&#124; byte.is_ascii_digit())</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 580 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 581 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 582 | <code>pub(super) fn normalize_identifier(value: &amp;str) -&gt; String {</code> | Khai báo hàm `normalize_identifier`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 583 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let raw = value.trim().trim_start_matches('+');</code> | `let` gắn tên `raw` với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 584 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(suffix) = raw.strip_prefix('0').filter(&#124;suffix&#124; digits(suffix, 9, 10)) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 585 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("84{suffix}")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 586 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 587 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;raw.into()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 588 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 589 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 590 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 591 | <code>fn vietnam_offset() -&gt; FixedOffset {</code> | Khai báo hàm `vietnam_offset`. Phần sau -> là kiểu kết quả `FixedOffset`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 592 | <code>&nbsp;&nbsp;&nbsp;&nbsp;FixedOffset::east_opt(7 * 3600).expect("UTC+07 is a valid offset")</code> | Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 593 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 594 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 595 | <code>pub(super) fn month_at(at: DateTime&lt;Utc&gt;) -&gt; String {</code> | Khai báo hàm `month_at`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 596 | <code>&nbsp;&nbsp;&nbsp;&nbsp;at.with_timezone(&amp;vietnam_offset())</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 597 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.format("%Y-%m")</code> | Gọi phương thức `format` trên giá trị của dòng trước trong chuỗi xử lý. |
| 598 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_string()</code> | Tạo String từ dạng hiển thị của giá trị. |
| 599 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 600 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 601 | <code>pub(super) fn current_month() -&gt; String {</code> | Khai báo hàm `current_month`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 602 | <code>&nbsp;&nbsp;&nbsp;&nbsp;month_at(Utc::now())</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 603 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 604 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 605 | <code>pub(super) fn filter_date(value: &amp;str, end: bool) -&gt; Option&lt;DateTime&lt;Utc&gt;&gt; {</code> | Khai báo hàm `filter_date`. Phần sau -> là kiểu kết quả `Option<DateTime<Utc>>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 606 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if value.len() == 10</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 607 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d")</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 608 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 609 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let local = if end {</code> | `let` gắn tên `local` với kết quả biểu thức bên phải. |
| 610 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;date.and_hms_milli_opt(23, 59, 59, 999)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 611 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 612 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;date.and_hms_opt(0, 0, 0)?</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 613 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 614 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return vietnam_offset()</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 615 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.from_local_datetime(&amp;local)</code> | Gọi phương thức `from_local_datetime` trên giá trị của dòng trước trong chuỗi xử lý. |
| 616 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.single()</code> | Gọi phương thức `single` trên giá trị của dòng trước trong chuỗi xử lý. |
| 617 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;at&#124; at.to_utc());</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 618 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 619 | <code>&nbsp;&nbsp;&nbsp;&nbsp;DateTime::parse_from_rfc3339(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 620 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;at&#124; at.to_utc())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 621 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok()</code> | Gọi phương thức `ok` trên giá trị của dòng trước trong chuỗi xử lý. |
| 622 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_else(&#124;&#124; value.parse::&lt;NaiveDateTime&gt;().ok().map(&#124;at&#124; at.and_utc()))</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 623 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 624 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 625 | <code>pub(super) fn timestamp(at: DateTime&lt;Utc&gt;) -&gt; String {</code> | Khai báo hàm `timestamp`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 626 | <code>&nbsp;&nbsp;&nbsp;&nbsp;at.to_rfc3339_opts(SecondsFormat::Millis, true)</code> | Định dạng thời điểm RFC 3339 với độ chính xác và dấu UTC đã chọn. |
| 627 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 628 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 629 | <code>pub(super) fn serialize_at&lt;S: Serializer&gt;(</code> | Khai báo hàm `serialize_at`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 630 | <code>&nbsp;&nbsp;&nbsp;&nbsp;at: &amp;DateTime&lt;Utc&gt;,</code> | Trường hoặc tham số `at` có kiểu `&DateTime<Utc>` là tham chiếu mượn để đọc. |
| 631 | <code>&nbsp;&nbsp;&nbsp;&nbsp;serializer: S,</code> | Trường hoặc tham số `serializer` có kiểu `S`. |
| 632 | <code>) -&gt; Result&lt;S::Ok, S::Error&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 633 | <code>&nbsp;&nbsp;&nbsp;&nbsp;serializer.serialize_str(&amp;timestamp(*at))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 634 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 635 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 636 | <code>pub(super) fn serialize_optional_at&lt;S: Serializer&gt;(</code> | Khai báo hàm `serialize_optional_at`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 637 | <code>&nbsp;&nbsp;&nbsp;&nbsp;at: &amp;Option&lt;DateTime&lt;Utc&gt;&gt;,</code> | Trường hoặc tham số `at` có kiểu `&Option<DateTime<Utc>>` là tham chiếu mượn để đọc. |
| 638 | <code>&nbsp;&nbsp;&nbsp;&nbsp;serializer: S,</code> | Trường hoặc tham số `serializer` có kiểu `S`. |
| 639 | <code>) -&gt; Result&lt;S::Ok, S::Error&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 640 | <code>&nbsp;&nbsp;&nbsp;&nbsp;at.map(timestamp).serialize(serializer)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 641 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 642 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 643 | <code>pub(super) fn truncate(value: &amp;str, max: usize) -&gt; String {</code> | Khai báo hàm `truncate`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 644 | <code>&nbsp;&nbsp;&nbsp;&nbsp;value.chars().take(max).collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 645 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 646 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 647 | <code>pub(super) fn safe_message(value: &amp;str) -&gt; String {</code> | Khai báo hàm `safe_message`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 648 | <code>&nbsp;&nbsp;&nbsp;&nbsp;static FILTERS: OnceLock&lt;[Regex; 3]&gt; = OnceLock::new();</code> | Khai báo `static` `FILTERS` để giữ một giá trị tồn tại trong toàn thời gian chạy. |
| 649 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let [bearer, token, assignment] = FILTERS.get_or_init(&#124;&#124; {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. || mở closure không nhận đối số. |
| 650 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;[</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 651 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Regex::new(r#"(?i)Bearer\s+[^\s"',;]+"#).unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 652 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Regex::new(r"\beyJ[\w-]+\.[\w-]+\.[\w-]+\b").unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 653 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Regex::new(r#"(?i)((?:password&#124;secret&#124;api[_-]?key&#124;access[_-]?token&#124;id[_-]?token&#124;refresh[_-]?token&#124;token&#124;authorization)["']?\s*[:=]\s*["']?)[^\s"',;&amp;]+"#).unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 654 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 655 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 656 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let value = bearer.replace_all(value, "Bearer [redacted]");</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. |
| 657 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let value = token.replace_all(&amp;value, "[redacted]");</code> | `let` gắn tên `value` (giá trị hiện tại đang được kiểm kiểu hoặc chuyển đổi) với kết quả biểu thức bên phải. |
| 658 | <code>&nbsp;&nbsp;&nbsp;&nbsp;truncate(&amp;assignment.replace_all(&amp;value, "1[redacted]"), 1000)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 659 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 660 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 661 | <code>pub(super) fn bytes_to_mb(value: &amp;Value) -&gt; Option&lt;f64&gt; {</code> | Khai báo hàm `bytes_to_mb`. Phần sau -> là kiểu kết quả `Option<f64>` cho phép có dữ liệu hoặc None. Chuyển bộ đếm byte hợp lệ thành MB, giữ phần thập phân. |
| 662 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let bytes = match value {</code> | `let` gắn tên `bytes` với kết quả biểu thức bên phải. |
| 663 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Number(number) =&gt; number.as_f64()?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Đọc số JSON với kiểu thực độ chính xác kép. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 664 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::String(text) if digits(text.trim(), 1, usize::MAX) =&gt; text.trim().parse().ok()?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 665 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; return None,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 666 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 667 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !(0.0..=9_007_199_254_740_991.0).contains(&amp;bytes) &#124;&#124; bytes.fract() != 0.0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 668 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 669 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 670 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Some(((bytes / 1_048_576.0) * 100.0).round() / 100.0)</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 671 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 672 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 673 | <code>pub(super) fn valid_mb(value: &amp;Value) -&gt; Option&lt;f64&gt; {</code> | Khai báo hàm `valid_mb`. Phần sau -> là kiểu kết quả `Option<f64>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 674 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mb = match value {</code> | `let` gắn tên `mb` với kết quả biểu thức bên phải. |
| 675 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Number(number) =&gt; number.as_f64()?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Đọc số JSON với kiểu thực độ chính xác kép. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 676 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::String(text) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 677 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let text = text.trim();</code> | `let` gắn tên `text` với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 678 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (whole, decimals) = text.split_once('.').unwrap_or((text, "0"));</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tách chuỗi tối đa một lần và trả None nếu thiếu dấu phân cách. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 679 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !digits(whole, 1, usize::MAX) &#124;&#124; !digits(decimals, 1, usize::MAX) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 680 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return None;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 681 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 682 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;text.parse().ok()?</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 683 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 684 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; return None,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 685 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 686 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rounded = (mb * 100.0).round() / 100.0;</code> | `let` gắn tên `rounded` với kết quả biểu thức bên phải. |
| 687 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(rounded.is_finite() &amp;&amp; mb &gt;= 0.0).then_some(rounded)</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 688 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
