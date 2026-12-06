# Chú giải src/schedule.rs

Chuyển ngày trong tuần của cron cũ sang quy ước crate Rust và kiểm lịch với mốc giờ cụ thể.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/schedule.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use anyhow::{Context, Result, ensure};</code> | Đưa tên vào scope từ `anyhow`, kiểu lỗi của CLI và ngữ cảnh lỗi. |
| 2 | <code>use chrono::{DateTime, TimeZone};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 3 | <code>use cron::{Schedule as CronSchedule, TimeUnitSpec};</code> | Đưa tên vào scope từ `cron`, module hoặc crate chỉ rõ trong đường dẫn. |
| 4 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 5 | <code>pub struct Schedule {</code> | Khai báo `struct` `Schedule` để nhóm các trường hoặc phần tử thành một kiểu. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;primary: CronSchedule,</code> | Trường hoặc tham số `primary` có kiểu `CronSchedule`. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;alternate: Option&lt;CronSchedule&gt;,</code> | Trường hoặc tham số `alternate` có kiểu `Option<CronSchedule>` cho phép có dữ liệu hoặc None. |
| 8 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 9 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 10 | <code>impl Schedule {</code> | Bắt đầu khối impl cho `Schedule`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn next_after&lt;Tz: TimeZone&gt;(&amp;self, now: &amp;DateTime&lt;Tz&gt;) -&gt; Option&lt;DateTime&lt;Tz&gt;&gt; {</code> | Khai báo hàm `next_after`. Phần sau -> là kiểu kết quả `Option<DateTime<Tz>>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let primary = self.primary.after(now).next();</code> | `let` gắn tên `primary` với kết quả biểu thức bên phải. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let alternate = self</code> | `let` gắn tên `alternate` với kết quả biểu thức bên phải. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.alternate</code> | Gọi phương thức `alternate` trên giá trị của dòng trước trong chuỗi xử lý. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_ref()</code> | Mượn nội dung theo kiểu tham chiếu, chưa chuyển ownership. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;schedule&#124; schedule.after(now).next());</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;primary.into_iter().chain(alternate).min()</code> | Tạo iterator từ giá trị được chuyển ownership. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 19 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 20 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 21 | <code>pub fn parse(expression: &amp;str) -&gt; Result&lt;Schedule&gt; {</code> | Khai báo hàm `parse`. Phần sau -> là kiểu kết quả `Result<Schedule>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expression = match expression.trim() {</code> | `let` gắn tên `expression` với kết quả biểu thức bên phải. Bỏ khoảng trắng đầu và cuối bằng một lát chuỗi. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@yearly" =&gt; "0 0 0 1 1 *",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@monthly" =&gt; "0 0 0 1 * *",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@weekly" =&gt; "0 0 0 * * 0",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@daily" =&gt; "0 0 0 * * *",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@hourly" =&gt; "0 0 * * * *",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@minutely" =&gt; "0 * * * * *",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@secondly" =&gt; "* * * * * *",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@weekdays" =&gt; "0 0 0 * * 1-5",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"@weekends" =&gt; "0 0 0 * * 0,6",</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;expression =&gt; expression,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut fields: Vec&lt;_&gt; = expression.split_whitespace().map(str::to_owned).collect();</code> | `let mut` gắn tên `fields` (tập trường được đọc, kiểm tra hoặc serialize) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Kiểu được khai báo là `Vec<_>` là danh sách có thể tăng độ dài. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if fields.len() == 5 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fields.insert(0, "0".to_owned());</code> | Ghi mục mới theo khóa hoặc vị trí vào collection. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fields.len() == 6,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Cron expects five fields, with optional seconds"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 42 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Nest names Sunday 0 or 7. The Rust cron crate numbers Sunday as 1.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fields[5] = weekday_field(&amp;fields[5])?;</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let parsed: CronSchedule = fields.join(" ").parse().context("Invalid cron schedule")?;</code> | `let` gắn tên `parsed` với kết quả biểu thức bên phải. Kiểu được khai báo là `CronSchedule`. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if parsed.days_of_month().count() == 31 &#124;&#124; parsed.days_of_week().count() == 7 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. || cho điều kiện đúng khi ít nhất một vế đúng. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(Schedule {</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;primary: parsed,</code> | Gán `primary` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alternate: None,</code> | Trường hoặc tham số `alternate` có kiểu `None`. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 52 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Nest's cron library fires when either restricted day field matches.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let weekday = std::mem::replace(&amp;mut fields[5], "*".to_owned());</code> | `let` gắn tên `weekday` với kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let primary = fields</code> | `let` gắn tên `primary` với kết quả biểu thức bên phải. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join(" ")</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.parse()</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.context("Invalid cron day of month")?;</code> | Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fields[3] = "*".to_owned();</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fields[5] = weekday;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alternate = fields.join(" ").parse().context("Invalid cron weekday")?;</code> | `let` gắn tên `alternate` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(Schedule {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;primary,</code> | Dùng `primary` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;alternate: Some(alternate),</code> | Trường hoặc tham số `alternate` có kiểu `Some(alternate)`. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 66 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 67 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 68 | <code>fn weekday_field(field: &amp;str) -&gt; Result&lt;String&gt; {</code> | Khai báo hàm `weekday_field`. Phần sau -> là kiểu kết quả `Result<String>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut selected = [false; 7];</code> | `let mut` gắn tên `selected` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for item in field.split(',') {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. Tách chuỗi thành các phần theo dấu phân cách. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (range, step) = match item.split_once('/') {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tách chuỗi tối đa một lần và trả None nếu thiếu dấu phân cách. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some((range, step)) =&gt; (</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;range,</code> | Dùng `range` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;step.parse::&lt;usize&gt;().context("Invalid weekday step")?,</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None =&gt; (item, 1),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(step &gt; 0, "Weekday step must be positive");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (start, end) = if range == "*" {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(0, 6)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if let Some((start, end)) = range.split_once('-') {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Tách chuỗi tối đa một lần và trả None nếu thiếu dấu phân cách. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(weekday(start)?, weekday(end)?)</code> | Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let start = weekday(range)?;</code> | `let` gắn tên `start` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(start, if item.contains('/') { 6 } else { start })</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ensure!(start &lt;= end, "Invalid weekday range");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for day in (start..=end).step_by(step) {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;selected[day % 7] = true;</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(selected</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.enumerate()</code> | Gắn thêm chỉ số bắt đầu từ 0 cho từng phần tử. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;(_, yes)&#124; **yes)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(day, _)&#124; (day + 1).to_string())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Tạo String từ dạng hiển thị của giá trị. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.join(","))</code> | Gọi phương thức `join` trên giá trị của dòng trước trong chuỗi xử lý. |
| 99 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 100 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 101 | <code>fn weekday(value: &amp;str) -&gt; Result&lt;usize&gt; {</code> | Khai báo hàm `weekday`. Phần sau -> là kiểu kết quả `Result<usize>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let day = match value.to_ascii_lowercase().as_str() {</code> | `let` gắn tên `day` với kết quả biểu thức bên phải. Đổi chữ ASCII về thường để so sánh mã giao thức. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sun" =&gt; 0,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"mon" =&gt; 1,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"tue" =&gt; 2,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"wed" =&gt; 3,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"thu" =&gt; 4,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"fri" =&gt; 5,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sat" =&gt; 6,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; value.parse().context("Invalid weekday")?,</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Thêm bối cảnh cho lỗi khi lan truyền lên CLI hoặc scheduler. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ensure!(day &lt;= 7, "Invalid weekday");</code> | Kiểm điều kiện đã viết và trả lỗi sớm nếu điều kiện không đạt. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(day)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 114 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 115 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 116 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 117 | <code>mod tests {</code> | Khai báo module `tests`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use super::*;</code> | Đưa tên vào scope từ `super`, module cha. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use chrono::{TimeZone, Utc};</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 120 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn nest_weekdays_exclude_sunday_and_keep_saturday() {</code> | Khai báo hàm `nest_weekdays_exclude_sunday_and_keep_saturday`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let schedule = parse("0 18 * * 1-6").unwrap();</code> | `let` gắn tên `schedule` (lịch đã được chuyển thành các thời điểm chạy) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let saturday = Utc.with_ymd_and_hms(2026, 12, 5, 0, 0, 0).unwrap();</code> | `let` gắn tên `saturday` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let selected = schedule.next_after(&amp;saturday).unwrap();</code> | `let` gắn tên `selected` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;selected,</code> | Đưa tên `selected` từ nhóm use vào scope của file. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Utc.with_ymd_and_hms(2026, 12, 5, 18, 0, 0).unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;schedule.next_after(&amp;selected),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Utc.with_ymd_and_hms(2026, 12, 7, 18, 0, 0).single()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(weekday_field("0,7,SUN").unwrap(), "1");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 136 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn matches_either_day_when_both_fields_are_restricted() {</code> | Khai báo hàm `matches_either_day_when_both_fields_are_restricted`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let start = Utc.with_ymd_and_hms(2026, 12, 5, 18, 0, 0).unwrap();</code> | `let` gắn tên `start` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let schedule = parse("0 18 6 * 1").unwrap();</code> | `let` gắn tên `schedule` (lịch đã được chuyển thành các thời điểm chạy) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let december_sixth = schedule.next_after(&amp;start).unwrap();</code> | `let` gắn tên `december_sixth` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;december_sixth,</code> | Đưa tên `december_sixth` từ nhóm use vào scope của file. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Utc.with_ymd_and_hms(2026, 12, 6, 18, 0, 0).unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;schedule.next_after(&amp;december_sixth),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Utc.with_ymd_and_hms(2026, 12, 7, 18, 0, 0).single()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let sunday = parse("@weekly").unwrap().next_after(&amp;start);</code> | `let` gắn tên `sunday` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(sunday, Utc.with_ymd_and_hms(2026, 12, 6, 0, 0, 0).single());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 153 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
