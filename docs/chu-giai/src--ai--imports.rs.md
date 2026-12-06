# Chú giải src/ai/imports.rs

Kiểm tra và lưu đợt import có khóa request, theo giới hạn hội thoại và tài khoản.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/ai/imports.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::collections::HashSet;</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json,</code> | Đưa tên `Json` từ nhóm use vào scope của file. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{Path, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::StatusCode,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::IntoResponse,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 9 | <code>use serde::{Deserialize, Serialize};</code> | Đưa tên vào scope từ `serde`, trait và macro chuyển đổi dữ liệu có cấu trúc. |
| 10 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 11 | <code>use sha2::{Digest, Sha256};</code> | Đưa tên vào scope từ `sha2`, module hoặc crate chỉ rõ trong đường dẫn. |
| 12 | <code>use sqlx::{PgConnection, Row};</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 13 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 14 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 15 | <code>use crate::{</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::Account,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;error::{ApiError, ApiResult},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;query::Params,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 20 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 21 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 22 | <code>use super::{Page, Slot, ensure_conversation, iso, locked_conversation, touch, uuid};</code> | Đưa tên vào scope từ `super`, module cha. |
| 23 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 24 | <code>#[derive(Clone, Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Clone`, `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 25 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 26 | <code>pub(super) struct ImportRow {</code> | Khai báo `struct` `ImportRow` để nhóm các trường hoặc phần tử thành một kiểu. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;row: i32,</code> | Trường hoặc tham số `row` (một bản ghi do SQL trả về) có kiểu `i32`, số nguyên có dấu 32 bit. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) phone: Option&lt;String&gt;,</code> | Trường hoặc tham số `phone` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) imsi: Option&lt;String&gt;,</code> | Trường hoặc tham số `imsi` (mã nhận dạng thuê bao, giữ dạng chuỗi) có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;internal_imsi: Option&lt;String&gt;,</code> | Trường hoặc tham số `internal_imsi` có kiểu `Option<String>` cho phép có dữ liệu hoặc None. |
| 34 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 36 | <code>#[derive(Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 37 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 38 | <code>struct Mapping {</code> | Khai báo `struct` `Mapping` để nhóm các trường hoặc phần tử thành một kiểu. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;phone: Option&lt;i32&gt;,</code> | Trường hoặc tham số `phone` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;imsi: Option&lt;i32&gt;,</code> | Trường hoặc tham số `imsi` (mã nhận dạng thuê bao, giữ dạng chuỗi) có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(default, skip_serializing_if = "Option::is_none")]</code> | Serde dùng giá trị mặc định khi trường bị bỏ khỏi dữ liệu đầu vào. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;internal_imsi: Option&lt;i32&gt;,</code> | Trường hoặc tham số `internal_imsi` có kiểu `Option<i32>` cho phép có dữ liệu hoặc None. |
| 45 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 46 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 47 | <code>#[derive(Debug, Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Debug`, `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 48 | <code>#[serde(rename_all = "camelCase", deny_unknown_fields)]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 49 | <code>pub(super) struct Input {</code> | Khai báo `struct` `Input` để nhóm các trường hoặc phần tử thành một kiểu. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;request_id: String,</code> | Trường hoặc tham số `request_id` (UUID dùng để phát hiện gửi lại cùng yêu cầu) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;filename: String,</code> | Trường hoặc tham số `filename` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sheet: String,</code> | Trường hoặc tham số `sheet` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;mapping: Mapping,</code> | Trường hoặc tham số `mapping` có kiểu `Mapping`. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub(super) rows: Vec&lt;ImportRow&gt;,</code> | Trường hoặc tham số `rows` (danh sách bản ghi hoặc dữ liệu đã import) có kiểu `Vec<ImportRow>` là danh sách có thể tăng độ dài. |
| 55 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 56 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 57 | <code>#[derive(Deserialize, Serialize)]</code> | Thuộc tính derive sinh phần cài các trait `Deserialize`, `Serialize` cho kiểu kế tiếp. |
| 58 | <code>#[serde(rename_all = "camelCase")]</code> | Serde ánh xạ tên giữa Rust và dữ liệu ngoài, giữ đúng quy ước khóa JSON của API. |
| 59 | <code>struct ResolvedRow {</code> | Khai báo `struct` `ResolvedRow` để nhóm các trường hoặc phần tử thành một kiểu. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[serde(flatten)]</code> | Thuộc tính Serde kiểm soát cách đọc hoặc ghi JSON của cấu trúc kế tiếp. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input: ImportRow,</code> | Trường hoặc tham số `input` có kiểu `ImportRow`. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sim_id: Uuid,</code> | Trường hoặc tham số `sim_id` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 63 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 64 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 65 | <code>pub(super) fn normalize_identifier(value: &amp;str) -&gt; String {</code> | Khai báo hàm `normalize_identifier`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;value</code> | Đưa tên `value` từ nhóm use vào scope của file. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chars()</code> | Gọi phương thức `chars` trên giá trị của dòng trước trong chuỗi xử lý. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;&amp;c&#124; !c.is_whitespace() &amp;&amp; !matches!(c, '(' &#124; ')' &#124; '.' &#124; '-' &#124; '\u{feff}'))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 70 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 71 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 72 | <code>pub(super) fn phone_forms(value: &amp;str) -&gt; Vec&lt;String&gt; {</code> | Khai báo hàm `phone_forms`. Phần sau -> là kiểu kết quả `Vec<String>` là danh sách có thể tăng độ dài. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut forms = vec![value.to_owned()];</code> | `let mut` gắn tên `forms` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(local) = value</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.trim_start_matches('+')</code> | Gọi phương thức `trim_start_matches` trên giá trị của dòng trước trong chuỗi xử lý. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.strip_prefix("84")</code> | Gọi phương thức `strip_prefix` trên giá trị của dòng trước trong chuỗi xử lý. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;n&#124; digits(n, 9, 10))</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;forms.extend([</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("84{local}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("+84{local}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("0{local}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else if let Some(local) = value.strip_prefix('0').filter(&#124;n&#124; digits(n, 9, 10)) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;forms.extend([format!("84{local}"), format!("+84{local}")]);</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;forms.sort();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;forms.dedup();</code> | Gộp phần tử trùng kề nhau trong dãy. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;forms</code> | Đưa tên `forms` từ nhóm use vào scope của file. |
| 90 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 91 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 92 | <code>fn digits(value: &amp;str, min: usize, max: usize) -&gt; bool {</code> | Khai báo hàm `digits`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(min..=max).contains(&amp;value.len()) &amp;&amp; value.bytes().all(&#124;byte&#124; byte.is_ascii_digit())</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 94 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 95 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 96 | <code>fn input_error(path: &amp;str, error: impl Into&lt;String&gt;) -&gt; ApiError {</code> | Khai báo hàm `input_error`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::bad("Dữ liệu nhập không hợp lệ")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_field("issues", json!([{"path":path,"message":error.into()}]))</code> | Bổ sung một khóa JSON vào lỗi trả cho client. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 99 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 100 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 101 | <code>impl ImportRow {</code> | Bắt đầu khối impl cho `ImportRow`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn normalize(&amp;mut self) -&gt; bool {</code> | Khai báo hàm `normalize`. Phần sau -> là kiểu kết quả `bool`, giá trị đúng hoặc sai. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for value in [&amp;mut self.phone, &amp;mut self.imsi, &amp;mut self.internal_imsi]</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;*value = normalize_identifier(value);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(1..=1_048_576).contains(&amp;self.row)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; (self.phone.is_some() &#124;&#124; self.imsi.is_some() &#124;&#124; self.internal_imsi.is_some())</code> | Kiểm tra Option có chứa giá trị. && đòi cả hai vế đúng và có cơ chế đoản mạch. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.phone</code> | Gọi phương thức `phone` trên giá trị của dòng trước trong chuỗi xử lý. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none_or(&#124;value&#124; digits(value.strip_prefix('+').unwrap_or(value), 9, 15))</code> | Lấy giá trị nếu có, dùng mặc định nếu thiếu hoặc lỗi. Cặp dấu thẳng bao đối số của closure. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self.imsi.as_ref().is_none_or(&#124;value&#124; digits(value, 15, 15))</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;&amp; self</code> | && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.internal_imsi</code> | Gọi phương thức `internal_imsi` trên giá trị của dòng trước trong chuỗi xử lý. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_none_or(&#124;value&#124; digits(value, 10, 10))</code> | Cặp dấu thẳng bao đối số của closure. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 121 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 123 | <code>fn reject_nulls(value: &amp;Value, path: &amp;str) -&gt; ApiResult&lt;()&gt; {</code> | Khai báo hàm `reject_nulls`. Phần sau -> là kiểu kết quả `ApiResult<()>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(object) = value.as_object() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Kiểm JSON là object và mượn bảng trường. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (key, value) in object {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if value.is_null() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{path}.{key}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Định danh không hợp lệ",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 135 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 136 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 137 | <code>pub(super) fn parse_input(value: Value) -&gt; ApiResult&lt;Input&gt; {</code> | Khai báo hàm `parse_input`. Phần sau -> là kiểu kết quả `ApiResult<Input>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;reject_nulls(&amp;value["mapping"], "mapping")?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(rows) = value["rows"].as_array() {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. Kiểm JSON là mảng và mượn danh sách phần tử. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (index, row) in rows.iter().enumerate() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Tạo iterator mượn các phần tử. Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reject_nulls(row, &amp;format!("rows.{index}"))?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut input: Input =</code> | `let mut` gắn tên `input` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Input`. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serde_json::from_value(value).map_err(&#124;error&#124; input_error("", error.to_string()))?;</code> | Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Tạo String từ dạng hiển thị của giá trị. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;uuid(&amp;input.request_id).map_err(&#124;_&#124; input_error("requestId", "Mã yêu cầu không hợp lệ"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input.filename = input.filename.trim().to_owned();</code> | Cập nhật `input.filename` bằng toán tử `=` từ kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;input.sheet = input.sheet.trim().to_owned();</code> | Cập nhật `input.sheet` bằng toán tử `=` từ kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if input.filename.is_empty()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; input.filename.encode_utf16().count() &gt; 255</code> | || mở closure không nhận đối số. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; input.filename.chars().any(&#124;c&#124; c &lt; ' ')</code> | Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; !input</code> | || mở closure không nhận đối số. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filename</code> | Gọi phương thức `filename` trên giá trị của dòng trước trong chuỗi xử lý. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rsplit_once('.')</code> | Gọi phương thức `rsplit_once` trên giá trị của dòng trước trong chuỗi xử lý. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;(_, extension)&#124; {</code> | Kiểm điều kiện chỉ khi Option chứa Some. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;["xlsx", "xls", "csv"].contains(&amp;extension.to_ascii_lowercase().as_str())</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Đổi chữ ASCII về thường để so sánh mã giao thức. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"filename",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Tên tệp Excel hoặc CSV không hợp lệ",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if input.sheet.is_empty() &#124;&#124; input.sheet.encode_utf16().count() &gt; 100 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error("sheet", "Tên trang tính không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = [</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;input.mapping.phone,</code> | Đưa tên `input.mapping.phone` vào scope từ nhóm use đang mở. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;input.mapping.imsi,</code> | Đưa tên `input.mapping.imsi` vào scope từ nhóm use đang mở. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;input.mapping.internal_imsi,</code> | Đưa tên `input.mapping.internal_imsi` vào scope từ nhóm use đang mở. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut indexes = HashSet::new();</code> | `let mut` gắn tên `indexes` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if columns.iter().all(Option::is_none)</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Tạo iterator mượn các phần tử. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; columns</code> | || mở closure không nhận đối số. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_iter()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flatten()</code> | Bỏ một lớp lồng trong Option hoặc iterator. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;index&#124; !(0..=16383).contains(&amp;index) &#124;&#124; !indexes.insert(index))</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Ghi mục mới theo khóa hoặc vị trí vào collection. Cặp dấu thẳng bao đối số của closure. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"mapping",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Cần chọn các cột định danh khác nhau",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut row_ids = HashSet::new();</code> | `let mut` gắn tên `row_ids` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if input.rows.is_empty() &#124;&#124; input.rows.len() &gt; 500 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error("rows", "Gửi từ 1 đến 500 dòng"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for (index, row) in input.rows.iter_mut().enumerate() {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !row.normalize() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("rows.{index}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Dòng cần ít nhất một định danh hợp lệ",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !row_ids.insert(row.row) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Ghi mục mới theo khóa hoặc vị trí vào collection. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(input_error("rows", "Số dòng bị trùng"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(input)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 200 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 201 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 202 | <code>type Identity = (Uuid, String, Option&lt;String&gt;, Option&lt;String&gt;);</code> | Khai báo `type` `Identity` để đặt bí danh cho kiểu có sẵn. |
| 203 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 204 | <code>async fn resolve(</code> | Khai báo hàm `resolve`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rows: Vec&lt;ImportRow&gt;,</code> | Trường hoặc tham số `rows` (danh sách bản ghi hoặc dữ liệu đã import) có kiểu `Vec<ImportRow>` là danh sách có thể tăng độ dài. |
| 208 | <code>) -&gt; ApiResult&lt;Vec&lt;ResolvedRow&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let phones: Vec&lt;String&gt; = rows</code> | `let` gắn tên `phones` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<String>` là danh sách có thể tăng độ dài. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;row&#124; row.phone.as_deref())</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Mượn và dereference nội dung bên trong Option. Cặp dấu thẳng bao đối số của closure. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.flat_map(phone_forms)</code> | Gọi phương thức `flat_map` trên giá trị của dòng trước trong chuỗi xử lý. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let imsis: Vec&lt;&amp;str&gt; = rows.iter().filter_map(&#124;row&#124; row.imsi.as_deref()).collect();</code> | `let` gắn tên `imsis` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<&str>` là danh sách có thể tăng độ dài. Tạo iterator mượn các phần tử. Vừa biến đổi phần tử vừa bỏ các kết quả None. Mượn và dereference nội dung bên trong Option. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Cặp dấu thẳng bao đối số của closure. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let internals: Vec&lt;&amp;str&gt; = rows</code> | `let` gắn tên `internals` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<&str>` là danh sách có thể tăng độ dài. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;row&#124; row.internal_imsi.as_deref())</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Mượn và dereference nội dung bên trong Option. Cặp dấu thẳng bao đối số của closure. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let matches: Vec&lt;Identity&gt; = sqlx::query_as("SELECT id,phone_number,imsi,internal_imsi FROM sims</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE account_id=$1 AND (phone_number=ANY($2) OR imsi=ANY($3) OR internal_imsi=ANY($4)) ORDER BY id LIMIT 1501")</code> | Lọc hàng trước khi trả ra hoặc cập nhật. Ứng dụng bind `$1`, `$2`, `$3`, `$4` lúc thực thi. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(phones).bind(imsis).bind(internals).fetch_all(db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut issues = Vec::new();</code> | `let mut` gắn tên `issues` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut resolved = Vec::new();</code> | `let mut` gắn tên `resolved` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for row in rows {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut ids = Vec::new();</code> | `let mut` gắn tên `ids` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(phone) = &amp;row.phone {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let forms = phone_forms(phone);</code> | `let` gắn tên `forms` với kết quả biểu thức bên phải. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ids.push(unique(matches.iter().filter(&#124;sim&#124; forms.contains(&amp;sim.1))));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Tạo iterator mượn các phần tử. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Cặp dấu thẳng bao đối số của closure. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(imsi) = &amp;row.imsi {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ids.push(unique(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches.iter().filter(&#124;sim&#124; sim.2.as_ref() == Some(imsi)),</code> | Tạo iterator mượn các phần tử. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Cặp dấu thẳng bao đối số của closure. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Some(imsi) = &amp;row.internal_imsi {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ids.push(unique(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;matches.iter().filter(&#124;sim&#124; sim.3.as_ref() == Some(imsi)),</code> | Tạo iterator mượn các phần tử. Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. Cặp dấu thẳng bao đối số của closure. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if ids.is_empty() &#124;&#124; ids.iter().any(Option::is_none) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. Tạo iterator mượn các phần tử. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues.push(</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"row":row.row,"message":"Định danh không tìm thấy hoặc khớp nhiều SIM"}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if ids.iter().any(&#124;id&#124; *id != ids[0]) {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issues.push(json!({"row":row.row,"message":"Các định danh trên cùng dòng không thuộc cùng một SIM"}));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if let Some(sim_id) = ids[0] {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;resolved.push(ResolvedRow { input: row, sim_id });</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if !issues.is_empty() {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::with_status(</code> | Kết thúc hàm ngay và trả giá trị cho caller. Chọn status code HTTP cùng thông điệp lỗi. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNPROCESSABLE_ENTITY,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Danh sách có lỗi; chưa nhập dòng nào",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_field("issues", json!(issues)));</code> | Bổ sung một khóa JSON vào lỗi trả cho client. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(resolved)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 258 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 259 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 260 | <code>fn unique&lt;'a&gt;(mut matches: impl Iterator&lt;Item = &amp;'a Identity&gt;) -&gt; Option&lt;Uuid&gt; {</code> | Khai báo hàm `unique`. Phần sau -> là kiểu kết quả `Option<Uuid>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = matches.next()?.0;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;matches.next().is_none().then_some(id)</code> | Kiểm tra Option đang vắng mặt. |
| 263 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 264 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 265 | <code>pub(super) async fn source(</code> | Khai báo hàm `source`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: &amp;mut PgConnection,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `&mut PgConnection` là borrow có quyền sửa. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation: Uuid,</code> | Trường hoặc tham số `conversation` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;id: Uuid,</code> | Trường hoặc tham số `id` (khóa định danh duy nhất của bản ghi) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 270 | <code>) -&gt; ApiResult&lt;(String, Vec&lt;Uuid&gt;, usize)&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (name, stored): (String, Value) = sqlx::query_as(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT filename,rows FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 AND id=$3",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(conversation)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_optional(&amp;mut *db)</code> | Đọc tối đa một hàng. Nếu thiếu, trả về None. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; ApiError::bad("Danh sách nhập không thuộc hội thoại hiện tại"))?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. || mở closure không nhận đối số. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let original: Vec&lt;ResolvedRow&gt; =</code> | `let` gắn tên `original` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<ResolvedRow>` là danh sách có thể tăng độ dài. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serde_json::from_value(stored).map_err(&#124;_&#124; ApiError::bad("Danh sách nhập không hợp lệ"))?;</code> | Deserialize JSON Value sang cấu trúc Rust đang kỳ vọng. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if original.is_empty()</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm chuỗi hoặc collection rỗng. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; original.len() &gt; 500</code> | || mở closure không nhận đối số. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&#124;&#124; original.iter().any(&#124;item&#124; !item.input.clone().normalize())</code> | Tạo iterator mượn các phần tử. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Cặp dấu thẳng bao đối số của closure. || mở closure không nhận đối số. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad("Danh sách nhập không hợp lệ"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let current = resolve(</code> | `let` gắn tên `current` với kết quả biểu thức bên phải. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db,</code> | Đưa tên `db` từ nhóm use vào scope của file. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Đưa tên `account` từ nhóm use vào scope của file. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;original.iter().map(&#124;row&#124; row.input.clone()).collect(),</code> | Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Cặp dấu thẳng bao đối số của closure. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if current</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.zip(&amp;original)</code> | Gọi phương thức `zip` trên giá trị của dòng trước trong chuỗi xử lý. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;(a, b)&#124; a.sim_id != b.sim_id)</code> | Gọi phương thức `any` trên giá trị của dòng trước trong chuỗi xử lý. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::bad(</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Định danh trong danh sách đã thay đổi; cần nhập và duyệt lại",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let count = current.len();</code> | `let` gắn tên `count` với kết quả biểu thức bên phải. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut ids: Vec&lt;_&gt; = current.into_iter().map(&#124;row&#124; row.sim_id).collect();</code> | `let mut` gắn tên `ids` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. Tạo iterator từ giá trị được chuyển ownership. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Cặp dấu thẳng bao đối số của closure. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ids.sort();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ids.dedup();</code> | Gộp phần tử trùng kề nhau trong dãy. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((name, ids, count))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 308 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 309 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 310 | <code>fn summary(row: &amp;sqlx::postgres::PgRow) -&gt; ApiResult&lt;Value&gt; {</code> | Khai báo hàm `summary`. Phần sau -> là kiểu kết quả `ApiResult<Value>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(json!({"id":row.try_get::&lt;Uuid,_&gt;("id")?,</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"filename":row.try_get::&lt;String,_&gt;("filename")?,"sheet":row.try_get::&lt;String,_&gt;("sheet")?,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"rowCount":row.try_get::&lt;i32,_&gt;("row_count")?,"simCount":row.try_get::&lt;i32,_&gt;("sim_count")?,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"createdAt":iso(row.try_get("created_at")?)}))</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 315 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 316 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 317 | <code>pub(super) async fn create(</code> | Khai báo hàm `create`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(data): Json&lt;Value&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 322 | <code>) -&gt; ApiResult&lt;impl IntoResponse&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let input = parse_input(data)?;</code> | `let` gắn tên `input` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let request = uuid(&amp;input.request_id)?;</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Struct field order matches the original normalized workbook hash.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let canonical =</code> | `let` gắn tên `canonical` với kết quả biểu thức bên phải. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serde_json::to_vec(&amp;input).map_err(&#124;_&#124; ApiError::bad("Dữ liệu nhập không hợp lệ"))?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let digest = hex::encode(Sha256::digest(canonical));</code> | `let` gắn tên `digest` với kết quả biểu thức bên phải. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let conversation = locked_conversation(&amp;mut db, account.id, id).await?;</code> | `let` gắn tên `conversation` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let existing = sqlx::query("SELECT id,filename,sheet,row_count,sim_count,payload_hash,created_at FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 AND request_id=$3")</code> | `let` gắn tên `existing` với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(id).bind(request).fetch_optional(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc tối đa một hàng. Nếu thiếu, trả về None. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(existing) = existing {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if existing.try_get::&lt;String, _&gt;("payload_hash")? != digest {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Decode một cột PostgreSQL và báo lỗi nếu thiếu hoặc không đúng kiểu. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Err(ApiError::conflict("Mã nhập đã được dùng cho dữ liệu khác"));</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok((StatusCode::CREATED, Json(summary(&amp;existing)?)));</code> | Kết thúc hàm ngay và trả giá trị cho caller. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;conversation.idle()?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let _slot = Slot::acquire(account.id)?;</code> | `let` gắn tên `_slot` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = resolve(&amp;mut db, account.id, input.rows).await?;</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim_count = rows</code> | `let` gắn tên `sim_count` với kết quả biểu thức bên phải. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;entry&#124; entry.sim_id)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Cặp dấu thẳng bao đối số của closure. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;HashSet&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.len() as i32;</code> | Gọi phương thức `len` trên giá trị của dòng trước trong chuỗi xử lý. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let row = sqlx::query("INSERT INTO ai_imports(id,account_id,conversation_id,request_id,filename,sheet,mapping,rows,row_count,sim_count,payload_hash)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING id,filename,sheet,row_count,sim_count,created_at")</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6`, `$7`, `$8`, `$9`, `$10`, `$11` lúc thực thi. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(account.id).bind(id).bind(request).bind(input.filename).bind(input.sheet)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(json!(input.mapping)).bind(json!(rows)).bind(rows.len() as i32).bind(sim_count).bind(digest).fetch_one(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;touch(&amp;mut db, account.id, id).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok((StatusCode::CREATED, Json(summary(&amp;row)?)))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 356 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 357 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 358 | <code>pub(super) async fn list(</code> | Khai báo hàm `list`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(state): State&lt;AppState&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Account,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Account`. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(id): Path&lt;String&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;params: Params,</code> | Trường hoặc tham số `params` (tham số đã tách từ query hoặc thiết lập thuật toán) có kiểu `Params`. |
| 363 | <code>) -&gt; ApiResult&lt;Json&lt;Value&gt;&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = uuid(&amp;id)?;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let page = Page::read(&amp;params, 20, false)?;</code> | `let` gắn tên `page` (trang hiện tại của kết quả) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut db = state.db.begin().await?;</code> | `let mut` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Mở transaction để nhiều bước có thể commit cùng nhau. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure_conversation(&amp;mut db, account.id, id).await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let total: i64 = sqlx::query_scalar(</code> | `let` gắn tên `total` (tổng số bản ghi thỏa điều kiện) với kết quả biểu thức bên phải. Kiểu được khai báo là `i64`, số nguyên có dấu 64 bit. Tạo truy vấn trả về một cột mỗi hàng. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT count(*) FROM ai_imports WHERE account_id=$1 AND conversation_id=$2",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mut *db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await?;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let rows = sqlx::query("SELECT id,filename,sheet,row_count,sim_count,created_at FROM ai_imports WHERE account_id=$1 AND conversation_id=$2 ORDER BY created_at DESC,id DESC LIMIT $3 OFFSET $4")</code> | `let` gắn tên `rows` (danh sách bản ghi hoặc dữ liệu đã import) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account.id).bind(id).bind(page.size).bind(page.offset()).fetch_all(&amp;mut *db).await?;</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thu tất cả hàng tìm được vào bộ nhớ. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db.commit().await?;</code> | Commit giao dịch và giải phóng khóa của giao dịch. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Json(page.listing(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rows.iter().map(summary).collect::&lt;ApiResult&lt;_&gt;&gt;()?,</code> | Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;total,</code> | Đưa tên `total` từ nhóm use vào scope của file. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 382 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
