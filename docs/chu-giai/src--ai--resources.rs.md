# Chú giải src/ai/resources.rs

Phân giải nhóm, mã, gói cước và SIM từ bằng chứng trong yêu cầu.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/ai/resources.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::{collections::HashSet, sync::LazyLock};</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>use regex::Regex;</code> | Đưa tên vào scope từ `regex`, module hoặc crate chỉ rõ trong đường dẫn. |
| 4 | <code>use serde::{Deserialize, Serialize};</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 5 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 6 | <code>use sqlx::PgConnection;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 7 | <code>use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};</code> | Đưa tên vào scope từ `unicode_normalization`, module hoặc crate chỉ rõ trong đường dẫn. |
| 8 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 9 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 10 | <code>use super::{domain, query};</code> | Đưa tên vào scope từ `super`, module cha. |
| 11 | <code>use crate::error::{ApiError, ApiResult};</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 12 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 13 | <code>#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Copy`, `Debug`, `Deserialize`, `Eq`, `PartialEq`, `Serialize` cho kiểu kế tiếp. |
| 14 | <code>#[serde(rename_all = "snake_case")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 15 | <code>pub(super) enum Resource {</code> | Khai báo `enum` `Resource` để định nghĩa tập biến thể hữu hạn. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Groups,</code> | Đưa tên `Groups` từ nhóm use vào scope của file. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SimCodes,</code> | Đưa tên `SimCodes` từ nhóm use vào scope của file. |
| 18 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 19 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 20 | <code>impl Resource {</code> | Bắt đầu khối impl cho `Resource`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn sql_spec(self) -&gt; (&amp;'static str, &amp;'static str, &amp;'static str) {</code> | Khai báo hàm `sql_spec`. Phần sau -> là kiểu kết quả `(&'static str, &'static str, &'static str)`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// These are the only table and column combinations that become SQL syntax.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match self {</code> | Phân nhánh theo pattern của giá trị. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Groups =&gt; (</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"groups",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"r.name",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"(SELECT count(*)::int FROM sim_groups sg JOIN sims s ON s.account_id=$1 AND s.id=sg.sim_id WHERE sg.account_id=$1 AND sg.group_id=r.id)",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::SimCodes =&gt; (</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sim_codes",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"r.code",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"(SELECT count(*)::int FROM sims s WHERE s.account_id=$1 AND s.sim_code_id=r.code)",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 36 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 37 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 38 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 39 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 40 | <code>pub(super) struct Lookup {</code> | Khai báo `struct` `Lookup` để nhóm các trường hoặc phần tử thành một kiểu. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) user_text: String,</code> | Trường hoặc tham số `user_text` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) bindings: Vec&lt;Binding&gt;,</code> | Trường hoặc tham số `bindings` có kiểu `Vec<Binding>` là danh sách có thể tăng độ dài. |
| 43 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 44 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 45 | <code>impl Lookup {</code> | Bắt đầu khối impl cho `Lookup`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn validate(&amp;self) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `validate`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut slots = HashSet::new();</code> | `let mut` gắn tên `slots` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.user_text.encode_utf16().count() &gt; 20000</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.bindings.len() &gt; 400</code> | || mở closure không nhận đối số. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.bindings.iter().any(&#124;binding&#124; {</code> | Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!short_text(&amp;binding.slot, 200)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !short_text(&amp;binding.label, 200)</code> | || mở closure không nhận đối số. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !short_text(&amp;binding.requested, 200)</code> | || mở closure không nhận đối số. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !slots.insert(&amp;binding.slot)</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. || mở closure không nhận đối số. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Ngữ cảnh tài nguyên không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 61 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn set(&amp;mut self, binding: Binding) {</code> | Khai báo hàm `set`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.bindings</code> | Đưa tên `self.bindings` vào scope từ nhóm use đang mở. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.retain(&#124;existing&#124; existing.slot != binding.slot);</code> | Bỏ các phần tử không đáp ứng điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.bindings.push(binding);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 67 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn bound(&amp;self, slot: &amp;str) -&gt; Option&lt;&amp;Binding&gt; {</code> | Khai báo hàm `bound`. Phần sau -> là kiểu kết quả `Option<&Binding>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.bindings.iter().find(&#124;binding&#124; binding.slot == slot)</code> | Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 73 | <code>fn short_text(value: &amp;str, limit: usize) -&gt; bool {</code> | Khai báo hàm `short_text`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;!value.trim().is_empty() &amp;&amp; value.encode_utf16().count() &lt;= limit</code> | Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 75 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 77 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 78 | <code>#[serde(deny_unknown_fields)]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 79 | <code>pub(super) struct Binding {</code> | Khai báo `struct` `Binding` để nhóm các trường hoặc phần tử thành một kiểu. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) slot: String,</code> | Trường hoặc tham số `slot` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) resource: Resource,</code> | Trường hoặc tham số `resource` có kiểu `Resource`. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) requested: String,</code> | Trường hoặc tham số `requested` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) label: String,</code> | Trường hoặc tham số `label` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 85 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 86 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 87 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 88 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 89 | <code>pub(super) struct Candidate {</code> | Khai báo `struct` `Candidate` để nhóm các trường hoặc phần tử thành một kiểu. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) label: String,</code> | Trường hoặc tham số `label` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) sim_count: i32,</code> | Trường hoặc tham số `sim_count` có kiểu `i32`, số nguyên có dấu 32 bit. |
| 93 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 94 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 95 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 96 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 97 | <code>pub(super) struct SelectedChoice {</code> | Khai báo `struct` `SelectedChoice` để nhóm các trường hoặc phần tử thành một kiểu. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) request_id: Uuid,</code> | Trường hoặc tham số `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) candidate_id: Uuid,</code> | Trường hoặc tham số `candidate_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 100 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 101 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 102 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 103 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 104 | <code>pub(super) struct Resolution {</code> | Khai báo `struct` `Resolution` để nhóm các trường hoặc phần tử thành một kiểu. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) version: u8,</code> | Trường hoặc tham số `version` có kiểu `u8`. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) resource: Resource,</code> | Trường hoặc tham số `resource` có kiểu `Resource`. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) requested: String,</code> | Trường hoặc tham số `requested` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) slot: String,</code> | Trường hoặc tham số `slot` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) candidates: Vec&lt;Candidate&gt;,</code> | Trường hoặc tham số `candidates` có kiểu `Vec<Candidate>` là danh sách có thể tăng độ dài. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) notices: Vec&lt;String&gt;,</code> | Trường hoặc tham số `notices` có kiểu `Vec<String>` là danh sách có thể tăng độ dài. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) status: String,</code> | Trường hoặc tham số `status` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) intent: Intent,</code> | Trường hoặc tham số `intent` có kiểu `Intent`. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) context: Lookup,</code> | Trường hoặc tham số `context` có kiểu `Lookup`. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) selected_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `selected_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) import_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `import_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) selection: Option&lt;SelectedChoice&gt;,</code> | Trường hoặc tham số `selection` có kiểu `Option<SelectedChoice>` cho phép có dữ liệu hoặc None. |
| 121 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 123 | <code>impl Resolution {</code> | Bắt đầu khối impl cho `Resolution`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn validate(&amp;self) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `validate`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.context.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match &amp;self.intent {</code> | Phân nhánh theo pattern của giá trị. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Intent::Query { input } =&gt; input.validate()?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Intent::Command { command } =&gt; command.validate()?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut candidates = HashSet::new();</code> | `let mut` gắn tên `candidates` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if self.version != 1</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !short_text(&amp;self.requested, 200)</code> | || mở closure không nhận đối số. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !short_text(&amp;self.slot, 200)</code> | || mở closure không nhận đối số. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.candidates.len() &gt; 5</code> | || mở closure không nhận đối số. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self.notices.len() &gt; 20</code> | || mở closure không nhận đối số. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self</code> | || mở closure không nhận đối số. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.notices</code> | Gọi phương thức `notices` trên giá trị của dòng trước trong chuỗi xử lý. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;notice&#124; notice.encode_utf16().count() &gt; 2000)</code> | Cặp dấu thẳng bao đối số của closure. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; self</code> | || mở closure không nhận đối số. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.candidates</code> | Gọi phương thức `candidates` trên giá trị của dòng trước trong chuỗi xử lý. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;c&#124; !short_text(&amp;c.label, 200) &#124;&#124; c.sim_count &lt; 0 &#124;&#124; !candidates.insert(c.id))</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Lựa chọn không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match (&amp;*self.status, self.selected_id, &amp;self.selection) {</code> | Phân nhánh theo pattern của giá trị. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("pending", None, None) =&gt; Ok(()),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("selected", Some(id), Some(choice))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if id == choice.candidate_id &amp;&amp; candidates.contains(&amp;id) =&gt;</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; Err(ApiError::bad("Lựa chọn không hợp lệ")),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 157 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn public(&amp;self) -&gt; Value {</code> | Khai báo hàm `public`. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut preview = json!({"id":self.id,"resource":self.resource,"requested":self.requested,</code> | `let mut` gắn tên `preview` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"slot":self.slot,"candidates":self.candidates,"notices":self.notices,"status":self.status});</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(id) = self.selected_id {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview["selectedId"] = json!(id);</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;preview</code> | Đưa tên `preview` từ nhóm use vào scope của file. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 166 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 167 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 168 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 169 | <code>#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 170 | <code>pub(super) enum Intent {</code> | Khai báo `enum` `Intent` để định nghĩa tập biến thể hữu hạn. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Query { input: Box&lt;query::Input&gt; },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Command { command: Box&lt;domain::Command&gt; },</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 173 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 174 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 175 | <code>#[derive(Debug)]</code> | Thuộc tính derive sinh phần cài các trait `Debug` cho kiểu kế tiếp. |
| 176 | <code>pub(super) struct Required {</code> | Khai báo `struct` `Required` để nhóm các trường hoặc phần tử thành một kiểu. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resource: Resource,</code> | Trường hoặc tham số `resource` có kiểu `Resource`. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;target: String,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;slot: String,</code> | Trường hoặc tham số `slot` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;candidates: Vec&lt;Candidate&gt;,</code> | Trường hoặc tham số `candidates` có kiểu `Vec<Candidate>` là danh sách có thể tăng độ dài. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;notice: &amp;'static str,</code> | Trường hoặc tham số `notice` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 182 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 183 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 184 | <code>impl Required {</code> | Bắt đầu khối impl cho `Required`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn new(</code> | Khai báo hàm `new`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource: Resource,</code> | Trường hoặc tham số `resource` có kiểu `Resource`. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: &amp;str,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `&str` là tham chiếu mượn để đọc. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot: &amp;str,</code> | Trường hoặc tham số `slot` có kiểu `&str` là tham chiếu mượn để đọc. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidates: Vec&lt;Candidate&gt;,</code> | Trường hoặc tham số `candidates` có kiểu `Vec<Candidate>` là danh sách có thể tăng độ dài. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notice: &amp;'static str,</code> | Trường hoặc tham số `notice` có kiểu `&'static str` là tham chiếu mượn để đọc. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource,</code> | Đưa tên `resource` từ nhóm use vào scope của file. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target: target.to_owned(),</code> | Gán `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot: slot.to_owned(),</code> | Gán `slot` từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidates,</code> | Đưa tên `candidates` từ nhóm use vào scope của file. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notice,</code> | Đưa tên `notice` từ nhóm use vào scope của file. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 200 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) fn resolution(</code> | Khai báo hàm `resolution`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self,</code> | Đưa tên `self` từ nhóm use vào scope của file. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;intent: Intent,</code> | Trường hoặc tham số `intent` có kiểu `Intent`. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;context: Lookup,</code> | Trường hoặc tham số `context` có kiểu `Lookup`. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;import_id: Option&lt;Uuid&gt;,</code> | Trường hoặc tham số `import_id` có kiểu `Option<Uuid>` cho phép có dữ liệu hoặc None. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Resolution {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Resolution {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;version: 1,</code> | Gán `version` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid::new_v4(),</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid::new_v4()`. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource: self.resource,</code> | Gán `resource` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;requested: self.target,</code> | Gán `requested` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot: self.slot,</code> | Gán `slot` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidates: self.candidates,</code> | Gán `candidates` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;notices: vec![self.notice.to_owned()],</code> | Gán `notices` từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: "pending".to_owned(),</code> | Gán `status` từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;selected_id: None,</code> | Trường hoặc tham số `selected_id` có kiểu `None`. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;selection: None,</code> | Trường hoặc tham số `selection` có kiểu `None`. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;intent,</code> | Đưa tên `intent` từ nhóm use vào scope của file. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;context,</code> | Đưa tên `context` từ nhóm use vào scope của file. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;import_id,</code> | Đưa tên `import_id` từ nhóm use vào scope của file. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 223 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 224 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 225 | <code>pub(super) enum Failure {</code> | Khai báo `enum` `Failure` để định nghĩa tập biến thể hữu hạn. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Api(ApiError),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Required(Required),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 228 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 229 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 230 | <code>impl From&lt;ApiError&gt; for Failure {</code> | Bắt đầu khối impl cho `From<ApiError> for Failure`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from(error: ApiError) -&gt; Self {</code> | Khai báo hàm `from`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Api(error)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 234 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 236 | <code>impl From&lt;sqlx::Error&gt; for Failure {</code> | Bắt đầu khối impl cho `From<sqlx::Error> for Failure`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn from(error: sqlx::Error) -&gt; Self {</code> | Khai báo hàm `from`. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self::Api(error.into())</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 240 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 241 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 242 | <code>pub(super) type Work&lt;T&gt; = Result&lt;T, Failure&gt;;</code> | Khai báo `type` `Work` để đặt bí danh cho kiểu có sẵn. |
| 243 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 244 | <code>pub(super) fn normal(value: &amp;str) -&gt; String {</code> | Khai báo hàm `normal`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;value</code> | Đưa tên `value` từ nhóm use vào scope của file. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.nfc()</code> | Gọi phương thức `nfc` trên giá trị của dòng trước trong chuỗi xử lý. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flat_map(char::to_lowercase)</code> | Gọi phương thức `flat_map` trên giá trị của dòng trước trong chuỗi xử lý. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;String&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.split(&#124;c: char&#124; c.is_whitespace() &#124;&#124; c == '\u{feff}')</code> | Tách chuỗi thành các phần theo dấu phân cách. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;part&#124; !part.is_empty())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm chuỗi hoặc collection rỗng. Cặp dấu thẳng bao đối số của closure. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join(" ")</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 253 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 254 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 255 | <code>const SQL_SPACE: &amp;str =</code> | Khai báo `const` `SQL_SPACE` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;"[\\s\u{00a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]+";</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 257 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 258 | <code>pub(super) fn sql_normal(column: &amp;'static str) -&gt; String {</code> | Khai báo hàm `sql_normal`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!("lower(trim(regexp_replace(normalize({column}, NFC), '{SQL_SPACE}', ' ', 'g')))")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 260 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 261 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 262 | <code>pub(super) fn like(value: &amp;str) -&gt; String {</code> | Khai báo hàm `like`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut pattern = String::from("%");</code> | `let mut` gắn tên `pattern` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for character in value.chars() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if matches!(character, '\\' &#124; '%' &#124; '_') {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pattern.push('\\');</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;pattern.push(character);</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pattern.push('%');</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pattern</code> | Đưa tên `pattern` từ nhóm use vào scope của file. |
| 272 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 273 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 274 | <code>pub(super) fn has_literal(user: &amp;str, target: &amp;str) -&gt; bool {</code> | Khai báo hàm `has_literal`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;static BEFORE: LazyLock&lt;Regex&gt; =</code> | Khai báo `static` `BEFORE` để giữ một giá trị tồn tại trong toàn thời gian chạy. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LazyLock::new(&#124;&#124; Regex::new(r"[\p{L}\p{N}_][._/+@:#-]*$").unwrap());</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. || mở closure không nhận đối số. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;static AFTER: LazyLock&lt;Regex&gt; =</code> | Khai báo `static` `AFTER` để giữ một giá trị tồn tại trong toàn thời gian chạy. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;LazyLock::new(&#124;&#124; Regex::new(r"^[._/+@:#-]*[\p{L}\p{N}_]").unwrap());</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. || mở closure không nhận đối số. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let source = normal(user);</code> | `let` gắn tên `source` với kết quả biểu thức bên phải. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let target = normal(target);</code> | `let` gắn tên `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) với kết quả biểu thức bên phải. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;!target.is_empty()</code> | Kiểm chuỗi hoặc collection rỗng. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; source.match_indices(&amp;target).any(&#124;(start, _)&#124; {</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;!BEFORE.is_match(&amp;source[..start]) &amp;&amp; !AFTER.is_match(&amp;source[start + target.len()..])</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 285 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 286 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 287 | <code>fn fold(value: &amp;str) -&gt; String {</code> | Khai báo hàm `fold`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;normal(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.nfd()</code> | Gọi phương thức `nfd` trên giá trị của dòng trước trong chuỗi xử lý. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;&amp;c&#124; !is_combining_mark(c))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;c&#124; if c == 'đ' { 'd' } else { c })</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 293 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 294 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 295 | <code>fn distance(a: &amp;str, b: &amp;str) -&gt; usize {</code> | Khai báo hàm `distance`. Phần sau -> là kiểu kết quả `usize`, số nguyên không dấu dùng cho chỉ số và độ dài. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let b: Vec&lt;_&gt; = b.chars().collect();</code> | `let` gắn tên `b` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut previous: Vec&lt;_&gt; = (0..=b.len()).collect();</code> | `let mut` gắn tên `previous` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut next = previous.clone();</code> | `let mut` gắn tên `next` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (i, a) in a.chars().enumerate() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;next[0] = i + 1;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (j, &amp;b) in b.iter().enumerate() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Tạo iterator mượn các phần tử. Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;next[j + 1] = (next[j] + 1)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.min(previous[j + 1] + 1)</code> | Gọi phương thức `min` trên giá trị của dòng trước trong chuỗi xử lý. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.min(previous[j] + usize::from(a != b));</code> | Gọi phương thức `min` trên giá trị của dòng trước trong chuỗi xử lý. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;std::mem::swap(&amp;mut previous, &amp;mut next);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;previous[b.len()]</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 309 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 310 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 311 | <code>pub(super) async fn by_id(</code> | Khai báo hàm `by_id`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resource: Resource,</code> | Trường hoặc tham số `resource` có kiểu `Resource`. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 316 | <code>) -&gt; ApiResult&lt;Option&lt;(String, Option&lt;String&gt;)&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (table, label, _) = resource.sql_spec();</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(sqlx::query_as(&amp;format!(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT {label},r.description FROM {table} r WHERE r.account_id=$1 AND r.id=$2"</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?)</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 325 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 326 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 327 | <code>pub(super) async fn resolve(</code> | Khai báo hàm `resolve`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resource: Resource,</code> | Trường hoặc tham số `resource` có kiểu `Resource`. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;target: &amp;str,</code> | Trường hoặc tham số `target` (đối tượng được xử lý trong lần sync hoặc lệnh AI) có kiểu `&str` là tham chiếu mượn để đọc. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;slot: &amp;str,</code> | Trường hoặc tham số `slot` có kiểu `&str` là tham chiếu mượn để đọc. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;context: &amp;Lookup,</code> | Trường hoặc tham số `context` có kiểu `&Lookup` là tham chiếu mượn để đọc. |
| 334 | <code>) -&gt; Work&lt;Binding&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;context.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !short_text(target, 200) &#124;&#124; !short_text(slot, 200) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Ngữ cảnh tài nguyên không hợp lệ").into());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(binding) = context.bound(slot) {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if binding.resource != resource &#124;&#124; binding.requested != target {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict("Phạm vi đã chọn không còn khớp").into());</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let current = by_id(db, account, resource, binding.id).await?;</code> | `let` gắn tên `current` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if current.as_ref().map(&#124;(label, _)&#124; label) != Some(&amp;binding.label) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::conflict("Tài nguyên đã đổi tên hoặc bị xoá; hãy chọn lại").into(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(binding.clone());</code> | Kết thúc hàm ngay và trả giá trị cho caller. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !has_literal(&amp;context.user_text, target) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ApiError::bad("Tên tài nguyên không có trong yêu cầu hiện tại; hãy chọn rõ").into(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (table, label, count) = resource.sql_spec();</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let normalized = sql_normal(label);</code> | `let` gắn tên `normalized` với kết quả biểu thức bên phải. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let exact: Vec&lt;(Uuid, String, i32)&gt; = sqlx::query_as(&amp;format!(</code> | `let` gắn tên `exact` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<(Uuid, String, i32)>` là danh sách có thể tăng độ dài. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT r.id,{label},{count} FROM {table} r WHERE r.account_id=$1 AND (r.id::text=$2 OR {normalized}=$3) ORDER BY {label},r.id LIMIT 6"))</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(target).bind(normal(target)).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if exact.len() == 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (id, label, _) = exact.into_iter().next().expect("one exact row");</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo iterator từ giá trị được chuyển ownership. Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(Binding {</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource,</code> | Đưa tên `resource` từ nhóm use vào scope của file. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;requested: target.to_owned(),</code> | Gán `requested` từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot: slot.to_owned(),</code> | Gán `slot` từ biểu thức bên phải trong struct hoặc tham số có tên. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Đưa tên `id` từ nhóm use vào scope của file. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;label,</code> | Đưa tên `label` từ nhóm use vào scope của file. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !exact.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(Failure::Required(Required::new(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource,</code> | Đưa tên `resource` từ nhóm use vào scope của file. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Đưa tên `target` từ nhóm use vào scope của file. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot,</code> | Đưa tên `slot` từ nhóm use vào scope của file. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidates(exact),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Nhiều tên trùng sau chuẩn hoá; hãy chọn đúng tài nguyên.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let total: i64 = sqlx::query_scalar(&amp;format!(</code> | `let` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. Kiểu được khai báo là `i64`, số nguyên có dấu 64 bit. Tạo truy vấn trả về một cột mỗi hàng. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT count(*) FROM {table} r WHERE r.account_id=$1"</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1` lúc thực thi. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if total &gt; 2000 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(Failure::Required(Required::new(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource,</code> | Đưa tên `resource` từ nhóm use vào scope của file. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Đưa tên `target` từ nhóm use vào scope của file. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot,</code> | Đưa tên `slot` từ nhóm use vào scope của file. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vec![],</code> | Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Có hơn 2000 tên; hãy nhập rõ hơn hoặc dùng bảng tìm kiếm phân trang.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let names: Vec&lt;(Uuid, String, i32)&gt; = sqlx::query_as(&amp;format!("SELECT r.id,{label},{count} FROM {table} r WHERE r.account_id=$1 ORDER BY {label},r.id LIMIT 2001"))</code> | `let` gắn tên `names` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<(Uuid, String, i32)>` là danh sách có thể tăng độ dài. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).fetch_all(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let wanted = fold(target);</code> | `let` gắn tên `wanted` với kết quả biểu thức bên phải. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut scored: Vec&lt;_&gt; = names</code> | `let mut` gắn tên `scored` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;row&#124; {</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Cặp dấu thẳng bao đối số của closure. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let name = fold(&amp;row.1);</code> | `let` gắn tên `name` với kết quả biểu thức bên phải. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let prefix = !wanted.is_empty() &amp;&amp; name.starts_with(&amp;wanted);</code> | `let` gắn tên `prefix` với kết quả biểu thức bên phải. Kiểm chuỗi hoặc collection rỗng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let score = distance(&amp;wanted, &amp;name) as f64</code> | `let` gắn tên `score` với kết quả biểu thức bên phải. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/ wanted.chars().count().max(name.chars().count()).max(1) as f64;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(prefix &#124;&#124; score &lt;= 0.4).then_some((row, prefix, score))</code> | || cho điều kiện đúng khi ít nhất một vế đúng. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;scored.sort_by(&#124;a, b&#124; {</code> | Sắp xếp theo kết quả phép so sánh do closure cung cấp. Cặp dấu thẳng bao đối số của closure. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;b.1.cmp(&amp;a.1)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.then(a.2.total_cmp(&amp;b.2))</code> | Gọi phương thức `then` trên giá trị của dòng trước trong chuỗi xử lý. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.then_with(&#124;&#124; normal(&amp;a.0.1).cmp(&amp;normal(&amp;b.0.1)))</code> | || mở closure không nhận đối số. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.then(a.0.0.cmp(&amp;b.0.0))</code> | Gọi phương thức `then` trên giá trị của dòng trước trong chuỗi xử lý. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Err(Failure::Required(Required::new(</code> | Bọc lỗi vào Result để caller xử lý theo kiểu. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource,</code> | Đưa tên `resource` từ nhóm use vào scope của file. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;target,</code> | Đưa tên `target` từ nhóm use vào scope của file. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot,</code> | Đưa tên `slot` từ nhóm use vào scope của file. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;candidates(scored.into_iter().take(5).map(&#124;(row, _, _)&#124; row).collect()),</code> | Tạo iterator từ giá trị được chuyển ownership. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Không tìm thấy tên chính xác. Gợi ý chưa được chọn.",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 421 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 422 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 423 | <code>fn candidates(rows: Vec&lt;(Uuid, String, i32)&gt;) -&gt; Vec&lt;Candidate&gt; {</code> | Khai báo hàm `candidates`. Phần sau -> là kiểu kết quả `Vec<Candidate>` là danh sách có thể tăng độ dài. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rows.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.take(5)</code> | Gọi phương thức `take` trên giá trị của dòng trước trong chuỗi xử lý. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(id, label, sim_count)&#124; Candidate {</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Đưa tên `id` từ nhóm use vào scope của file. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;label,</code> | Đưa tên `label` từ nhóm use vào scope của file. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_count,</code> | Đưa tên `sim_count` từ nhóm use vào scope của file. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 432 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 433 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 434 | <code>pub(super) async fn verify_choice(</code> | Khai báo hàm `verify_choice`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution: &amp;Resolution,</code> | Trường hoặc tham số `resolution` có kiểu `&Resolution` là tham chiếu mượn để đọc. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 439 | <code>) -&gt; ApiResult&lt;Binding&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;resolution.validate()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let candidate = resolution</code> | `let` gắn tên `candidate` với kết quả biểu thức bên phải. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.candidates</code> | Gọi phương thức `candidates` trên giá trị của dòng trước trong chuỗi xử lý. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;candidate&#124; candidate.id == id)</code> | Cặp dấu thẳng bao đối số của closure. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;_&#124; resolution.selected_id.is_none() &#124;&#124; resolution.selected_id == Some(id))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm tra Option đang vắng mặt. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("Ứng viên không thuộc lựa chọn"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let current = by_id(db, account, resolution.resource, id).await?;</code> | `let` gắn tên `current` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if current.as_ref().map(&#124;(label, _)&#124; label) != Some(&amp;candidate.label) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Tài nguyên đã đổi tên hoặc bị xoá; hãy chọn lại",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Binding {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resource: resolution.resource,</code> | Gán `resource` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;requested: resolution.requested.clone(),</code> | Gán `requested` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;slot: resolution.slot.clone(),</code> | Gán `slot` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Đưa tên `id` từ nhóm use vào scope của file. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;label: candidate.label.clone(),</code> | Gán `label` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 460 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
