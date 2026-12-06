# Chú giải src/ai/domain.rs

Định nghĩa lệnh nghiệp vụ cho AI, phân giải mục tiêu và tính preview hoặc thực hiện thay đổi.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/ai/domain.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::{</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;collections::{BTreeSet, HashSet},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::LazyLock,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 6 | <code>use axum::http::StatusCode;</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 7 | <code>use regex::Regex;</code> | Đưa tên vào scope từ `regex`, module hoặc crate chỉ rõ trong đường dẫn. |
| 8 | <code>use serde::{Deserialize, Serialize};</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 9 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 10 | <code>use sha2::{Digest, Sha256};</code> | Đưa tên vào scope từ `sha2`, module hoặc crate chỉ rõ trong đường dẫn. |
| 11 | <code>use sqlx::{PgConnection, Postgres, QueryBuilder, Row};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 12 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 13 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 14 | <code>use super::{</code> | Đưa tên vào scope từ `super`, module cha. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Context, imports, iso,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resources::{self, Resource, Work},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 17 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 18 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 21 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 22 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 23 | <code>const WRITE_LIMIT: usize = 500;</code> | Khai báo `const` `WRITE_LIMIT` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 24 | <code>const EXPORT_LIMIT: usize = 10_000;</code> | Khai báo `const` `EXPORT_LIMIT` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 25 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 26 | <code>const ID_COLUMNS: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `ID_COLUMNS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("phoneNumber", "Số điện thoại"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("imsi", "IMSI"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("internalImsi", "IMSI nội bộ"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 30 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 31 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 32 | <code>pub(super) const EXPORT_COLUMNS: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `EXPORT_COLUMNS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("phone", "Số điện thoại"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("imsi", "IMSI"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("internalImsi", "IMSI nội bộ"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("simCode", "Mã SIM"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("groupName", "Nhóm thuê bao"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("simGroups", "Nhóm nội bộ"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contract", "Mã hợp đồng"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlan", "Gói cước"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("usedMB", "Dung lượng đã dùng (MB)"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("activated", "Ngày sử dụng đầu tiên"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("vinaphoneActivatedAt", "Ngày kích hoạt Vinaphone"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("vinaphoneStatus", "Trạng thái Vinaphone"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("status", "Trạng thái nội bộ"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogMembership", "Loại gói cước"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogMembers", "Thuê bao thành viên"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("note", "Ghi chú"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 49 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 50 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 51 | <code>pub(super) fn columns(items: &amp;[(&amp;str, &amp;str)]) -&gt; Value {</code> | Khai báo hàm `columns`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Value::Array(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;items</code> | Dùng `items` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(key, label)&#124; json!({"key":key,"label":label}))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect(),</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 60 | <code>#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy`, `Debug`, `Deserialize`, `Eq`, `PartialEq`, `Serialize` cho kiểu kế tiếp. |
| 61 | <code>#[serde(rename_all = "snake_case")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 62 | <code>pub(super) enum Operation {</code> | Khai báo `enum` `Operation` để định nghĩa tập biến thể hữu hạn. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CreateGroup,</code> | Dùng `CreateGroup` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;UpdateGroup,</code> | Dùng `UpdateGroup` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;DeleteGroup,</code> | Dùng `DeleteGroup` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AddGroupSims,</code> | Dùng `AddGroupSims` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;RemoveGroupSims,</code> | Dùng `RemoveGroupSims` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;CreateSimCode,</code> | Dùng `CreateSimCode` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;UpdateSimCode,</code> | Dùng `UpdateSimCode` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;DeleteSimCode,</code> | Dùng `DeleteSimCode` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AssignSimCode,</code> | Dùng `AssignSimCode` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;UnassignSimCode,</code> | Dùng `UnassignSimCode` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SetSimStatus,</code> | Dùng `SetSimStatus` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ExportSims,</code> | Dùng `ExportSims` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 75 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 77 | <code>impl Operation {</code> | Bắt đầu khối impl cho `Operation`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn key(self) -&gt; &amp;'static str {</code> | Khai báo hàm `key`. Phần sau -> là kiểu kết quả `&'static str` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;use Operation::*;</code> | Đưa tên vào scope từ `Operation`, module hoặc crate chỉ rõ trong đường dẫn. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CreateGroup =&gt; "create_group",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UpdateGroup =&gt; "update_group",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DeleteGroup =&gt; "delete_group",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AddGroupSims =&gt; "add_group_sims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RemoveGroupSims =&gt; "remove_group_sims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CreateSimCode =&gt; "create_sim_code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UpdateSimCode =&gt; "update_sim_code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DeleteSimCode =&gt; "delete_sim_code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AssignSimCode =&gt; "assign_sim_code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UnassignSimCode =&gt; "unassign_sim_code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SetSimStatus =&gt; "set_sim_status",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ExportSims =&gt; "export_sims",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 95 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn title(self) -&gt; &amp;'static str {</code> | Khai báo hàm `title`. Phần sau -> là kiểu kết quả `&'static str` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;use Operation::*;</code> | Đưa tên vào scope từ `Operation`, module hoặc crate chỉ rõ trong đường dẫn. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CreateGroup =&gt; "Tạo nhóm nội bộ",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UpdateGroup =&gt; "Sửa nhóm nội bộ",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DeleteGroup =&gt; "Xóa nhóm nội bộ",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AddGroupSims =&gt; "Thêm SIM vào nhóm",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RemoveGroupSims =&gt; "Gỡ SIM khỏi nhóm",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CreateSimCode =&gt; "Tạo mã SIM",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UpdateSimCode =&gt; "Sửa mã SIM",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DeleteSimCode =&gt; "Xóa mã SIM",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AssignSimCode =&gt; "Gán mã SIM",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UnassignSimCode =&gt; "Gỡ mã SIM",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SetSimStatus =&gt; "Đổi trạng thái quản lý nội bộ",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ExportSims =&gt; "Xuất Excel",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 113 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn group(self) -&gt; bool {</code> | Khai báo hàm `group`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self,</code> | Dùng `self` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::CreateGroup</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::UpdateGroup</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::DeleteGroup</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::AddGroupSims</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::RemoveGroupSims</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 124 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn resource(self) -&gt; Resource {</code> | Khai báo hàm `resource`. Phần sau -> là kiểu kết quả `Resource`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.group() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Resource::Groups</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Resource::SimCodes</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn create(self) -&gt; bool {</code> | Khai báo hàm `create`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(self, Self::CreateGroup &#124; Self::CreateSimCode)</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn update(self) -&gt; bool {</code> | Khai báo hàm `update`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(self, Self::UpdateGroup &#124; Self::UpdateSimCode)</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn needs_target(self) -&gt; bool {</code> | Khai báo hàm `needs_target`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!self.create() &amp;&amp; !matches!(self, Self::SetSimStatus &#124; Self::ExportSims)</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn needs_sims(self) -&gt; bool {</code> | Khai báo hàm `needs_sims`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self,</code> | Dùng `self` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::AddGroupSims</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::RemoveGroupSims</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::AssignSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::UnassignSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::SetSimStatus</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn code_state(self) -&gt; bool {</code> | Khai báo hàm `code_state`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches!(</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self,</code> | Dùng `self` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::AssignSimCode</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::UnassignSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::CreateSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::UpdateSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124; Self::DeleteSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 161 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 162 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 163 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 164 | <code>#[serde(</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tag = "type",</code> | Cập nhật `tag` (thẻ xác thực của bản mã) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rename_all = "camelCase",</code> | Cập nhật `rename_all` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rename_all_fields = "camelCase",</code> | Cập nhật `rename_all_fields` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;deny_unknown_fields</code> | Dùng `deny_unknown_fields` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 169 | <code>)]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 170 | <code>enum Scope {</code> | Khai báo `enum` `Scope` để định nghĩa tập biến thể hữu hạn. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;All,</code> | Dùng `All` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Group { target: String },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SimCode { target: String },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Identifiers { identifiers: Vec&lt;String&gt; },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Filters { filters: ExportFilters },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Import { import_id: Uuid },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 177 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 178 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 179 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 180 | <code>#[serde(</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tag = "type",</code> | Cập nhật `tag` (thẻ xác thực của bản mã) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rename_all = "camelCase",</code> | Cập nhật `rename_all` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rename_all_fields = "camelCase",</code> | Cập nhật `rename_all_fields` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;deny_unknown_fields</code> | Dùng `deny_unknown_fields` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 185 | <code>)]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 186 | <code>enum Selection {</code> | Khai báo `enum` `Selection` để định nghĩa tập biến thể hữu hạn. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Group { target: String },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Import { import_id: Uuid },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 189 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 190 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 191 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 192 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 193 | <code>struct ExportFilters {</code> | Khai báo `struct` `ExportFilters` để nhóm các trường hoặc phần tử thành một kiểu. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;i32&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_status: Option&lt;i32&gt;,</code> | Trường hoặc tham số `vinaphone_status` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;product_code: Option&lt;String&gt;,</code> | Trường hoặc tham số `product_code` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;contract_code: Option&lt;String&gt;,</code> | Trường hoặc tham số `contract_code` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rating_plan_id: Option&lt;i32&gt;,</code> | Trường hoặc tham số `rating_plan_id` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim_type: Option&lt;i32&gt;,</code> | Trường hoặc tham số `sim_type` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;system_status: Option&lt;String&gt;,</code> | Trường hoặc tham số `system_status` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sog_is_owner: Option&lt;bool&gt;,</code> | Trường hoặc tham số `sog_is_owner` có kiểu `Option<bool>` cho phép có dữ liệu hoặc None. |
| 210 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 211 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 212 | <code>impl ExportFilters {</code> | Bắt đầu khối impl cho `ExportFilters`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn valid(&amp;self) -&gt; bool {</code> | Khai báo hàm `valid`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.status.is_none_or(&#124;status&#124; (1..=8).contains(&amp;status))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.vinaphone_status</code> | Gọi phương thức `vinaphone_status` trên giá trị của dòng trước trong chuỗi xử lý. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none_or(&#124;status&#124; (0..=100).contains(&amp;status))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.sim_type</code> | Gọi phương thức `sim_type` trên giá trị của dòng trước trong chuỗi xử lý. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none_or(&#124;sim_type&#124; [0, 1].contains(&amp;sim_type))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self.rating_plan_id.is_none_or(&#124;id&#124; id &gt; 0)</code> | Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; [&amp;self.product_code, &amp;self.contract_code, &amp;self.system_status]</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.all(&#124;text&#124; valid_text(text, 200))</code> | Cặp dấu thẳng bao đối số của closure. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; json!(self)</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_object()</code> | Kiểm JSON là object và mượn bảng trường. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;value&#124; !value.is_empty())</code> | Kiểm điều kiện chỉ khi Option chứa Some. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 230 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 231 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 232 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 233 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 234 | <code>pub(super) struct Command {</code> | Khai báo `struct` `Command` để nhóm các trường hoặc phần tử thành một kiểu. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) operation: Operation,</code> | Trường hoặc tham số `operation` có kiểu `Operation`. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) name: Option&lt;String&gt;,</code> | Trường hoặc tham số `name` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) target: Option&lt;String&gt;,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;description: Option&lt;String&gt;,</code> | Trường hoặc tham số `description` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;identifiers: Option&lt;Vec&lt;String&gt;&gt;,</code> | Trường hoặc tham số `identifiers` có kiểu `Option<Vec<String>>` cho phép có dữ liệu hoặc None. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;selection: Option&lt;Selection&gt;,</code> | Trường hoặc tham số `selection` có kiểu `Option<Selection>` cho phép có dữ liệu hoặc None. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;i32&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;scope: Option&lt;Scope&gt;,</code> | Trường hoặc tham số `scope` (phạm vi SIM hay nhóm dữ liệu cần xét) có kiểu `Option<Scope>` cho phép có dữ liệu hoặc None. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;columns: Option&lt;Vec&lt;String&gt;&gt;,</code> | Trường hoặc tham số `columns` có kiểu `Option<Vec<String>>` cho phép có dữ liệu hoặc None. |
| 252 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 253 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 254 | <code>fn valid_text(value: &amp;str, max: usize) -&gt; bool {</code> | Khai báo hàm `valid_text`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;!value.trim().is_empty() &amp;&amp; value.encode_utf16().count() &lt;= max</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 256 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 257 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 258 | <code>fn identifiers_valid(data: &amp;[String], max: usize) -&gt; bool {</code> | Khai báo hàm `identifiers_valid`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;!data.is_empty() &amp;&amp; data.len() &lt;= max &amp;&amp; data.iter().all(&#124;value&#124; valid_text(value, 50))</code> | Kiểm chuỗi hoặc collection rỗng. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 260 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 261 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 262 | <code>pub(super) fn reject_null_fields(value: &amp;Value) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `reject_null_fields`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(fields) = value.as_object() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Kiểm JSON là object và mượn bảng trường. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for value in fields.values() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if value.is_null() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Tham số không được để trống"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reject_null_fields(value)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(items) = value.as_array() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Kiểm JSON là mảng và mượn danh sách phần tử. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for value in items {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reject_null_fields(value)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 277 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 278 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 279 | <code>impl Command {</code> | Bắt đầu khối impl cho `Command`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn parse(value: Value) -&gt; ApiResult&lt;Self&gt; {</code> | Khai báo hàm `parse`. Phần sau -> là kiểu kết quả `ApiResult<Self>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reject_null_fields(&amp;value)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut command: Self = serde_json::from_value(value).map_err(&#124;_&#124; invalid_command())?;</code> | `let mut` gắn tên `command` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Self`. Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for value in [&amp;mut command.name, &amp;mut command.target]</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*value = value.trim().to_owned();</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(identifiers) = &amp;mut command.identifiers {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;identifiers</code> | Dùng `identifiers` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter_mut()</code> | Gọi phương thức `iter_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.for_each(&#124;text&#124; *text = text.trim().to_owned());</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Cặp dấu thẳng bao đối số của closure. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(Selection::Group { target }) = &amp;mut command.selection {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*target = target.trim().to_owned();</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match &amp;mut command.scope {</code> | Phân nhánh theo pattern của giá trị. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Group { target } &#124; Scope::SimCode { target }) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*target = target.trim().to_owned()</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Identifiers { identifiers }) =&gt; identifiers</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter_mut()</code> | Gọi phương thức `iter_mut` trên giá trị của dòng trước trong chuỗi xử lý. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.for_each(&#124;text&#124; *text = text.trim().to_owned()),</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Cặp dấu thẳng bao đối số của closure. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Filters { filters }) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for text in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut filters.product_code,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut filters.contract_code,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut filters.system_status,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*text = text.trim().to_owned();</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; {}</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(command)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 321 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn validate(&amp;self) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `validate`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let op = self.operation;</code> | `let` gắn tên `op` với kết quả biểu thức bên phải. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.target.is_some() != op.needs_target()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self</code> | || mở closure không nhận đối số. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.target</code> | Gọi phương thức `target` trên giá trị của dòng trước trong chuỗi xử lý. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;target&#124; !valid_text(target, 200))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.name.as_ref().is_some_and(&#124;name&#124; {</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!(op.create() &#124;&#124; op.update())</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !valid_text(name, if op.group() { 100 } else { 50 })</code> | || mở closure không nhận đối số. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.description.as_ref().is_some_and(&#124;description&#124; {</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!(op.create() &#124;&#124; op.update()) &#124;&#124; description.encode_utf16().count() &gt; 4000</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; op.create() &amp;&amp; self.name.is_none()</code> | Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; op.update() &amp;&amp; self.name.is_none() &amp;&amp; self.description.is_none()</code> | Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.status.is_some() != (op == Operation::SetSimStatus)</code> | Kiểm tra Option có chứa giá trị. || mở closure không nhận đối số. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.status.is_some_and(&#124;status&#124; !(1..=8).contains(&amp;status))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.selection.is_some() &amp;&amp; self.identifiers.is_some()</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; op.needs_sims() &amp;&amp; self.selection.is_none() &amp;&amp; self.identifiers.is_none()</code> | Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !(op.needs_sims() &#124;&#124; op.create())</code> | || mở closure không nhận đối số. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; (self.selection.is_some() &#124;&#124; self.identifiers.is_some())</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self</code> | || mở closure không nhận đối số. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.identifiers</code> | Gọi phương thức `identifiers` trên giá trị của dòng trước trong chuỗi xử lý. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;ids&#124; !identifiers_valid(ids, 1000))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; matches!(&amp;self.selection, Some(Selection::Group { target }) if !valid_text(target, 200))</code> | Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. || mở closure không nhận đối số. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.columns.is_some() != (op == Operation::ExportSims)</code> | Kiểm tra Option có chứa giá trị. || mở closure không nhận đối số. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.scope.is_some() != (op == Operation::ExportSims)</code> | Kiểm tra Option có chứa giá trị. || mở closure không nhận đối số. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(invalid_command());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(keys) = &amp;self.columns {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;export_columns(keys)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let scope_valid = match &amp;self.scope {</code> | `let` gắn tên `scope_valid` với kết quả biểu thức bên phải. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Group { target } &#124; Scope::SimCode { target }) =&gt; valid_text(target, 200),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Identifiers { identifiers }) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;identifiers_valid(identifiers, EXPORT_LIMIT)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Filters { filters }) =&gt; filters.valid(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; true,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !scope_valid {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(invalid_command());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 370 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 371 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 372 | <code>fn invalid_command() -&gt; ApiError {</code> | Khai báo hàm `invalid_command`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::bad("Lệnh không hợp lệ hoặc yêu cầu sửa trường không được phép. Hãy làm rõ yêu cầu.")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 374 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 375 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 376 | <code>#[derive(Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 377 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 378 | <code>pub(super) struct Resolved {</code> | Khai báo `struct` `Resolved` để nhóm các trường hoặc phần tử thành một kiểu. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) operation: Operation,</code> | Trường hoặc tham số `operation` có kiểu `Operation`. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim_ids: Vec&lt;Uuid&gt;,</code> | Trường hoặc tham số `sim_ids` có kiểu `Vec<Uuid>` là danh sách có thể tăng độ dài. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input_count: usize,</code> | Trường hoặc tham số `input_count` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;target_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `target_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;name: Option&lt;String&gt;,</code> | Trường hoặc tham số `name` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;description: Option&lt;String&gt;,</code> | Trường hoặc tham số `description` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;status: Option&lt;i32&gt;,</code> | Trường hoặc tham số `status` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;columns: Option&lt;Vec&lt;String&gt;&gt;,</code> | Trường hoặc tham số `columns` có kiểu `Option<Vec<String>>` cho phép có dữ liệu hoặc None. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;scope_description: Option&lt;String&gt;,</code> | Trường hoặc tham số `scope_description` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;source_group_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `source_group_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;source_import_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `source_import_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 398 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 399 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 400 | <code>impl Resolved {</code> | Bắt đầu khối impl cho `Resolved`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn validate(&amp;self) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `validate`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let op = self.operation;</code> | `let` gắn tên `op` với kết quả biểu thức bên phải. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.target_id.is_some() != op.needs_target()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra Option có chứa giá trị. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.name.as_ref().is_some_and(&#124;name&#124; {</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!(op.create() &#124;&#124; op.update())</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !valid_text(name, if op.group() { 100 } else { 50 })</code> | || mở closure không nhận đối số. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.description.as_ref().is_some_and(&#124;description&#124; {</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!(op.create() &#124;&#124; op.update()) &#124;&#124; description.encode_utf16().count() &gt; 4000</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; op.create() &amp;&amp; self.name.is_none()</code> | Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; op.update() &amp;&amp; self.name.is_none() &amp;&amp; self.description.is_none()</code> | Kiểm tra Option đang vắng mặt. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.status.is_some() != (op == Operation::SetSimStatus)</code> | Kiểm tra Option có chứa giá trị. || mở closure không nhận đối số. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.status.is_some_and(&#124;status&#124; !(1..=8).contains(&amp;status))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.columns.is_some() != (op == Operation::ExportSims)</code> | Kiểm tra Option có chứa giá trị. || mở closure không nhận đối số. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.sim_ids.len()</code> | || mở closure không nhận đối số. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&gt; if op == Operation::ExportSims {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;EXPORT_LIMIT</code> | Dùng `EXPORT_LIMIT` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WRITE_LIMIT</code> | Dùng `WRITE_LIMIT` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.sim_ids.windows(2).any(&#124;pair&#124; pair[0] &gt;= pair[1])</code> | Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; op.needs_sims() &amp;&amp; self.sim_ids.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.source_group_id.is_some() &amp;&amp; !(op.create() &#124;&#124; op.needs_sims())</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.source_import_id.is_some()</code> | Kiểm tra Option có chứa giá trị. || mở closure không nhận đối số. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; !(op.create() &#124;&#124; op.needs_sims() &#124;&#124; op == Operation::ExportSims)</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.source_group_id.is_some() &amp;&amp; self.source_import_id.is_some()</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(invalid_command());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(keys) = &amp;self.columns {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;export_columns(keys)?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 436 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 437 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 438 | <code>pub(super) struct Prepared {</code> | Khai báo `struct` `Prepared` để nhóm các trường hoặc phần tử thành một kiểu. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) command: Resolved,</code> | Trường hoặc tham số `command` có kiểu `Resolved`. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) preview: Value,</code> | Trường hoặc tham số `preview` có kiểu `Value`, JSON có kiểu xác định khi chạy. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) snapshot: String,</code> | Trường hoặc tham số `snapshot` (dấu vết của dữ liệu tại thời điểm lập preview) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 442 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 443 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 444 | <code>fn numeric_tokens(user: &amp;str) -&gt; Vec&lt;String&gt; {</code> | Khai báo hàm `numeric_tokens`. Phần sau -> là kiểu kết quả `Vec<String>` là danh sách có thể tăng độ dài. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;static SPAN: LazyLock&lt;Regex&gt; =</code> | Khai báo `static` `SPAN` để giữ một giá trị tồn tại trong toàn thời gian chạy. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LazyLock::new(&#124;&#124; Regex::new(r"\+?[0-9][0-9().\t\p{Zs}-]*").unwrap());</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. || mở closure không nhận đối số. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn word(c: char) -&gt; bool {</code> | Khai báo hàm `word`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;c.is_alphanumeric() &#124;&#124; c == '_'</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SPAN.find_iter(user)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flat_map(&#124;m&#124; {</code> | Cặp dấu thẳng bao đối số của closure. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if user[..m.start()].chars().next_back().is_some_and(word)</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm điều kiện chỉ khi Option chứa Some. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; (user[m.end()..].chars().next().is_some_and(word)</code> | Kiểm điều kiện chỉ khi Option chứa Some. || mở closure không nhận đối số. |
| 454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; !m</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_str()</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chars()</code> | Gọi phương thức `chars` trên giá trị của dòng trước trong chuỗi xử lý. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.next_back()</code> | Gọi phương thức `next_back` trên giá trị của dòng trước trong chuỗi xử lý. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(char::is_whitespace))</code> | Kiểm điều kiện chỉ khi Option chứa Some. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return vec![];</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let span = m.as_str().trim();</code> | `let` gắn tên `span` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let tokens: Vec&lt;_&gt; = span</code> | `let` gắn tên `tokens` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.split_whitespace()</code> | Gọi phương thức `split_whitespace` trên giá trị của dòng trước trong chuỗi xử lý. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(imports::normalize_identifier)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if tokens.len() &gt; 1</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; tokens.iter().all(&#124;part&#124; {</code> | Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let digits = part.strip_prefix('+').unwrap_or(part);</code> | `let` gắn tên `digits` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(10..=16).contains(&amp;digits.len()) &amp;&amp; digits.bytes().all(&#124;b&#124; b.is_ascii_digit())</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tokens</code> | Dùng `tokens` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vec![imports::normalize_identifier(span)]</code> | Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 479 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 480 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 481 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 482 | <code>pub(super) fn identifier_evidence(user: &amp;str, identifier: &amp;str) -&gt; bool {</code> | Khai báo hàm `identifier_evidence`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;evidence_with_tokens(user, &amp;numeric_tokens(user), identifier)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 484 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 485 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 486 | <code>fn evidence_with_tokens(user: &amp;str, tokens: &amp;[String], identifier: &amp;str) -&gt; bool {</code> | Khai báo hàm `evidence_with_tokens`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let normalized = imports::normalize_identifier(identifier);</code> | `let` gắn tên `normalized` với kết quả biểu thức bên phải. |
| 488 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let digits = normalized.strip_prefix('+').unwrap_or(&amp;normalized);</code> | `let` gắn tên `digits` với kết quả biểu thức bên phải. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 489 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !digits.is_empty() &amp;&amp; digits.bytes().all(&#124;b&#124; b.is_ascii_digit()) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tokens</code> | Dùng `tokens` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;token&#124; imports::phone_forms(token).contains(&amp;normalized))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resources::has_literal(user, identifier)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 496 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 497 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 498 | <code>async fn scoped_ids(</code> | Khai báo hàm `scoped_ids`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 501 | <code>&nbsp;&nbsp;&nbsp;&nbsp;limit: usize,</code> | Trường hoặc tham số `limit` (số bản ghi tối đa có thể trả về) có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 502 | <code>&nbsp;&nbsp;&nbsp;&nbsp;group: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `group` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;code: Option&lt;&amp;str&gt;,</code> | Trường hoặc tham số `code` có kiểu `Option<&str>` cho phép có dữ liệu hoặc None. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;filters: Option&lt;&amp;ExportFilters&gt;,</code> | Trường hoặc tham số `filters` có kiểu `Option<&ExportFilters>` cho phép có dữ liệu hoặc None. |
| 505 | <code>) -&gt; ApiResult&lt;Vec&lt;Uuid&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut query = QueryBuilder::&lt;Postgres&gt;::new("SELECT s.id FROM sims s WHERE s.account_id=");</code> | `let mut` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query.push_bind(account);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(group) = group {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND EXISTS(SELECT 1 FROM sim_groups sg WHERE sg.account_id=s.account_id AND sg.sim_id=s.id AND sg.group_id=").push_bind(group).push(")");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(code) = code {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND s.sim_code_id=").push_bind(code);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(filters) = filters {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (column, value) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("status", filters.status),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("vinaphone_status", filters.vinaphone_status),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("rating_plan_id", filters.rating_plan_id),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("sim_type", filters.sim_type),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(value) = value {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND s.")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 524 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(column)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 525 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push("=")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 526 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(value);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 529 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (column, value) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("product_code", &amp;filters.product_code),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("contract_code", &amp;filters.contract_code),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 532 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("system_status", &amp;filters.system_status),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 533 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 534 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(value) = value {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND s.")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(column)</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push("=")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 539 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(value);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 540 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(value) = filters.sog_is_owner {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;query.push(" AND s.sog_is_owner=").push_bind(value);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query</code> | Dùng `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" ORDER BY s.id LIMIT ")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind((limit + 1) as i64);</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = query.build_query_scalar::&lt;Uuid&gt;().fetch_all(db).await?;</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if ids.len() &gt; limit {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Phạm vi SIM vượt giới hạn {limit}; cần thu hẹp phạm vi"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 555 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(ids)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 556 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 557 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 558 | <code>async fn group_members(db: &amp;mut PgConnection, account: Uuid, group: Uuid) -&gt; ApiResult&lt;Vec&lt;Uuid&gt;&gt; {</code> | Khai báo hàm `group_members`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Vec<Uuid>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = sqlx::query_scalar("SELECT sim_id FROM sim_groups WHERE account_id=$1 AND group_id=$2 ORDER BY sim_id LIMIT 501")</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(group).fetch_all(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if result.len() &gt; WRITE_LIMIT {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Nhóm có quá 500 SIM; cần thu hẹp thao tác trước khi xóa",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(result)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 567 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 568 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 569 | <code>async fn resolve_ids(</code> | Khai báo hàm `resolve_ids`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 572 | <code>&nbsp;&nbsp;&nbsp;&nbsp;inputs: &amp;[String],</code> | Trường hoặc tham số `inputs` có kiểu `&[String]` là tham chiếu mượn để đọc. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;limit: usize,</code> | Trường hoặc tham số `limit` (số bản ghi tối đa có thể trả về) có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 574 | <code>) -&gt; ApiResult&lt;Vec&lt;Uuid&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let values: BTreeSet&lt;_&gt; = inputs</code> | `let` gắn tên `values` với kết quả biểu thức bên phải. Kiểu được khai báo là `BTreeSet<_>`. |
| 576 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 577 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;text&#124; imports::normalize_identifier(text))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 579 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let phones: Vec&lt;String&gt; = values</code> | `let` gắn tên `phones` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<String>` là danh sách có thể tăng độ dài. |
| 580 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 581 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flat_map(&#124;value&#124; imports::phone_forms(value))</code> | Cặp dấu thẳng bao đối số của closure. |
| 582 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 583 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids: Vec&lt;&amp;str&gt; = values.iter().map(String::as_str).collect();</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<&str>` là danh sách có thể tăng độ dài. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 584 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows: Vec&lt;(Uuid, String, Option&lt;String&gt;, Option&lt;String&gt;)&gt; = sqlx::query_as(</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<(Uuid, String, Option<String>, Option<String>)>` là danh sách có thể tăng độ dài. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 585 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT id,phone_number,imsi,internal_imsi FROM sims</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 586 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND (phone_number=ANY($2) OR imsi=ANY($3) OR internal_imsi=ANY($3))</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$3`, `$3` lúc thực thi. |
| 587 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY id LIMIT 10001",</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. |
| 588 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 589 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 590 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(phones)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 591 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 592 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 593 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 594 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if rows.len() &gt; EXPORT_LIMIT {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 595 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 596 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Quá nhiều SIM khớp định danh; cần thu hẹp phạm vi",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 597 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 598 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 599 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut index = std::collections::HashMap::&lt;&amp;str, Vec&lt;usize&gt;&gt;::new();</code> | `let mut` gắn tên `index` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 600 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (i, row) in rows.iter().enumerate() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Tạo iterator mượn các phần tử. Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 601 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for value in [Some(row.1.as_str()), row.2.as_deref(), row.3.as_deref()]</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Mượn và dereference nội dung bên trong Option. |
| 602 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 603 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 604 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 605 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;index.entry(value).or_default().push(i);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 606 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 607 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 608 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut resolved = BTreeSet::new();</code> | `let mut` gắn tên `resolved` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 609 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut missing = Vec::new();</code> | `let mut` gắn tên `missing` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 610 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut ambiguous = Vec::new();</code> | `let mut` gắn tên `ambiguous` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 611 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for value in values {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 612 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let forms = imports::phone_forms(&amp;value);</code> | `let` gắn tên `forms` với kết quả biểu thức bên phải. |
| 613 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let candidates: BTreeSet&lt;_&gt; = forms</code> | `let` gắn tên `candidates` với kết quả biểu thức bên phải. Kiểu được khai báo là `BTreeSet<_>`. |
| 614 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 615 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flat_map(&#124;form&#124; index.get(form.as_str()).into_iter().flatten().copied())</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Tạo iterator từ giá trị được chuyển ownership. Bỏ một lớp lồng trong Option hoặc iterator. Cặp dấu thẳng bao đối số của closure. |
| 616 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 617 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let found: Vec&lt;_&gt; = candidates</code> | `let` gắn tên `found` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 618 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 619 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;index&#124; &amp;rows[index])</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 620 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;row&#124; {</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 621 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;forms.contains(&amp;row.1)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 622 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; row.2.as_ref() == Some(&amp;value)</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. || mở closure không nhận đối số. |
| 623 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; row.3.as_ref() == Some(&amp;value)</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. || mở closure không nhận đối số. |
| 624 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 625 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 626 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match found.as_slice() {</code> | Phân nhánh theo pattern của giá trị. |
| 627 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;[] =&gt; missing.push(value),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 628 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;[sim] =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 629 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resolved.insert(sim.0);</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 630 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 631 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; ambiguous.push(format!(</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 632 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{value} ({})",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 633 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;found</code> | Dùng `found` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 634 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 635 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;sim&#124; format!(</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Cặp dấu thẳng bao đối số của closure. |
| 636 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{} / {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 637 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim.1,</code> | Dùng `sim.1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 638 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim.2.as_deref().unwrap_or("Chưa có IMSI")</code> | Mượn và dereference nội dung bên trong Option. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. |
| 639 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 640 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 641 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join("; ")</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 642 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 643 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 644 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 645 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut errors = Vec::new();</code> | `let mut` gắn tên `errors` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 646 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !missing.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 647 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;errors.push(format!("Không tìm thấy SIM: {}", missing.join(", ")));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 648 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 649 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !ambiguous.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 650 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;errors.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 651 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Định danh trùng nhiều SIM, cần làm rõ: {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 652 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ambiguous.join(", ")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 653 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 654 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 655 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !errors.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 656 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(errors.join(". ")));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 657 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 658 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if resolved.len() &gt; limit {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 659 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 660 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Tối đa {limit} SIM cho một thao tác; cần thu hẹp phạm vi"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 661 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 662 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 663 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(resolved.into_iter().collect())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Tạo iterator từ giá trị được chuyển ownership. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 664 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 665 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 666 | <code>async fn use_import(</code> | Khai báo hàm `use_import`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 667 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 668 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 669 | <code>&nbsp;&nbsp;&nbsp;&nbsp;context: &amp;Context,</code> | Trường hoặc tham số `context` có kiểu `&Context` là tham chiếu mượn để đọc. |
| 670 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command: &amp;mut Resolved,</code> | Trường hoặc tham số `command` có kiểu `&mut Resolved` là borrow có quyền sửa. |
| 671 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 672 | <code>) -&gt; ApiResult&lt;()&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 673 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if context.import_id != Some(id) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 674 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 675 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Hãy chọn danh sách nhập cho lượt yêu cầu này",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 676 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 677 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 678 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (name, ids, count) = imports::source(db, account, context.conversation, id).await?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 679 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.source_import_id = Some(id);</code> | Cập nhật `command.source_import_id` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 680 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some(format!("Danh sách nhập: {name}"));</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 681 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids = ids;</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 682 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.input_count = count;</code> | Cập nhật `command.input_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 683 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 684 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 685 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 686 | <code>pub(super) async fn prepare(</code> | Khai báo hàm `prepare`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 687 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state: &amp;AppState,</code> | Trường hoặc tham số `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) có kiểu `&AppState` là tham chiếu mượn để đọc. |
| 688 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 689 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input: &amp;Command,</code> | Trường hoặc tham số `input` có kiểu `&Command` là tham chiếu mượn để đọc. |
| 690 | <code>&nbsp;&nbsp;&nbsp;&nbsp;context: &amp;Context,</code> | Trường hoặc tham số `context` có kiểu `&Context` là tham chiếu mượn để đọc. |
| 691 | <code>) -&gt; Work&lt;Prepared&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 692 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 693 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = input.identifiers.as_deref().or(match &amp;input.scope {</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Mượn và dereference nội dung bên trong Option. |
| 694 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Scope::Identifiers { identifiers }) =&gt; Some(identifiers.as_slice()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 695 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; None,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 696 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 697 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(ids) = ids {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 698 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let tokens = numeric_tokens(&amp;context.lookup.user_text);</code> | `let` gắn tên `tokens` với kết quả biểu thức bên phải. |
| 699 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if ids</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 700 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 701 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;id&#124; !evidence_with_tokens(&amp;context.lookup.user_text, &amp;tokens, id))</code> | Cặp dấu thẳng bao đối số của closure. |
| 702 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 703 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Định danh đầy đủ không có trong yêu cầu hiện tại; hãy nhập rõ từng SIM hoặc chọn nhóm/danh sách").into());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 704 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 705 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 706 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 707 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 708 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 709 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 710 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("SET LOCAL statement_timeout = '10s'")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 711 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 712 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 713 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut command = Resolved {</code> | `let mut` gắn tên `command` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 714 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;operation: input.operation,</code> | Gán `operation` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 715 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_ids: Vec::new(),</code> | Trường hoặc tham số `sim_ids` có kiểu `Vec::new()`. |
| 716 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;input_count: 0,</code> | Gán `input_count` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 717 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target_id: None,</code> | Trường hoặc tham số `target_id` có kiểu `None`. |
| 718 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;name: input.name.clone(),</code> | Gán `name` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 719 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;description: input.description.clone(),</code> | Gán `description` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 720 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: input.status,</code> | Gán `status` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 721 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;columns: input.columns.clone(),</code> | Gán `columns` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 722 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scope_description: None,</code> | Trường hoặc tham số `scope_description` có kiểu `None`. |
| 723 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source_group_id: None,</code> | Trường hoặc tham số `source_group_id` có kiểu `None`. |
| 724 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;source_import_id: None,</code> | Trường hoặc tham số `source_import_id` có kiểu `None`. |
| 725 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 726 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(target) = &amp;input.target {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 727 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.target_id = Some(</code> | Cập nhật `command.target_id` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 728 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resources::resolve(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 729 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 730 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 731 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;input.operation.resource(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 732 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 733 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"target",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 734 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;context.lookup,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 735 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 736 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 737 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.id,</code> | Gọi phương thức `id,` trên giá trị của dòng trước trong chuỗi xử lý. |
| 738 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 739 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 740 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(ids) = &amp;input.identifiers {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 741 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.input_count = ids.len();</code> | Cập nhật `command.input_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 742 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids = resolve_ids(&amp;mut db, account, ids, WRITE_LIMIT).await?;</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 743 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 744 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match &amp;input.selection {</code> | Phân nhánh theo pattern của giá trị. |
| 745 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Selection::Group { target }) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 746 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let group = resources::resolve(</code> | `let` gắn tên `group` với kết quả biểu thức bên phải. |
| 747 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 748 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 749 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Resource::Groups,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 750 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 751 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"selection.target",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 752 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;context.lookup,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 753 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 754 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 755 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.source_group_id = Some(group.id);</code> | Cập nhật `command.source_group_id` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 756 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids = group_members(&amp;mut db, account, group.id).await?;</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 757 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some(format!("Toàn bộ nhóm {}", group.label));</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 758 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if command.sim_ids.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 759 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Nhóm nguồn trống, không có SIM để thao tác").into());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 760 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 761 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 762 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(Selection::Import { import_id }) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 763 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;use_import(&amp;mut db, account, context, &amp;mut command, *import_id).await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 764 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 765 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; {}</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 766 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 767 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(scope) = &amp;input.scope {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 768 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(columns) = &amp;mut command.columns {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 769 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut seen = HashSet::new();</code> | `let mut` gắn tên `seen` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 770 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;columns.retain(&#124;key&#124; seen.insert(key.clone()));</code> | Bỏ các phần tử không đáp ứng điều kiện. Ghi mục mới theo khóa hoặc vị trí vào collection. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. |
| 771 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 772 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match scope {</code> | Phân nhánh theo pattern của giá trị. |
| 773 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::All =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 774 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some("Toàn bộ SIM trong tài khoản".to_owned());</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 775 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids =</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 776 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scoped_ids(&amp;mut db, account, EXPORT_LIMIT, None, None, None).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 777 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 778 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::Group { target } =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 779 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let group = resources::resolve(</code> | `let` gắn tên `group` với kết quả biểu thức bên phải. |
| 780 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 781 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 782 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Resource::Groups,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 783 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 784 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"scope.target",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 785 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;context.lookup,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 786 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 787 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 788 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some(format!("Nhóm: {}", group.label));</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 789 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids =</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 790 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scoped_ids(&amp;mut db, account, EXPORT_LIMIT, Some(group.id), None, None).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 791 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 792 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::SimCode { target } =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 793 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let code = resources::resolve(</code> | `let` gắn tên `code` với kết quả biểu thức bên phải. |
| 794 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 795 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 796 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Resource::SimCodes,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 797 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Dùng `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 798 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"scope.target",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 799 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;context.lookup,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 800 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 801 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 802 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some(format!("Mã SIM: {}", code.label));</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 803 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids = scoped_ids(</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 804 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut db,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 805 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 806 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;EXPORT_LIMIT,</code> | Dùng `EXPORT_LIMIT` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 807 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 808 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(&amp;code.label),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 809 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 810 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 811 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 812 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 813 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::Identifiers { identifiers } =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 814 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some("Các SIM được chỉ định".to_owned());</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 815 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.input_count = identifiers.len();</code> | Cập nhật `command.input_count` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 816 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids = resolve_ids(&amp;mut db, account, identifiers, EXPORT_LIMIT).await?;</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 817 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 818 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::Filters { filters } =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 819 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.scope_description = Some(format!("Bộ lọc: {}", json!(filters)));</code> | Cập nhật `command.scope_description` bằng toán tử `=` từ kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 820 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids =</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 821 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scoped_ids(&amp;mut db, account, EXPORT_LIMIT, None, None, Some(filters)).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 822 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 823 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Scope::Import { import_id } =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 824 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;use_import(&amp;mut db, account, context, &amp;mut command, *import_id).await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 825 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 826 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 827 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else if command.operation == Operation::DeleteGroup {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 828 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids = group_members(&amp;mut db, account, required_target(&amp;command)?).await?;</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 829 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else if code_membership(&amp;command) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 830 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (name, _) = target(&amp;mut db, account, &amp;command)</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 831 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 832 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(invalid_command)?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 833 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids =</code> | Cập nhật `command.sim_ids` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 834 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;scoped_ids(&amp;mut db, account, WRITE_LIMIT, None, Some(&amp;name), None).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 835 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 836 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.sim_ids.sort_unstable();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 837 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (preview, snapshot) = review(&amp;mut db, account, context.conversation, &amp;command).await?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 838 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 839 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Prepared {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 840 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command,</code> | Dùng `command` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 841 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview,</code> | Dùng `preview` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 842 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;snapshot,</code> | Dùng `snapshot` (dấu vết của dữ liệu tại thời điểm lập preview) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 843 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 844 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 845 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 846 | <code>fn required_target(command: &amp;Resolved) -&gt; ApiResult&lt;Uuid&gt; {</code> | Khai báo hàm `required_target`. Phần sau -> là kiểu kết quả `ApiResult<Uuid>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 847 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.target_id.ok_or_else(invalid_command)</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. |
| 848 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 849 | <code>fn code_membership(command: &amp;Resolved) -&gt; bool {</code> | Khai báo hàm `code_membership`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 850 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.operation == Operation::DeleteSimCode</code> | Cập nhật `command.operation` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 851 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; command.operation == Operation::UpdateSimCode &amp;&amp; command.name.is_some()</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || mở closure không nhận đối số. |
| 852 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 853 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 854 | <code>async fn target(</code> | Khai báo hàm `target`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 855 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 856 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 857 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command: &amp;Resolved,</code> | Trường hoặc tham số `command` có kiểu `&Resolved` là tham chiếu mượn để đọc. |
| 858 | <code>) -&gt; ApiResult&lt;Option&lt;(String, Option&lt;String&gt;)&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 859 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match command.target_id {</code> | Phân nhánh theo pattern của giá trị. |
| 860 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(id) =&gt; resources::by_id(db, account, command.operation.resource(), id)</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 861 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 862 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Some)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 863 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("Đối tượng đã bị xóa hoặc không thuộc tài khoản")),</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 864 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; Ok(None),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 865 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 866 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 867 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 868 | <code>type SimInfo = (</code> | Khai báo `type` `SimInfo` để đặt bí danh cho kiểu có sẵn. |
| 869 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Uuid,</code> | Dùng `Uuid` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 870 | <code>&nbsp;&nbsp;&nbsp;&nbsp;String,</code> | Dùng `String` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 871 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Option&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 872 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Option&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 873 | <code>&nbsp;&nbsp;&nbsp;&nbsp;i32,</code> | Dùng `i32` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 874 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Option&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 875 | <code>);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 876 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 877 | <code>async fn sims(db: &amp;mut PgConnection, account: Uuid, ids: &amp;[Uuid]) -&gt; ApiResult&lt;Vec&lt;SimInfo&gt;&gt; {</code> | Khai báo hàm `sims`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `ApiResult<Vec<SimInfo>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 878 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sims = sqlx::query_as(</code> | `let` gắn tên `sims` (danh sách SIM phải thuộc cùng tenant) với kết quả biểu thức bên phải. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 879 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT id,phone_number,imsi,internal_imsi,status,sim_code_id FROM sims</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 880 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND id=ANY($2) ORDER BY id",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 881 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 882 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 883 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 884 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_all(db)</code> | Thu tất cả hàng tìm được vào bộ nhớ. |
| 885 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 886 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if sims.len() != ids.len() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 887 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 888 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Có SIM đã bị xóa hoặc không thuộc tài khoản; vui lòng chuẩn bị lại",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 889 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 890 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 891 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(sims)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 892 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 893 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 894 | <code>fn display_identity(sim: &amp;SimInfo) -&gt; Value {</code> | Khai báo hàm `display_identity`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 895 | <code>&nbsp;&nbsp;&nbsp;&nbsp;json!({"phoneNumber":sim.1,"imsi":sim.2.as_deref().unwrap_or("Chưa có IMSI"),</code> | Mượn và dereference nội dung bên trong Option. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 896 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"internalImsi":sim.3.as_deref().unwrap_or("Chưa có IMSI nội bộ")})</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 897 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 898 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 899 | <code>fn status_label(status: i32) -&gt; Value {</code> | Khai báo hàm `status_label`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 900 | <code>&nbsp;&nbsp;&nbsp;&nbsp;[</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 901 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Mới",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 902 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chờ xác nhận",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 903 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đang hoạt động",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 904 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đã hủy",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 905 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đã khoá",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 906 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chờ huỷ",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 907 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chờ thu hồi",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 908 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chờ khoá",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 909 | <code>&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 910 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.get(status.saturating_sub(1) as usize)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 911 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;_&#124; status &gt; 0)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 912 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.map_or_else(&#124;&#124; json!(status), &#124;text&#124; json!(text))</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 913 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 914 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 915 | <code>fn stable(value: &amp;Value) -&gt; String {</code> | Khai báo hàm `stable`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 916 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match value {</code> | Phân nhánh theo pattern của giá trị. |
| 917 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Object(fields) =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 918 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut keys: Vec&lt;_&gt; = fields.keys().collect();</code> | `let mut` gắn tên `keys` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 919 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;keys.sort_unstable();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 920 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let pairs = keys</code> | `let` gắn tên `pairs` với kết quả biểu thức bên phải. |
| 921 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 922 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;key&#124; format!("{}:{}", json!(key), stable(&amp;fields[key])))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. Cặp dấu thẳng bao đối số của closure. |
| 923 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 924 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("{{{}}}", pairs.join(","))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 925 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 926 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Value::Array(items) =&gt; format!(</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 927 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"[{}]",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 928 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;items.iter().map(stable).collect::&lt;Vec&lt;_&gt;&gt;().join(",")</code> | Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 929 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 930 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; value.to_string(),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Tạo String từ dạng hiển thị của giá trị. |
| 931 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 932 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 933 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 934 | <code>fn digest(value: &amp;Value) -&gt; String {</code> | Khai báo hàm `digest`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 935 | <code>&nbsp;&nbsp;&nbsp;&nbsp;hex::encode(Sha256::digest(stable(value)))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 936 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 937 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 938 | <code>#[derive(Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Serialize` cho kiểu kế tiếp. |
| 939 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 940 | <code>struct Cascade {</code> | Khai báo `struct` `Cascade` để nhóm các trường hoặc phần tử thành một kiểu. |
| 941 | <code>&nbsp;&nbsp;&nbsp;&nbsp;configs: usize,</code> | Trường hoặc tham số `configs` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 942 | <code>&nbsp;&nbsp;&nbsp;&nbsp;config_hash: String,</code> | Trường hoặc tham số `config_hash` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 943 | <code>&nbsp;&nbsp;&nbsp;&nbsp;checks: usize,</code> | Trường hoặc tham số `checks` có kiểu `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. |
| 944 | <code>&nbsp;&nbsp;&nbsp;&nbsp;check_hash: String,</code> | Trường hoặc tham số `check_hash` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 945 | <code>&nbsp;&nbsp;&nbsp;&nbsp;labels: Vec&lt;String&gt;,</code> | Trường hoặc tham số `labels` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 946 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 947 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 948 | <code>async fn cascade(</code> | Khai báo hàm `cascade`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 949 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 950 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 951 | <code>&nbsp;&nbsp;&nbsp;&nbsp;group: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `group` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 952 | <code>&nbsp;&nbsp;&nbsp;&nbsp;code: Option&lt;&amp;str&gt;,</code> | Trường hoặc tham số `code` có kiểu `Option<&str>` cho phép có dữ liệu hoặc None. |
| 953 | <code>) -&gt; ApiResult&lt;Cascade&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 954 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut config_hash = Sha256::new();</code> | `let mut` gắn tên `config_hash` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 955 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut check_hash = Sha256::new();</code> | `let mut` gắn tên `check_hash` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 956 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut configs = 0;</code> | `let mut` gắn tên `configs` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 957 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut checks = 0;</code> | `let mut` gắn tên `checks` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 958 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut labels = Vec::new();</code> | `let mut` gắn tên `labels` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 959 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut cursor = None::&lt;Uuid&gt;;</code> | `let mut` gắn tên `cursor` (mốc dùng để đọc trang kế tiếp) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 960 | <code>&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 961 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let batch = sqlx::query("SELECT id,label,threshold_mb,sim_id,group_id,product_code,rating_plan_id,sim_code_label,status,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 962 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;to_char(created_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS created_iso FROM alert_configs</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 963 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND (($2::uuid IS NOT NULL AND group_id=$2) OR ($3::text IS NOT NULL AND sim_code_label=$3))</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$2`, `$3`, `$3` lúc thực thi. |
| 964 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AND ($4::uuid IS NULL OR id&gt;$4) ORDER BY id LIMIT 500")</code> | Bổ sung điều kiện SQL phải đồng thời đúng. Ứng dụng bind `$4`, `$4` lúc thực thi. |
| 965 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(group).bind(code).bind(cursor).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 966 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;configs += batch.len();</code> | Cập nhật `configs` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 967 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for row in &amp;batch {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 968 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let id: Uuid = row.try_get("id")?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Kiểu được khai báo là `Uuid`, UUID có kiểu rõ ràng. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 969 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cursor = Some(id);</code> | Cập nhật `cursor` (mốc dùng để đọc trang kế tiếp) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 970 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let label: String = row.try_get("label")?;</code> | `let` gắn tên `label` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 971 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if labels.len() &lt; 20 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 972 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;labels.push(label.clone());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 973 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 974 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let item = json!({"id":id,"label":label,"thresholdMB":row.try_get::&lt;i32,_&gt;("threshold_mb")?,</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 975 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"simId":row.try_get::&lt;Option&lt;Uuid&gt;,_&gt;("sim_id")?,"groupId":row.try_get::&lt;Option&lt;Uuid&gt;,_&gt;("group_id")?,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 976 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"productCode":row.try_get::&lt;Option&lt;String&gt;,_&gt;("product_code")?,"ratingPlanId":row.try_get::&lt;Option&lt;i32&gt;,_&gt;("rating_plan_id")?,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 977 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"simCodeLabel":row.try_get::&lt;Option&lt;String&gt;,_&gt;("sim_code_label")?,"status":row.try_get::&lt;i32,_&gt;("status")?,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 978 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"createdAt":row.try_get::&lt;String,_&gt;("created_iso")?});</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 979 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config_hash.update(stable(&amp;item));</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 980 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config_hash.update(b"\n");</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 981 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 982 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if batch.len() &lt; 500 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 983 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;break;</code> | Thoát khỏi vòng lặp hiện tại. |
| 984 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 985 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 986 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(group) = group {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 987 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut cursor = None::&lt;Uuid&gt;;</code> | `let mut` gắn tên `cursor` (mốc dùng để đọc trang kế tiếp) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 988 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 989 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let batch = sqlx::query("SELECT ac.id,ac.sim_id,ac.alert_id,ac.checked,ac.checked_by,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 990 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;to_char(ac.triggered_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS triggered,</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 991 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;to_char(ac.checked_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS checked_at</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 992 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;FROM alert_checks ac JOIN alert_configs a ON a.account_id=$1 AND a.id=ac.alert_id</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. Ứng dụng bind `$1` lúc thực thi. |
| 993 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE ac.account_id=$1 AND a.group_id=$2 AND ($3::uuid IS NULL OR ac.id&gt;$3) ORDER BY ac.id LIMIT 500")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$3`, `$3` lúc thực thi. |
| 994 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(group).bind(cursor).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 995 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;checks += batch.len();</code> | Cập nhật `checks` bằng toán tử `+=` từ kết quả biểu thức bên phải. |
| 996 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for row in &amp;batch {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 997 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let id: Uuid = row.try_get("id")?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Kiểu được khai báo là `Uuid`, UUID có kiểu rõ ràng. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 998 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cursor = Some(id);</code> | Cập nhật `cursor` (mốc dùng để đọc trang kế tiếp) bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 999 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let item = json!({"id":id,"simId":row.try_get::&lt;Uuid,_&gt;("sim_id")?,"alertId":row.try_get::&lt;Uuid,_&gt;("alert_id")?,</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1000 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"checked":row.try_get::&lt;bool,_&gt;("checked")?,"triggeredAt":row.try_get::&lt;Option&lt;String&gt;,_&gt;("triggered")?,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1001 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"checkedAt":row.try_get::&lt;Option&lt;String&gt;,_&gt;("checked_at")?,"checkedBy":row.try_get::&lt;Option&lt;String&gt;,_&gt;("checked_by")?});</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1002 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;check_hash.update(stable(&amp;item));</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1003 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;check_hash.update(b"\n");</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1004 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1005 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if batch.len() &lt; 500 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1006 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;break;</code> | Thoát khỏi vòng lặp hiện tại. |
| 1007 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1008 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1009 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1010 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Cascade {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1011 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;configs,</code> | Dùng `configs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1012 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config_hash: hex::encode(config_hash.finalize()),</code> | Gán `config_hash` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1013 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;checks,</code> | Dùng `checks` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1014 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;check_hash: hex::encode(check_hash.finalize()),</code> | Gán `check_hash` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1015 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;labels,</code> | Dùng `labels` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1016 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1017 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1018 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1019 | <code>pub(super) async fn review(</code> | Khai báo hàm `review`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1020 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 1021 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1022 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1023 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command: &amp;Resolved,</code> | Trường hoặc tham số `command` có kiểu `&Resolved` là tham chiếu mượn để đọc. |
| 1024 | <code>) -&gt; ApiResult&lt;(Value, String)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1025 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use Operation::*;</code> | Đưa tên vào scope từ `Operation`, module hoặc crate chỉ rõ trong đường dẫn. |
| 1026 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1027 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(group) = command.source_group_id</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1028 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; (resources::by_id(db, account, Resource::Groups, group)</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 1029 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1030 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none()</code> | Kiểm tra Option đang vắng mặt. |
| 1031 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; group_members(db, account, group).await? != command.sim_ids)</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. || mở closure không nhận đối số. |
| 1032 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1033 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1034 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Thành viên nhóm nguồn đã thay đổi; cần duyệt lại toàn nhóm",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1035 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1036 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1037 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(import) = command.source_import_id {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1038 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (_, current, _) = imports::source(db, account, conversation, import).await?;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1039 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if current != command.sim_ids {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1040 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1041 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Định danh trong danh sách đã thay đổi; cần nhập và duyệt lại",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1042 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1043 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1044 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1045 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let op = command.operation;</code> | `let` gắn tên `op` với kết quả biểu thức bên phải. |
| 1046 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let target = target(db, account, command).await?;</code> | `let` gắn tên `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1047 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let name = target</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. |
| 1048 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 1049 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;row&#124; row.0.as_str())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Cặp dấu thẳng bao đối số của closure. |
| 1050 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default();</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 1051 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sims = sims(db, account, &amp;command.sim_ids).await?;</code> | `let` gắn tên `sims` (danh sách SIM phải thuộc cùng tenant) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1052 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut notices = Vec::new();</code> | `let mut` gắn tên `notices` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1053 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut preview_columns = ID_COLUMNS.to_vec();</code> | `let mut` gắn tên `preview_columns` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1054 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut preview_rows = sims.iter().map(display_identity).collect::&lt;Vec&lt;_&gt;&gt;();</code> | `let mut` gắn tên `preview_rows` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 1055 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut description = target</code> | `let mut` gắn tên `description` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1056 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 1057 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(name, _)&#124; format!("{}: {name}", if op.group() { "Nhóm" } else { "Mã SIM" }))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1058 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.or_else(&#124;&#124; command.name.clone())</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. || mở closure không nhận đối số. |
| 1059 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; "Thao tác trên dữ liệu nội bộ của tài khoản hiện tại".to_owned());</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. || mở closure không nhận đối số. |
| 1060 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut state = json!({"operation":op,"values":{}});</code> | `let mut` gắn tên `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1061 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let (Some(id), Some((label, description))) = (command.target_id, &amp;target) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1062 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["target"] = json!({"id":id,"description":description});</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1063 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["target"][if op.group() { "name" } else { "code" }] = json!(label);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1064 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1065 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(name) = &amp;command.name {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1066 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["values"]["name"] = json!(name);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1067 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1068 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(description) = &amp;command.description {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1069 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["values"]["description"] = json!(description);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1070 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1071 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(status) = command.status {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1072 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["values"]["status"] = json!(status);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1073 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1074 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(columns) = &amp;command.columns {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1075 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["columns"] = json!(columns);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1076 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1077 | <code>&nbsp;&nbsp;&nbsp;&nbsp;state["sims"] = Value::Array(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1078 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sims.iter()</code> | Tạo iterator mượn các phần tử. |
| 1079 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;sim&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 1080 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if op == ExportSims {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1081 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return json!({"id":sim.0});</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1082 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1083 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut row =</code> | `let mut` gắn tên `row` (một bản ghi do SQL trả về) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1084 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"id":sim.0,"phoneNumber":sim.1,"imsi":sim.2,"internalImsi":sim.3});</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1085 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if op == SetSimStatus {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1086 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["status"] = json!(sim.4);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1087 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1088 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if op.code_state() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1089 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["simCodeLabel"] = json!(sim.5);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1090 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1091 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row</code> | Dùng `row` (một bản ghi do SQL trả về) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1092 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1093 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect(),</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 1094 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1095 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(scope) = &amp;command.scope_description {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1096 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!("Phạm vi: {scope}"));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1097 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1098 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if command.input_count &gt; 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1099 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{} định danh đầu vào, {} SIM thực tế (đã loại trùng).",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.input_count,</code> | Dùng `command.input_count` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sims.len()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if op == SetSimStatus {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let status = command.status.ok_or_else(invalid_command)?;</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if status == 3 &amp;&amp; sims.iter().any(&#124;sim&#124; ![2, 3].contains(&amp;sim.4)) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo iterator mượn các phần tử. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 1108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chỉ có thể xác nhận SIM đang chờ xác nhận. SIM đang hoạt động được giữ nguyên.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview_columns.extend([</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("before", "Trạng thái nội bộ cũ"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("after", "Trạng thái nội bộ mới"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (row, sim) in preview_rows.iter_mut().zip(&amp;sims) {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["before"] = status_label(sim.4);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["after"] = status_label(status);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let changed = sims.iter().filter(&#124;sim&#124; sim.4 != status).count();</code> | `let` gắn tên `changed` với kết quả biểu thức bên phải. Tạo iterator mượn các phần tử. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 1121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{changed} SIM cần thay đổi; {} SIM đã ở trạng thái đích.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sims.len() - changed</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if status == 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 1127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chỉ đặt trạng thái Mới; giữ nguyên lịch sử, dung lượng và ngày sử dụng."</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_owned(),</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 1129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if matches!(op, AddGroupSims &#124; RemoveGroupSims) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 1133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let members: Vec&lt;Uuid&gt; = sqlx::query_scalar("SELECT sim_id FROM sim_groups WHERE account_id=$1 AND group_id=$2 AND sim_id=ANY($3) ORDER BY sim_id LIMIT 500")</code> | `let` gắn tên `members` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<Uuid>` là danh sách có thể tăng độ dài. Tạo truy vấn trả về một cột mỗi hàng. |
| 1134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(required_target(command)?).bind(&amp;command.sim_ids).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["membership"] = json!(members);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let members: HashSet&lt;_&gt; = members.into_iter().collect();</code> | `let` gắn tên `members` với kết quả biểu thức bên phải. Kiểu được khai báo là `HashSet<_>`. Tạo iterator từ giá trị được chuyển ownership. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 1137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if op == RemoveGroupSims {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;require_members(&amp;sims, &#124;sim&#124; members.contains(&amp;sim.0), "nhóm")?;</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 1139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview_columns.extend([("before", "Thành viên hiện tại"), ("after", "Kết quả")]);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (row, sim) in preview_rows.iter_mut().zip(&amp;sims) {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["before"] = json!(if members.contains(&amp;sim.0) {</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;name</code> | Dùng `name` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Chưa thuộc nhóm"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["after"] = json!(if op == AddGroupSims {</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("Thuộc nhóm {name}")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("Gỡ khỏi {name}")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if matches!(op, CreateGroup &#124; DeleteGroup) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 1155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview_columns.push(("after", "Kết quả"));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 1156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let label = if op == CreateGroup {</code> | `let` gắn tên `label` với kết quả biểu thức bên phải. |
| 1157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("Thuộc nhóm {}", command.name.as_deref().unwrap_or_default())</code> | Mượn và dereference nội dung bên trong Option. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("Gỡ khỏi {name}")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for row in &amp;mut preview_rows {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["after"] = json!(label);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if op == DeleteGroup {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let id = required_target(command)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["membership"] = json!(group_members(db, account, id).await?);</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let cascade = cascade(db, account, Some(id), None).await?;</code> | `let` gắn tên `cascade` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Bỏ liên kết {} SIM; xóa {} cấu hình cảnh báo và {} lịch sử kiểm tra theo cascade.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sims.len(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cascade.configs,</code> | Dùng `cascade.configs` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cascade.checks</code> | Dùng `cascade.checks` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !cascade.labels.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 1176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Cấu hình cảnh báo bị xóa: {}{}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cascade.labels.join(", "),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 1179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if cascade.configs &gt; cascade.labels.len() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"…"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;""</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["cascade"] = json!(cascade);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if matches!(op, CreateSimCode &#124; UpdateSimCode)</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 1189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; let Some(name) = &amp;command.name</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 1190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let duplicate: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM sim_codes WHERE account_id=$1 AND code=$2 AND ($3::uuid IS NULL OR id&lt;&gt;$3))")</code> | `let` gắn tên `duplicate` với kết quả biểu thức bên phải. Kiểu được khai báo là `bool`, giá trị đúng hoặc sai. Tạo truy vấn trả về một cột mỗi hàng. |
| 1192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(name).bind(command.target_id).fetch_one(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if duplicate {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(format!("Mã SIM \"{name}\" đã tồn tại")));</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if code_membership(command) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["membership"] =</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!(scoped_ids(db, account, WRITE_LIMIT, None, Some(name), None).await?);</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let refs = cascade(db, account, None, Some(name)).await?;</code> | `let` gắn tên `refs` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if refs.configs &gt; 0 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!("{} cấu hình cảnh báo vẫn tham chiếu chuỗi mã {name}: {}. Các cấu hình này không được tự chuyển hoặc xóa.",refs.configs,refs.labels.join(", ")));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["alertReferences"] = json!(refs);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if matches!(</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 1207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;op,</code> | Dùng `op` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AssignSimCode &#124; UnassignSimCode &#124; CreateSimCode &#124; DeleteSimCode</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) &#124;&#124; op == UpdateSimCode &amp;&amp; command.name.is_some()</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 1210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 1211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if op == UnassignSimCode {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;require_members(&amp;sims, &#124;sim&#124; sim.5.as_deref() == Some(name), "mã SIM")?;</code> | Mượn và dereference nội dung bên trong Option. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 1213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let next = if matches!(op, UnassignSimCode &#124; DeleteSimCode) {</code> | `let` gắn tên `next` với kết quả biểu thức bên phải. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 1215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 1216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 1217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;command.name.as_deref().or(Some(name))</code> | Mượn và dereference nội dung bên trong Option. |
| 1218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview_columns.extend([("before", "Mã SIM hiện tại"), ("after", "Mã SIM mới")]);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (row, sim) in preview_rows.iter_mut().zip(&amp;sims) {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["before"] = json!(sim.5);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["after"] = json!(next);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if op == ExportSims {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;description = command</code> | Cập nhật `description` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 1227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.scope_description</code> | Gọi phương thức `scope_description` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 1229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_else(&#124;&#124; "Các SIM đã chọn".to_owned());</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. || mở closure không nhận đối số. |
| 1230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(scope) = &amp;command.scope_description {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;state["scopeDescription"] = json!(scope);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push("Các đối tượng và cột được giữ cố định; giá trị dữ liệu được lấy tại thời điểm xuất file.".to_owned());</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 1234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let requested = export_columns(command.columns.as_deref().unwrap_or_default())?;</code> | `let` gắn tên `requested` với kết quả biểu thức bên phải. Mượn và dereference nội dung bên trong Option. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices.push(format!(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Cột xuất: {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;requested</code> | Dùng `requested` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 1239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(_, label)&#124; *label)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 1240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 1241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join(", ")</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut preview = json!({"title":op.title(),"description":description,"columns":columns(&amp;preview_columns),"rows":preview_rows,"total":sims.len(),"notices":notices});</code> | `let mut` gắn tên `preview` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if op.create() &#124;&#124; op.update() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 1246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut changes = Vec::new();</code> | `let mut` gắn tên `changes` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(new) = &amp;command.name {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;changes.push(json!({"field":if op.group() {"Tên nhóm"} else {"Mã SIM"},</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"before":target.as_ref().map(&#124;value&#124; &amp;value.0),"after":new}));</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(new) = &amp;command.description {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 1252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;changes.push(json!({"field":"Mô tả","before":target.as_ref().and_then(&#124;value&#124; value.1.as_ref()),"after":new}));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. Cặp dấu thẳng bao đối số của closure. |
| 1253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview["changes"] = json!(changes);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((preview, digest(&amp;state)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1257 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1258 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1259 | <code>fn require_members(</code> | Khai báo hàm `require_members`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sims: &amp;[SimInfo],</code> | Trường hoặc tham số `sims` (danh sách SIM phải thuộc cùng tenant) có kiểu `&[SimInfo]` là tham chiếu mượn để đọc. |
| 1261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;contains: impl Fn(&amp;SimInfo) -&gt; bool,</code> | Gán `contains` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 1262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resource: &amp;str,</code> | Trường hoặc tham số `resource` có kiểu `&str` là tham chiếu mượn để đọc. |
| 1263 | <code>) -&gt; ApiResult&lt;()&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let missing: Vec&lt;_&gt; = sims</code> | `let` gắn tên `missing` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 1265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 1266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;sim&#124; !contains(sim))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 1267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;sim&#124; format!("{} / {}", sim.1, sim.2.as_deref().unwrap_or("Chưa có IMSI")))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Mượn và dereference nội dung bên trong Option. Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Cặp dấu thẳng bao đối số của closure. |
| 1268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 1269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !missing.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 1270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(format!(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 1271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Các SIM không thuộc {resource} được yêu cầu gỡ: {}. Cần điều chỉnh phạm vi.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;missing.join(", ")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1276 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1277 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1278 | <code>async fn add_members(</code> | Khai báo hàm `add_members`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 1280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;group: Uuid,</code> | Trường hoặc tham số `group` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ids: &amp;[Uuid],</code> | Trường hoặc tham số `ids` có kiểu `&[Uuid]` là tham chiếu mượn để đọc. |
| 1283 | <code>) -&gt; Result&lt;u64, sqlx::Error&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(sqlx::query(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sim_groups(account_id,sim_id,group_id) SELECT $1,s.id,$2 FROM sims s</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 1286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.account_id=$1 AND s.id=ANY($3) ON CONFLICT (account_id,sim_id,group_id) DO NOTHING",</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$3` lúc thực thi. |
| 1287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(group)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.rows_affected())</code> | Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 1294 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1295 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1296 | <code>pub(super) async fn execute(</code> | Khai báo hàm `execute`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 1298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command: &amp;Resolved,</code> | Trường hoặc tham số `command` có kiểu `&Resolved` là tham chiếu mượn để đọc. |
| 1300 | <code>) -&gt; Result&lt;Value, super::actions::ActionError&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use Operation::*;</code> | Đưa tên vào scope từ `Operation`, module hoặc crate chỉ rõ trong đường dẫn. |
| 1302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let ids = &amp;command.sim_ids;</code> | `let` gắn tên `ids` với kết quả biểu thức bên phải. Dấu & tạo tham chiếu vào dữ liệu đang tồn tại. |
| 1304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let op = command.operation;</code> | `let` gắn tên `op` với kết quả biểu thức bên phải. |
| 1305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut affected = 1;</code> | `let mut` gắn tên `affected` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match op {</code> | Phân nhánh theo pattern của giá trị. |
| 1307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CreateGroup =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let group = Uuid::new_v4();</code> | `let` gắn tên `group` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 1309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO groups(id,account_id,name,description) VALUES($1,$2,$3,$4)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(group)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;command.name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;command.description)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;add_members(db, account, group, ids).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UpdateGroup =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE groups SET name=coalesce($3,name),description=coalesce($4,description) WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(required_target(command)?).bind(&amp;command.name).bind(&amp;command.description).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DeleteGroup =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM groups WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(required_target(command)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AddGroupSims =&gt; affected = add_members(db, account, required_target(command)?, ids).await?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;RemoveGroupSims =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;affected = sqlx::query(</code> | Cập nhật `affected` bằng toán tử `=` từ kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"DELETE FROM sim_groups WHERE account_id=$1 AND group_id=$2 AND sim_id=ANY($3)",</code> | Xóa các hàng mà điều kiện của statement chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 1333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(required_target(command)?)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rows_affected();</code> | Lấy số hàng mà statement vừa sửa hoặc tạo. |
| 1340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;CreateSimCode =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sim_codes(id,account_id,code,description) VALUES($1,$2,$3,$4)",</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. Ứng dụng bind `$1`, `$2`, `$3`, `$4` lúc thực thi. |
| 1344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 1346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;command.name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;command.description)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;mut *db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET sim_code_id=$3 WHERE account_id=$1 AND id=ANY($2)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(ids)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;command.name)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UpdateSimCode =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// The compound SIM foreign key cascades code renames within this tenant.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 1360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sim_codes SET code=coalesce($3,code),description=coalesce($4,description) WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(required_target(command)?).bind(&amp;command.name).bind(&amp;command.description).execute(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;DeleteSimCode =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let id = required_target(command)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET sim_code_id=NULL WHERE account_id=$1 AND sim_code_id=(SELECT code FROM sim_codes WHERE account_id=$1 AND id=$2)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(id).execute(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM sim_codes WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 1368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 1370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 1371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;AssignSimCode =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;affected = sqlx::query("UPDATE sims s SET sim_code_id=c.code FROM sim_codes c</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 1375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.account_id=$1 AND c.account_id=$1 AND c.id=$2 AND s.id=ANY($3) AND s.sim_code_id IS DISTINCT FROM c.code")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$1`, `$2`, `$3` lúc thực thi. |
| 1376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(required_target(command)?).bind(ids).execute(db).await?.rows_affected();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy số hàng mà statement vừa sửa hoặc tạo. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;UnassignSimCode =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;affected = sqlx::query("UPDATE sims s SET sim_code_id=NULL FROM sim_codes c</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 1380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE s.account_id=$1 AND c.account_id=$1 AND c.id=$2 AND s.id=ANY($3) AND s.sim_code_id=c.code")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$1`, `$2`, `$3` lúc thực thi. |
| 1381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(required_target(command)?).bind(ids).execute(db).await?.rows_affected();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy số hàng mà statement vừa sửa hoặc tạo. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SetSimStatus =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;affected = sqlx::query("UPDATE sims SET status=$3,confirmed_at=CASE WHEN $3=3 THEN clock_timestamp() AT TIME ZONE 'UTC' ELSE confirmed_at END</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 1385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND id=ANY($2) AND status&lt;&gt;$3")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 1386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(ids).bind(command.status.ok_or_else(invalid_command)?).execute(db).await?.rows_affected();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đổi None thành lỗi bằng closure chỉ chạy khi cần. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy số hàng mà statement vừa sửa hoặc tạo. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 1387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ExportSims =&gt; return Err(invalid_command().into()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(json!({"message":format!("{} thành công",op.title()),"affected":affected}))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1391 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1392 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1393 | <code>fn export_columns(keys: &amp;[String]) -&gt; ApiResult&lt;Vec&lt;(&amp;'static str, &amp;'static str)&gt;&gt; {</code> | Khai báo hàm `export_columns`. Phần sau -> là kiểu kết quả `ApiResult<Vec<(&'static str, &'static str)>>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if keys.is_empty() &#124;&#124; keys.len() &gt; EXPORT_COLUMNS.len() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 1395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Cần chọn các cột xuất hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut seen = HashSet::new();</code> | `let mut` gắn tên `seen` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;keys.iter()</code> | Tạo iterator mượn các phần tử. |
| 1399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;key&#124; seen.insert(*key))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. |
| 1400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;key&#124; {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 1401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;EXPORT_COLUMNS</code> | Dùng `EXPORT_COLUMNS` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 1403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.copied()</code> | Gọi phương thức `copied` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;(name, _)&#124; *name == key)</code> | Gọi phương thức `find` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("Cần chọn các cột xuất hợp lệ"))</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 1406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 1408 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1409 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 1410 | <code>pub(super) async fn export(</code> | Khai báo hàm `export`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 1411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 1412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 1413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command: &amp;Resolved,</code> | Trường hoặc tham số `command` có kiểu `&Resolved` là tham chiếu mượn để đọc. |
| 1414 | <code>) -&gt; ApiResult&lt;Value&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 1415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;command.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if command.operation != Operation::ExportSims {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::with_status(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Chọn status code HTTP cùng thông điệp lỗi. |
| 1418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::BAD_REQUEST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 1419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Đề xuất này không phải export",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = export_columns(command.columns.as_deref().unwrap_or_default())?;</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. Mượn và dereference nội dung bên trong Option. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Project only requested columns. Every fragment below is a static expression.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 1424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut builder = QueryBuilder::&lt;Postgres&gt;::new("SELECT jsonb_build_object(");</code> | `let mut` gắn tên `builder` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut parts = builder.separated(",");</code> | `let mut` gắn tên `parts` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 1426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (key, _) in &amp;columns {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let expression = match *key {</code> | `let` gắn tên `expression` với kết quả biểu thức bên phải. |
| 1428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"phone" =&gt; "s.phone_number",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"imsi" =&gt; "s.imsi",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"internalImsi" =&gt; "s.internal_imsi",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"simCode" =&gt; "s.sim_code_id",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"groupName" =&gt; "s.group_name",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"contract" =&gt; "s.contract_code",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ratingPlan" =&gt; "coalesce(s.rating_plan_name,s.product_code)",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"usedMB" =&gt; "s.used_mb",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"activated" =&gt; "to_char(s.first_used_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"vinaphoneActivatedAt" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"to_char(s.vinaphone_activated_at,'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"vinaphoneStatus" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"coalesce(to_jsonb(CASE s.vinaphone_status WHEN 2 THEN 'Đang hoạt động' WHEN 3 THEN 'Khoá 1 chiều' WHEN 4 THEN 'Khoá 2 chiều' WHEN 5 THEN 'Đã hủy' END),to_jsonb(s.system_status),to_jsonb(s.vinaphone_status))"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"status" =&gt; "s.status",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sogMembership" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"CASE WHEN s.sog_is_owner THEN 'Chủ nhóm' WHEN s.sog_is_owner=false THEN 'Thành viên' END"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sogMembers" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"CASE WHEN s.sog_is_owner AND s.sog_group_id IS NOT NULL THEN coalesce(s.sog_group_name,s.sog_group_id) END"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"simGroups" =&gt; {</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"coalesce((SELECT string_agg(g.name,', ' ORDER BY g.name COLLATE \"C\") FROM sim_groups sg JOIN groups g ON g.account_id=s.account_id AND g.id=sg.group_id WHERE sg.account_id=s.account_id AND sg.sim_id=s.id),'')"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"note" =&gt; "s.note",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; return Err(invalid_command()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 1455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;parts</code> | Dùng `parts` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(*key)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 1458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_unseparated("::text,")</code> | Gọi phương thức `push_unseparated` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_unseparated(expression);</code> | Gọi phương thức `push_unseparated` trên giá trị của dòng trước trong chuỗi xử lý. |
| 1460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;builder</code> | Dùng `builder` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 1462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(") FROM sims s WHERE s.account_id=")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 1463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(account)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 1464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(" AND s.id=ANY(")</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 1465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push_bind(&amp;command.sim_ids)</code> | Thêm placeholder và bind giá trị vào câu SQL đang dựng. |
| 1466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.push(") ORDER BY s.id");</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 1467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut rows = builder.build_query_scalar::&lt;Value&gt;().fetch_all(db).await?;</code> | `let mut` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 1468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if rows.len() != command.sim_ids.len() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 1469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 1470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Có SIM trong phạm vi xuất đã bị xóa; cần chuẩn bị lại",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 1471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 1472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for row in &amp;mut rows {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 1474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(status) = row["status"].as_i64() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Chỉ đọc JSON ở dạng số nguyên biểu diễn được bằng i64. |
| 1475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;row["status"] = status_label(status as i32);</code> | Toán tử as chuyển kiểu số tường minh. |
| 1476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 1479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"columns":self::columns(&amp;columns),"rows":rows,"total":rows.len(),"exportedAt":iso(chrono::Utc::now())}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 1480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 1481 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
