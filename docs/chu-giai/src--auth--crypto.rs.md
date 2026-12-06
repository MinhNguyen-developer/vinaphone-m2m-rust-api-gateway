# Chú giải src/auth/crypto.rs

Giữ định dạng scrypt và AES-GCM tương thích với token đã được Node mã hóa.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/auth/crypto.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use base64::{</code> | Đưa tên vào scope từ `base64`, module hoặc crate chỉ rõ trong đường dẫn. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Engine,</code> | Đưa tên `Engine` từ nhóm use vào scope của file. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>use ring::{</code> | Đưa tên vào scope từ `ring`, primitive mật mã từ thư viện ring. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;rand::{SecureRandom, SystemRandom},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 9 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 10 | <code>use crate::error::{ApiError, ApiResult};</code> | Đưa tên vào scope từ `crate`, module nằm trong crate hiện tại. |
| 11 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 12 | <code>pub struct EncryptedToken {</code> | Khai báo `struct` `EncryptedToken` để nhóm các trường hoặc phần tử thành một kiểu. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub ciphertext: String,</code> | Trường hoặc tham số `ciphertext` (token đã mã hóa) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub iv: String,</code> | Trường hoặc tham số `iv` (nonce AES-GCM 12 byte) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;pub tag: String,</code> | Trường hoặc tham số `tag` (thẻ xác thực của bản mã) có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 16 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 17 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 18 | <code>pub fn encrypt_token(token: &amp;str, configured_key: &amp;str) -&gt; ApiResult&lt;EncryptedToken&gt; {</code> | Khai báo hàm `encrypt_token`. Phần sau -> là kiểu kết quả `ApiResult<EncryptedToken>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tạo nonce, mã hóa AES-GCM và xuất ciphertext, IV, tag dạng Base64URL. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let key = encryption_key(configured_key)?;</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let iv = random_bytes::&lt;12&gt;()?;</code> | `let` gắn tên `iv` (nonce AES-GCM 12 byte) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut ciphertext = token.as_bytes().to_vec();</code> | `let mut` gắn tên `ciphertext` (token đã mã hóa) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let tag = key</code> | `let` gắn tên `tag` (thẻ xác thực của bản mã) với kết quả biểu thức bên phải. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.seal_in_place_separate_tag(</code> | Gọi phương thức `seal_in_place_separate_tag` trên giá trị của dòng trước trong chuỗi xử lý. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Nonce::assume_unique_for_key(iv),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Aad::empty(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;mut ciphertext,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; crypto_error())?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 29 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(EncryptedToken {</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;ciphertext: URL_SAFE_NO_PAD.encode(ciphertext),</code> | Trường hoặc tham số `ciphertext` (token đã mã hóa) có kiểu `URL_SAFE_NO_PAD.encode(ciphertext)`. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;iv: URL_SAFE_NO_PAD.encode(iv),</code> | Trường hoặc tham số `iv` (nonce AES-GCM 12 byte) có kiểu `URL_SAFE_NO_PAD.encode(iv)`. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tag: URL_SAFE_NO_PAD.encode(tag),</code> | Trường hoặc tham số `tag` (thẻ xác thực của bản mã) có kiểu `URL_SAFE_NO_PAD.encode(tag)`. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 35 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 36 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 37 | <code>pub fn decrypt_token(</code> | Khai báo hàm `decrypt_token`. Decode các thành phần, xác thực tag và trả lại token gốc. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ciphertext: &amp;str,</code> | Trường hoặc tham số `ciphertext` (token đã mã hóa) có kiểu `&str` là tham chiếu mượn để đọc. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;iv: &amp;str,</code> | Trường hoặc tham số `iv` (nonce AES-GCM 12 byte) có kiểu `&str` là tham chiếu mượn để đọc. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tag: &amp;str,</code> | Trường hoặc tham số `tag` (thẻ xác thực của bản mã) có kiểu `&str` là tham chiếu mượn để đọc. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;configured_key: &amp;str,</code> | Trường hoặc tham số `configured_key` có kiểu `&str` là tham chiếu mượn để đọc. |
| 42 | <code>) -&gt; ApiResult&lt;String&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let key = encryption_key(configured_key)?;</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let iv = decode_base64(iv)</code> | `let` gắn tên `iv` (nonce AES-GCM 12 byte) với kết quả biểu thức bên phải. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;bytes&#124; bytes.try_into().ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(crypto_error)?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let tag = decode_base64(tag)</code> | `let` gắn tên `tag` (thẻ xác thực của bản mã) với kết quả biểu thức bên phải. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;tag&#124; tag.len() == AES_256_GCM.tag_len())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(crypto_error)?;</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut buffer = decode_base64(ciphertext).ok_or_else(crypto_error)?;</code> | `let mut` gắn tên `buffer` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Đổi None thành lỗi bằng closure chỉ chạy khi cần. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;buffer.extend_from_slice(&amp;tag);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let plaintext = key</code> | `let` gắn tên `plaintext` với kết quả biểu thức bên phải. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.open_in_place(Nonce::assume_unique_for_key(iv), Aad::empty(), &amp;mut buffer)</code> | Gọi phương thức `open_in_place` trên giá trị của dòng trước trong chuỗi xử lý. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; crypto_error())?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;String::from_utf8(plaintext.to_vec()).map_err(&#124;_&#124; crypto_error())</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Cặp dấu thẳng bao đối số của closure. |
| 56 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 57 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 58 | <code>fn encryption_key(value: &amp;str) -&gt; ApiResult&lt;LessSafeKey&gt; {</code> | Khai báo hàm `encryption_key`. Phần sau -> là kiểu kết quả `ApiResult<LessSafeKey>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let key = if value.len() == 64 &amp;&amp; value.bytes().all(&#124;byte&#124; byte.is_ascii_hexdigit()) {</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;hex::decode(value).ok()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;decode_base64(value)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let key = key</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;bytes&#124; UnboundKey::new(&amp;AES_256_GCM, &amp;bytes).ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.ok_or_else(&#124;&#124; {</code> | Đổi None thành lỗi bằng closure chỉ chạy khi cần. || mở closure không nhận đối số. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tracing::error!("VINAPHONE_TOKEN_ENCRYPTION_KEY must encode exactly 32 bytes");</code> | Ghi log có cấu trúc, sau dấu ! là trường và thông điệp. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;crypto_error()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;})?;</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. Toán tử ? lan truyền lỗi. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(LessSafeKey::new(key))</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 71 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 73 | <code>fn decode_base64(value: &amp;str) -&gt; Option&lt;Vec&lt;u8&gt;&gt; {</code> | Khai báo hàm `decode_base64`. Phần sau -> là kiểu kết quả `Option<Vec<u8>>` cho phép có dữ liệu hoặc None. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let compact: String = value</code> | `let` gắn tên `compact` với kết quả biểu thức bên phải. Kiểu được khai báo là `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chars()</code> | Gọi phương thức `chars` trên giá trị của dòng trước trong chuỗi xử lý. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter(&#124;ch&#124; !ch.is_ascii_whitespace())</code> | Chỉ giữ giá trị hoặc phần tử thỏa điều kiện. Cặp dấu thẳng bao đối số của closure. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;[&amp;URL_SAFE_NO_PAD, &amp;URL_SAFE, &amp;STANDARD_NO_PAD, &amp;STANDARD]</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find_map(&#124;encoding&#124; encoding.decode(&amp;compact).ok())</code> | Trả kết quả Some đầu tiên khi áp closure lên từng phần tử. Cặp dấu thẳng bao đối số của closure. |
| 81 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 82 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 83 | <code>fn random_bytes&lt;const N: usize&gt;() -&gt; ApiResult&lt;[u8; N]&gt; {</code> | Khai báo hàm `random_bytes`. Phần sau -> là kiểu kết quả `ApiResult<[u8; N]>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut bytes = [0; N];</code> | `let mut` gắn tên `bytes` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;SystemRandom::new()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fill(&amp;mut bytes)</code> | Gọi phương thức `fill` trên giá trị của dòng trước trong chuỗi xử lý. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map_err(&#124;_&#124; crypto_error())?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(bytes)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 89 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 90 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 91 | <code>pub fn hash_password(password: &amp;str) -&gt; ApiResult&lt;String&gt; {</code> | Khai báo hàm `hash_password`. Phần sau -> là kiểu kết quả `ApiResult<String>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Thêm salt ngẫu nhiên rồi dẫn xuất hash bằng scrypt. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let salt = random_bytes::&lt;16&gt;()?;</code> | `let` gắn tên `salt` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let derived = derive_password(password, &amp;salt)?;</code> | `let` gắn tên `derived` với kết quả biểu thức bên phải. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(format!(</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"scrypt${}${}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;URL_SAFE_NO_PAD.encode(salt),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;URL_SAFE_NO_PAD.encode(derived)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 99 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 100 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 101 | <code>fn derive_password(password: &amp;str, salt: &amp;[u8]) -&gt; ApiResult&lt;[u8; 64]&gt; {</code> | Khai báo hàm `derive_password`. Phần sau -> là kiểu kết quả `ApiResult<[u8; 64]>` mang kết quả thành công hoặc lỗi HTTP được định kiểu. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;// Node.js crypto.scrypt defaults to N=16384 (2^14), r=8, p=1.</code> | Chú thích của tác giả giải thích quy tắc nghiệp vụ hoặc điều kiện mà phần code kế tiếp dựa vào. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let params = scrypt::Params::new(14, 8, 1, 64).map_err(&#124;_&#124; crypto_error())?;</code> | `let` gắn tên `params` (tham số đã tách từ query hoặc thiết lập thuật toán) với kết quả biểu thức bên phải. Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut derived = [0; 64];</code> | `let mut` gắn tên `derived` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;scrypt::scrypt(password.as_bytes(), salt, &amp;params, &amp;mut derived).map_err(&#124;_&#124; crypto_error())?;</code> | Biến đổi lỗi sang kiểu lỗi của lớp đang gọi. Toán tử ? chuyển lỗi lên hàm gọi nếu bước này thất bại. Cặp dấu thẳng bao đối số của closure. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(derived)</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 107 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 108 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 109 | <code>fn crypto_error() -&gt; ApiError {</code> | Khai báo hàm `crypto_error`. Phần sau -> là kiểu kết quả `ApiError`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ApiError::internal("Authentication service misconfigured")</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 111 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 112 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 113 | <code>#[cfg(test)]</code> | Biên dịch mục kế tiếp chỉ khi điều kiện cfg đúng, chẳng hạn build test hoặc hệ Unix. |
| 114 | <code>mod tests {</code> | Khai báo module `tests`. Compiler đọc mục trong file cùng tên hoặc khối theo sau. Mặc định giữ nội bộ module cha. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;use super::*;</code> | Đưa tên vào scope từ `super`, module cha. |
| 116 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn decrypts_existing_node_aes_gcm_format_and_rejects_bad_tag() {</code> | Khai báo hàm `decrypts_existing_node_aes_gcm_format_and_rejects_bad_tag`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let key = "11".repeat(32);</code> | `let` gắn tên `key` (khóa dùng để tra cứu, tổ chức dữ liệu hoặc làm mật mã tùy hàm) với kết quả biểu thức bên phải. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let token = decrypt_token(</code> | `let` gắn tên `token` với kết quả biểu thức bên phải. |
| 121 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"cZ5_PbW9-nKRULVZJostRA",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 122 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"IiIiIiIiIiIiIiIi",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"u3_hZq1Vl2qvrarWlS717Q",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;key,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(token.unwrap(), "fixture-token-đ");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;decrypt_token(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"cZ5_PbW9-nKRULVZJostRA",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"IiIiIiIiIiIiIiIi",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"AAAAZq1Vl2qvrarWlS717Q",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;key</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_err()</code> | Gọi phương thức `is_err` trên giá trị của dòng trước trong chuỗi xử lý. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let encrypted = encrypt_token("token-only-known-to-server", &amp;key).unwrap();</code> | `let` gắn tên `encrypted` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;decrypt_token(&amp;encrypted.ciphertext, &amp;encrypted.iv, &amp;encrypted.tag, &amp;key).unwrap(),</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"token-only-known-to-server",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 142 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fn uses_node_scrypt_parameters() {</code> | Khai báo hàm `uses_node_scrypt_parameters`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let derived = derive_password("fixture-password", &amp;[51; 16]).unwrap();</code> | `let` gắn tên `derived` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;URL_SAFE_NO_PAD.encode(derived),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Qvll1vPfKSTmDZJ7Hxnu_BhrcfcbHij-4BGRRYFRUrlw4uwkKknahPZk7oO-I14n_uB31BpOqZA3D_Ow4Yvgng"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 151 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
