# Chú giải src/query.rs

Đọc các cặp query URL theo thứ tự và giữ được khóa lặp để các bộ lọc có thể nhận nhiều giá trị.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/query.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use axum::{extract::FromRequestParts, http::request::Parts};</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 2 | <code>use url::form_urlencoded;</code> | Đưa tên vào scope từ `url`, module hoặc crate chỉ rõ trong đường dẫn. |
| 3 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 4 | <code>#[derive(Debug, Default)]</code> | Thuộc tính derive sinh phần cài các trait `Debug`, `Default` cho kiểu kế tiếp. |
| 5 | <code>pub struct Params(Vec&lt;(String, String)&gt;);</code> | Khai báo `struct` `Params` để nhóm các trường hoặc phần tử thành một kiểu. |
| 6 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 7 | <code>impl Params {</code> | Bắt đầu khối impl cho `Params`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn get(&amp;self, key: &amp;str) -&gt; Option&lt;&amp;str&gt; {</code> | Khai báo hàm `get`. Phần sau -> là kiểu kết quả `Option<&str>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.iter()</code> | Tạo iterator mượn các phần tử. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find_map(&#124;(name, value)&#124; (name == key).then_some(value))</code> | Trả kết quả Some đầu tiên khi áp closure lên từng phần tử. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 12 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn values&lt;'a&gt;(&amp;'a self, key: &amp;'a str) -&gt; impl Iterator&lt;Item = &amp;'a str&gt; {</code> | Khai báo hàm `values`. Phần sau -> là kiểu kết quả `impl Iterator<Item = &'a str>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.iter()</code> | Tạo iterator mượn các phần tử. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(move &#124;(name, _)&#124; *name == key)</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Closure move sở hữu các giá trị nó capture. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(_, value)&#124; value)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 18 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub fn iter(&amp;self) -&gt; impl Iterator&lt;Item = (&amp;str, &amp;str)&gt; {</code> | Khai báo hàm `iter`. Phần sau -> là kiểu kết quả `impl Iterator<Item = (&str, &str)>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.0</code> | Đưa tên `self.0` vào scope từ nhóm use đang mở. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;(key, value)&#124; (key.as_str(), value.as_str()))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 24 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 25 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 26 | <code>impl&lt;S: Send + Sync&gt; FromRequestParts&lt;S&gt; for Params {</code> | Bắt đầu khối impl cho `FromRequestParts<S> for Params`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;type Rejection = std::convert::Infallible;</code> | Khai báo `type` `Rejection` để đặt bí danh cho kiểu có sẵn. |
| 28 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn from_request_parts(parts: &amp;mut Parts, _: &amp;S) -&gt; Result&lt;Self, Self::Rejection&gt; {</code> | Khai báo hàm `from_request_parts`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Result<Self, Self::Rejection>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let query = parts.uri.query().unwrap_or_default();</code> | `let` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(Self(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;form_urlencoded::parse(query.as_bytes())</code> | Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_owned()</code> | Gọi phương thức `into_owned` trên giá trị của dòng trước trong chuỗi xử lý. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect(),</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 37 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
