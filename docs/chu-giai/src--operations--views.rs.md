# Chú giải src/operations/views.rs

Chuyển hàng PostgreSQL thành tên khóa và kiểu ngày tháng dashboard đọc được.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/operations/views.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>//! API field names and date formats for typed database projections.</code> | Doc comment đi vào tài liệu Rust của mục bên cạnh. Dấu gạch chéo làm dòng có ý nghĩa tài liệu và không thêm lệnh runtime. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>pub fn utc_timestamp(column: &amp;str) -&gt; String {</code> | Khai báo hàm `utc_timestamp`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!(r#"to_char({column}::timestamp, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"')"#)</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 5 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 6 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 7 | <code>fn local_timestamp(column: &amp;str) -&gt; String {</code> | Khai báo hàm `local_timestamp`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!("to_char({column} + interval '7 hours', 'YYYY-MM-DD HH24:MI')")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 9 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 10 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 11 | <code>/// The caller supplies fixed column and key pairs from the original response DTO.</code> | Doc comment đi vào tài liệu Rust của mục bên cạnh. Dấu gạch chéo làm dòng có ý nghĩa tài liệu và không thêm lệnh runtime. |
| 12 | <code>pub fn object(alias: &amp;str, columns: &amp;[(&amp;str, &amp;str)], utc_dates: &amp;[(&amp;str, &amp;str)]) -&gt; String {</code> | Khai báo hàm `object`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let fields = columns</code> | `let` gắn tên `fields` (tập trường được đọc, kiểm tra hoặc serialize) với kết quả biểu thức bên phải. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(key, column)&#124; format!("'{key}', {alias}.{column}"))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chain(utc_dates.iter().map(&#124;(key, column)&#124; {</code> | Tạo iterator mượn các phần tử. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("'{key}', {}", utc_timestamp(&amp;format!("{alias}.{column}")))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join(", ");</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!("jsonb_build_object({fields})")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 22 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 23 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 24 | <code>pub fn group(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `group`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;object(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alias,</code> | Dùng `alias` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("name", "name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("description", "description"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[("createdAt", "created_at")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 36 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 37 | <code>pub fn sim_code(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `sim_code`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;object(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alias,</code> | Dùng `alias` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("code", "code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("description", "description"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[("createdAt", "created_at")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 48 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 49 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 50 | <code>pub fn sim_code_for_sim(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `sim_code_for_sim`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"(SELECT jsonb_build_object('id', sc.id, 'code', sc.code) FROM sim_codes sc WHERE sc.account_id = {alias}.account_id AND sc.code = {alias}.sim_code_id)"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 54 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 55 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 56 | <code>pub fn alert(alias: &amp;str, raw: bool) -&gt; String {</code> | Khai báo hàm `alert`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = [</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("label", "label"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("thresholdMB", "threshold_mb"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("simId", "sim_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("groupId", "group_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("productCode", "product_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanId", "rating_plan_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("simCodeLabel", "sim_code_label"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("status", "status"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if raw {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut raw_columns = columns.to_vec();</code> | `let mut` gắn tên `raw_columns` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;raw_columns.push(("accountId", "account_id"));</code> | Nối vào chuỗi, thêm vào bộ dựng SQL hoặc đẩy một phần tử vào dãy. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;object(alias, &amp;raw_columns, &amp;[("createdAt", "created_at")])</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;object(alias, &amp;columns, &amp;[])</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 77 | <code>pub fn alert_check(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `alert_check`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;object(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alias,</code> | Dùng `alias` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("simId", "sim_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("alertId", "alert_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("checked", "checked"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("checkedBy", "checked_by"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[("triggeredAt", "triggered_at"), ("checkedAt", "checked_at")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 90 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 91 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 92 | <code>pub fn usage(alias: &amp;str, full: bool) -&gt; String {</code> | Khai báo hàm `usage`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = [</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("month", "month"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("dataUsedMB", "data_used_mb"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("totalData", "total_data"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if full {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut raw_columns = columns.to_vec();</code> | `let mut` gắn tên `raw_columns` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;raw_columns.extend([</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("msisdn", "msisdn"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("smsNoiMangUsed", "sms_noi_mang_used"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("smsNgoaiMangUsed", "sms_ngoai_mang_used"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("smsQuocTeUsed", "sms_quoc_te_used"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("totalSmsNoiMang", "total_sms_noi_mang"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("totalSmsNgoaiMang", "total_sms_ngoai_mang"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("totalSmsQuocTe", "total_sms_quoc_te_used"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;object(alias, &amp;raw_columns, &amp;[])</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;object(alias, &amp;columns, &amp;[])</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 115 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 116 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 117 | <code>pub fn usage_for_sim(alias: &amp;str, full: bool) -&gt; String {</code> | Khai báo hàm `usage_for_sim`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let item = usage("ud", full);</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ARRAY(SELECT {item} FROM monthly_data_usage ud WHERE ud.account_id = {alias}.account_id AND ud.msisdn = {alias}.phone_number ORDER BY ud.month)"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 123 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 124 | <code>pub fn sim_groups(alias: &amp;str, full: bool) -&gt; String {</code> | Khai báo hàm `sim_groups`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let group_value = if full {</code> | `let` gắn tên `group_value` với kết quả biểu thức bên phải. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;group("g")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;object("g", &amp;[("id", "id"), ("name", "name")], &amp;[])</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let item = if full {</code> | `let` gắn tên `item` với kết quả biểu thức bên phải. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"jsonb_build_object('accountId', sg.account_id, 'simId', sg.sim_id, 'groupId', sg.group_id, 'group', {group_value})"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("jsonb_build_object('group', {group_value})")</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ARRAY(SELECT {item} FROM sim_groups sg JOIN groups g ON g.account_id = sg.account_id AND g.id = sg.group_id WHERE sg.account_id = {alias}.account_id AND sg.sim_id = {alias}.id ORDER BY g.id)"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 140 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 141 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 142 | <code>const SIM_BASIC_FIELDS: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `SIM_BASIC_FIELDS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("phoneNumber", "phone_number"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("imsi", "imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractCode", "contract_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("productCode", "product_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("systemStatus", "system_status"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("vinaphoneStatus", "vinaphone_status"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("status", "status"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("usedMB", "used_mb"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogGroupId", "sog_group_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogGroupName", "sog_group_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogIsOwner", "sog_is_owner"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("groupName", "group_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 156 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 157 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 158 | <code>const SIM_DETAIL_FIELDS: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `SIM_DETAIL_FIELDS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("masterSimCode", "master_sim_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogMaGoi", "sog_ma_goi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("sogMaster", "sog_master"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("simType", "sim_type"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractInfo", "contract_info"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("customerName", "customer_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("customerCode", "customer_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("provinceCode", "province_code"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("simCodeLabel", "sim_code_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 168 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 169 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 170 | <code>const SIM_EXTRA_RAW_FIELDS: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `SIM_EXTRA_RAW_FIELDS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("accountId", "account_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("internalImsi", "internal_imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("note", "note"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanId", "rating_plan_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanName", "rating_plan_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 176 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 177 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 178 | <code>const SIM_RAW_DATES: &amp;[(&amp;str, &amp;str)] = &amp;[</code> | Khai báo `const` `SIM_RAW_DATES` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("firstUsedAt", "first_used_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("confirmedAt", "confirmed_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("resetDate", "reset_date"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("createdAt", "created_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("syncedAt", "synced_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("contractDate", "contract_date"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;("vinaphoneActivatedAt", "vinaphone_activated_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 186 | <code>];</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 187 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 188 | <code>pub fn raw_sim(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `raw_sim`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = [SIM_BASIC_FIELDS, SIM_DETAIL_FIELDS, SIM_EXTRA_RAW_FIELDS].concat();</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;object(alias, &amp;columns, SIM_RAW_DATES)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 191 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 192 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 193 | <code>pub fn sim_picker(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `sim_picker`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = [</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;SIM_BASIC_FIELDS,</code> | Dùng `SIM_BASIC_FIELDS` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("internalImsi", "internal_imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanName", "rating_plan_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("note", "note"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.concat();</code> | Gọi phương thức `concat` trên giá trị của dòng trước trong chuỗi xử lý. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{} &#124;&#124; jsonb_build_object('simGroups', {})",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;object(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alias,</code> | Dùng `alias` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;columns,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("firstUsedAt", "first_used_at"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("vinaphoneActivatedAt", "vinaphone_activated_at")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_groups(alias, false)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 215 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 216 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 217 | <code>pub fn sim_sog_member(alias: &amp;str) -&gt; String {</code> | Khai báo hàm `sim_sog_member`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let base = object(</code> | `let` gắn tên `base` với kết quả biểu thức bên phải. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alias,</code> | Dùng `alias` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("id", "id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("phoneNumber", "phone_number"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("imsi", "imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("internalImsi", "internal_imsi"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("note", "note"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("simCodeLabel", "sim_code_id"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("ratingPlanName", "rating_plan_name"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("status", "status"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;("usedMB", "used_mb"),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;[],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{base} &#124;&#124; jsonb_build_object('simCode', {})",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sim_code_for_sim(alias)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 237 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 238 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 239 | <code>pub fn formatted_sim(alias: &amp;str, include_alerts: bool) -&gt; String {</code> | Khai báo hàm `formatted_sim`. Phần sau -> là kiểu kết quả `String`, chuỗi UTF-8 sở hữu bộ nhớ. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let columns = [SIM_BASIC_FIELDS, SIM_DETAIL_FIELDS].concat();</code> | `let` gắn tên `columns` với kết quả biểu thức bên phải. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let base = object(alias, &amp;columns, &amp;[("createdAt", "created_at")]);</code> | `let` gắn tên `base` với kết quả biểu thức bên phải. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let first_used_at = local_timestamp(&amp;format!("{alias}.first_used_at"));</code> | `let` gắn tên `first_used_at` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let confirmed_at = local_timestamp(&amp;format!("{alias}.confirmed_at"));</code> | `let` gắn tên `confirmed_at` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let activated_at = local_timestamp(&amp;format!("{alias}.vinaphone_activated_at"));</code> | `let` gắn tên `activated_at` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim_code = sim_code_for_sim(alias);</code> | `let` gắn tên `sim_code` với kết quả biểu thức bên phải. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim_groups = sim_groups(alias, false);</code> | `let` gắn tên `sim_groups` với kết quả biểu thức bên phải. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let monthly_usage = usage_for_sim(alias, false);</code> | `let` gắn tên `monthly_usage` với kết quả biểu thức bên phải. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alerts = if include_alerts {</code> | `let` gắn tên `alerts` với kết quả biểu thức bên phải. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// SIM listings show related configurations using the legacy OR rule. Triggering uses its own scope rule.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let alert = alert("a", true);</code> | `let` gắn tên `alert` với kết quả biểu thức bên phải. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("to_jsonb(ARRAY(SELECT {alert} FROM alert_configs a WHERE a.account_id = {alias}.account_id AND (</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(a.sim_id IS NULL AND a.group_id IS NULL AND a.product_code IS NULL) OR a.sim_id = {alias}.id</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;OR a.product_code = {alias}.product_code OR EXISTS (SELECT 1 FROM sim_groups sg</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;WHERE sg.account_id = {alias}.account_id AND sg.group_id = a.group_id AND sg.sim_id = {alias}.id))</code> | Lọc hàng trước khi trả ra hoặc cập nhật. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ORDER BY a.id))")</code> | Đặt thứ tự kết quả, cần ổn định để phân trang. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"'[]'::jsonb".into()</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;format!("{base} &#124;&#124; jsonb_build_object('internalImsi', coalesce({alias}.internal_imsi, right(nullif({alias}.imsi, ''), 10)),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'note', coalesce({alias}.note, ''), 'firstUsedAt', {first_used_at}, 'confirmedAt', {confirmed_at},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'vinaphoneActivatedAt', {activated_at}, 'simCode', {sim_code}, 'simGroups', {sim_groups},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;'monthlyDataUsages', {monthly_usage}, 'alertConfigs', {alerts})")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 263 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
