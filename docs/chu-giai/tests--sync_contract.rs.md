# Chú giải tests/sync_contract.rs

Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../tests/sync_contract.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body::{Body, to_bytes},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::{Path, Query, State},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 5 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{HeaderMap, Method, Request, StatusCode, header},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 6 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::IntoResponse,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::{get, post},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 9 | <code>use chrono::Utc;</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 10 | <code>use futures_util::StreamExt;</code> | Đưa tên vào scope từ `futures_util`, module hoặc crate chỉ rõ trong đường dẫn. |
| 11 | <code>use gateway::{</code> | Đưa tên vào scope từ `gateway`, module hoặc crate chỉ rõ trong đường dẫn. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;config::{BackupConfig, Config},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;router, sync,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 15 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 16 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 17 | <code>use sqlx::PgPool;</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 18 | <code>use std::{</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;collections::HashMap,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::{</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Arc, OnceLock,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;atomic::{AtomicBool, AtomicUsize, Ordering},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;time::Duration,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 25 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 26 | <code>use tokio::{net::TcpListener, sync::Notify, time::timeout};</code> | Đưa tên vào scope từ `tokio`, runtime I/O và các primitive chạy bất đồng bộ. |
| 27 | <code>use tower::ServiceExt;</code> | Đưa tên vào scope từ `tower`, module hoặc crate chỉ rõ trong đường dẫn. |
| 28 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 29 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 30 | <code>const MEMBER: u64 = 84_912_345_678;</code> | Khai báo `const` `MEMBER` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 31 | <code>const MEMBER_ALIAS: &amp;str = "0912345678";</code> | Khai báo `const` `MEMBER_ALIAS` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 32 | <code>const MASTER: u64 = 84_900_012_345;</code> | Khai báo `const` `MASTER` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 33 | <code>const UNSELECTED: u64 = 84_999_876_543;</code> | Khai báo `const` `UNSELECTED` để đặt tên cho một giá trị bất biến tính được khi biên dịch. |
| 34 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 35 | <code>struct Provider {</code> | Khai báo `struct` `Provider` để nhóm các trường hoặc phần tử thành một kiểu. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `PgPool`, pool chia sẻ kết nối PostgreSQL. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: OnceLock&lt;Uuid&gt;,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `OnceLock<Uuid>`. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;first_rating_page: AtomicBool,</code> | Trường hoặc tham số `first_rating_page` có kiểu `AtomicBool`. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;first_page_persisted: AtomicBool,</code> | Trường hoặc tham số `first_page_persisted` có kiểu `AtomicBool`. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;release_first_page: Notify,</code> | Trường hoặc tham số `release_first_page` có kiểu `Notify`. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;member_month_calls: AtomicUsize,</code> | Trường hoặc tham số `member_month_calls` có kiểu `AtomicUsize`. |
| 42 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 43 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 44 | <code>async fn catalog(</code> | Khai báo hàm `catalog`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(mock): State&lt;Arc&lt;Provider&gt;&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Query(query): Query&lt;HashMap&lt;String, String&gt;&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;headers: HeaderMap,</code> | Trường hoặc tham số `headers` có kiểu `HeaderMap`. |
| 48 | <code>) -&gt; Json&lt;Value&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_provider_token(&amp;headers);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let index = query["page"].parse::&lt;i32&gt;().unwrap();</code> | `let` gắn tên `index` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if query["type"] == "groupSim" {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Json(json!({</code> | Kết thúc hàm ngay và trả giá trị cho caller. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"content":[{"id":11,"name":"Group catalogue","groupKey":"fixture"}],</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"last":true</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if index == 0 &amp;&amp; !mock.first_rating_page.swap(true, Ordering::SeqCst) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;mock.release_first_page.notified().await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if index == 1 {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let saved: bool = sqlx::query_scalar(</code> | `let` gắn tên `saved` với kết quả biểu thức bên phải. Kiểu được khai báo là `bool`, giá trị đúng hoặc sai. Tạo truy vấn trả về một cột mỗi hàng. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT EXISTS (SELECT 1 FROM rating_plans WHERE account_id=$1 AND rating_plan_id=1)",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1` lúc thực thi. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(mock.account.get().copied().unwrap())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;mock.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;mock.first_page_persisted.store(saved, Ordering::SeqCst);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = index + 1;</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"content":[{"id":id,"name":format!("Fixture {id}"),"code":format!("plan-{id}")}],</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"totalPages":2,"totalElements":2,"last":index==1</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 75 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 77 | <code>async fn quick_search(</code> | Khai báo hàm `quick_search`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Query(query): Query&lt;HashMap&lt;String, String&gt;&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;headers: HeaderMap,</code> | Trường hoặc tham số `headers` có kiểu `HeaderMap`. |
| 80 | <code>) -&gt; Json&lt;Value&gt; {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_provider_token(&amp;headers);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let member = json!({</code> | `let` gắn tên `member` với kết quả biểu thức bên phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"msisdn":MEMBER,"status":2,"imsi":452020123456789_u64,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"ratingPlanId":1,"ratingPlanName":"Fixture 1","usagedData":"18675139",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sog":json!([{"id":"fixture-sog","ten_goi":"Shared","ma_goi":"shared","msisdn_chu_nhom":MASTER}]).to_string()</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let master = json!({</code> | `let` gắn tên `master` với kết quả biểu thức bên phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"msisdn":MASTER,"status":2,"ratingPlanId":1,"ratingPlanName":"Fixture 1","usagedData":null,</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"sog":json!([{"id":"fixture-sog","ten_goi":"Shared","ma_goi":"shared","msisdn_chu_nhom":null}]).to_string()</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let content = match query["keySearch"].parse::&lt;u64&gt;().ok() {</code> | `let` gắn tên `content` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(MEMBER) =&gt; vec![</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;member,</code> | Đưa tên `member` từ nhóm use vào scope của file. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"msisdn":UNSELECTED,"status":2,"usagedData":0}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;],</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(MASTER) =&gt; vec![master],</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;key =&gt; panic!("Unexpected quickSearch target {key:?}"),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({"content":content,"last":true}))</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 100 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 101 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 102 | <code>async fn get_data_used(headers: HeaderMap, Json(phones): Json&lt;Vec&lt;u64&gt;&gt;) -&gt; Json&lt;Value&gt; {</code> | Khai báo hàm `get_data_used`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Json<Value>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_provider_token(&amp;headers);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(phones, [MASTER]);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(json!([{"msisdn":MASTER,"usedData":0}]))</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 106 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 107 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 108 | <code>async fn members(headers: HeaderMap) -&gt; Json&lt;Value&gt; {</code> | Khai báo hàm `members`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Json<Value>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_provider_token(&amp;headers);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"content":[{"msisdn":MEMBER,"ratingPlanName":"Fixture 1","status":2},</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;{"msisdn":UNSELECTED,"ratingPlanName":"Fixture 1","status":2}],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"totalElements":2,"last":true</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}))</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 115 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 116 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 117 | <code>async fn master_month(headers: HeaderMap, Json(phones): Json&lt;Vec&lt;u64&gt;&gt;) -&gt; Json&lt;Value&gt; {</code> | Khai báo hàm `master_month`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Json<Value>`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_provider_token(&amp;headers);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(phones, [MASTER]);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 120 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(json!([{"msisdn":MASTER,"dataUsed":"9619","totalData":307200}]))</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 121 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 122 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 123 | <code>async fn member_month(</code> | Khai báo hàm `member_month`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(mock): State&lt;Arc&lt;Provider&gt;&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;headers: HeaderMap,</code> | Trường hoặc tham số `headers` có kiểu `HeaderMap`. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Path(phone): Path&lt;u64&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 127 | <code>) -&gt; impl IntoResponse {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_provider_token(&amp;headers);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(phone, MEMBER);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match mock.member_month_calls.fetch_add(1, Ordering::SeqCst) {</code> | Phân nhánh theo pattern của giá trị. |
| 131 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;0 =&gt; (StatusCode::SERVICE_UNAVAILABLE, Json(json!({}))),</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 132 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1 =&gt; (</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 133 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({"dataUseInMonth":18675139,"limitDataUsage":null})),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; (</code> | Dấu => đưa pattern ở trái tới biểu thức nhánh ở phải. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({"dataUseInMonth":18675139,"limitDataUsage":2048})),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 141 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 142 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 143 | <code>fn assert_provider_token(headers: &amp;HeaderMap) {</code> | Khai báo hàm `assert_provider_token`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;headers[header::AUTHORIZATION],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Bearer fixture-upstream-token"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 148 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 149 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 150 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 151 | <code>#[ignore = "requires a disposable migrated PostgreSQL database at SYNC_TEST_DATABASE_URL"]</code> | Test này cần phụ thuộc ngoài, thường là DB test. Chạy tường minh với tham số --ignored. |
| 152 | <code>async fn runs_selected_monthly_sync_and_a_linked_retry_against_postgres() {</code> | Khai báo hàm `runs_selected_monthly_sync_and_a_linked_retry_against_postgres`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let url =</code> | `let` gắn tên `url` với kết quả biểu thức bên phải. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;std::env::var("SYNC_TEST_DATABASE_URL").expect("set a disposable localhost test database");</code> | Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let parsed = url::Url::parse(&amp;url).unwrap();</code> | `let` gắn tên `parsed` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(parsed.host_str(), Some("127.0.0.1"));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(parsed.path().ends_with("_test"));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let db = PgPool::connect(&amp;url).await.unwrap();</code> | `let` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let upstream = Arc::new(Provider {</code> | `let` gắn tên `upstream` với kết quả biểu thức bên phải. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db: db.clone(),</code> | Gán `db` (pool kết nối PostgreSQL) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account: OnceLock::new(),</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `OnceLock::new()`. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_rating_page: AtomicBool::new(false),</code> | Trường hoặc tham số `first_rating_page` có kiểu `AtomicBool::new(false)`. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;first_page_persisted: AtomicBool::new(false),</code> | Trường hoặc tham số `first_page_persisted` có kiểu `AtomicBool::new(false)`. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;release_first_page: Notify::new(),</code> | Trường hoặc tham số `release_first_page` có kiểu `Notify::new()`. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;member_month_calls: AtomicUsize::new(0),</code> | Trường hoặc tham số `member_month_calls` có kiểu `AtomicUsize::new(0)`. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();</code> | `let` gắn tên `listener` với kết quả biểu thức bên phải. Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let provider_url = format!("http://{}", listener.local_addr().unwrap());</code> | `let` gắn tên `provider_url` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let provider_router = Router::new()</code> | `let` gắn tên `provider_router` với kết quả biểu thức bên phải. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route(</code> | Đăng ký mẫu URL và handler theo các HTTP method. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/auth/token",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;post(&#124;&#124; async {</code> | || mở closure không nhận đối số. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Json(json!({"id_token":"fixture-upstream-token","exp":Utc::now().timestamp()+3600}))</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-mgmt/dropdown", get(catalog))</code> | Gắn HTTP `GET` tại `/sim-mgmt/dropdown` với handler `catalog`. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-mgmt/quickSearch", get(quick_search))</code> | Gắn HTTP `GET` tại `/sim-mgmt/quickSearch` với handler `quick_search`. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-mgmt/get-data-used", post(get_data_used))</code> | Gắn HTTP `POST` tại `/sim-mgmt/get-data-used` với handler `get_data_used`. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-mgmt/memberOfGr", get(members))</code> | Gắn HTTP `GET` tại `/sim-mgmt/memberOfGr` với handler `members`. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-mgmt/searchSanLuongThueBao", post(master_month))</code> | Gắn HTTP `POST` tại `/sim-mgmt/searchSanLuongThueBao` với handler `master_month`. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/sim-mgmt/detail-plan/{phone}", get(member_month))</code> | Gắn HTTP `GET` tại `/sim-mgmt/detail-plan/{phone}` với handler `member_month`. Dấu ngoặc nhọn đánh dấu tham số bắt từ URL. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_state(upstream.clone());</code> | Cung cấp AppState cho các extractor State của Axum. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let provider = tokio::spawn(async move { axum::serve(listener, provider_router).await });</code> | `let` gắn tên `provider` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Đăng ký future chạy nền trên Tokio. Khối async move chuyển các biến được capture vào future. |
| 184 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let app_state = AppState::new(db.clone(), test_config(url, provider_url)).unwrap();</code> | `let` gắn tên `app_state` với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let app = router(app_state.clone());</code> | `let` gắn tên `app` (router HTTP đang được ghép) với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (account, token) = login(&amp;app, &amp;db).await;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (other, other_token) = login(&amp;app, &amp;db).await;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;upstream.account.set(account).unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 190 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let member_id = Uuid::new_v4();</code> | `let` gắn tên `member_id` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sims(id,account_id,phone_number,product_code,status,note,master_sim_code,created_at)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,'manual-product',3,'keep note','fixture-master',CURRENT_DATE)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(member_id).bind(account).bind(MEMBER_ALIAS).execute(&amp;db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO master_sims(id,account_id,code,phone_number,package_name,package_capacity_mb)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,'fixture-master',$3,'Manual package',100)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(MASTER.to_string())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Tạo String từ dạng hiển thị của giá trị. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alert_id = Uuid::new_v4();</code> | `let` gắn tên `alert_id` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO alert_configs(id,account_id,label,threshold_mb,sim_id)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,'Fixture alert',17,$3)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(alert_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(member_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 218 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let current_month = (Utc::now() + chrono::Duration::hours(7))</code> | `let` gắn tên `current_month` với kết quả biểu thức bên phải. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.format("%Y-%m")</code> | Gọi phương thức `format` trên giá trị của dòng trước trong chuỗi xử lý. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_string();</code> | Tạo String từ dạng hiển thị của giá trị. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO monthly_data_usage(id,account_id,msisdn,month,data_used_mb,total_data)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,$3,$4,12.34,1024)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4` lúc thực thi. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(MEMBER_ALIAS)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;current_month)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 233 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut own_feed = request(&amp;app, Method::GET, "/sync/runs/events", Some(&amp;token), None)</code> | `let mut` gắn tên `own_feed` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_body()</code> | Gọi phương thức `into_body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_data_stream();</code> | Gọi phương thức `into_data_stream` trên giá trị của dòng trước trong chuỗi xử lý. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut other_feed = request(</code> | `let mut` gắn tên `other_feed` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;app,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sync/runs/events",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(&amp;other_token),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.into_body()</code> | Gọi phương thức `into_body` trên giá trị của dòng trước trong chuỗi xử lý. |
| 247 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.into_data_stream();</code> | Gọi phương thức `into_data_stream` trên giá trị của dòng trước trong chuỗi xử lý. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;String::from_utf8_lossy(&amp;own_feed.next().await.unwrap().unwrap()).contains(r#""run":null"#)</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;String::from_utf8_lossy(&amp;other_feed.next().await.unwrap().unwrap())</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.contains(r#""run":null"#)</code> | Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 255 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let body = json!({</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"jobs":["groupSims","monthlyUsage"],</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"scope":{"mode":"selected","identifiers":[MEMBER_ALIAS,MEMBER.to_string()]}</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (status, accepted) = reply(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;app,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sync/runs",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(&amp;token),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(body.clone()),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(status, StatusCode::ACCEPTED, "{accepted}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = accepted["runId"].as_str().unwrap();</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let detail_path = format!("/sync/runs/{id}");</code> | `let` gắn tên `detail_path` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let retry_path = format!("{detail_path}/retry");</code> | `let` gắn tên `retry_path` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;accepted["run"]["scope"]["identifiers"],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!([MEMBER.to_string()])</code> | Tạo String từ dạng hiển thị của giá trị. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reply(&amp;app, Method::POST, "/sync/runs", Some(&amp;token), Some(body))</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.0,</code> | Gọi phương thức `0,` trên giá trị của dòng trước trong chuỗi xử lý. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CONFLICT</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reply(&amp;app, Method::GET, &amp;detail_path, Some(&amp;other_token), None)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.0,</code> | Gọi phương thức `0,` trên giá trị của dòng trước trong chuỗi xử lý. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reply(&amp;app, Method::POST, &amp;retry_path, Some(&amp;other_token), None)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 291 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.0,</code> | Gọi phương thức `0,` trên giá trị của dòng trước trong chuỗi xử lý. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;timeout(Duration::from_millis(100), other_feed.next())</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_err()</code> | Gọi phương thức `is_err` trên giá trị của dòng trước trong chuỗi xử lý. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;upstream.release_first_page.notify_one();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 300 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let first = await_terminal(&amp;app, &amp;token, &amp;detail_path).await;</code> | `let` gắn tên `first` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(first["status"], "partial", "{first}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(first["retryPlan"]["canRetry"], true);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(first["retryPlan"]["targetCount"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(upstream.first_page_persisted.load(Ordering::SeqCst));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut saw_retry = false;</code> | `let mut` gắn tên `saw_retry` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;while let Ok(Some(Ok(chunk))) = timeout(Duration::from_millis(100), own_feed.next()).await {</code> | Lặp lại khi điều kiện còn đúng hoặc pattern còn khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let chunk = String::from_utf8_lossy(&amp;chunk);</code> | `let` gắn tên `chunk` với kết quả biểu thức bên phải. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if chunk.contains("event: sync-issue") &amp;&amp; chunk.contains(r#""status":"retrying""#) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;saw_retry = true;</code> | Cập nhật `saw_retry` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;break;</code> | Thoát khỏi vòng lặp hiện tại. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(saw_retry);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (status, recovered) = reply(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;app,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{detail_path}/issues?stepId=simUsage&amp;status=recovered&amp;pageSize=1"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(&amp;token),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 321 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 322 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 323 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(status, StatusCode::OK);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(recovered["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(recovered["data"][0]["attempt"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 326 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let metadata: (Uuid, f64, i32, String, String) = sqlx::query_as(</code> | `let` gắn tên `metadata` với kết quả biểu thức bên phải. Kiểu được khai báo là `(Uuid, f64, i32, String, String)`. Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT id,used_mb,status,note,product_code FROM sims WHERE account_id=$1 AND phone_number=$2",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2` lúc thực thi. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(MEMBER_ALIAS).fetch_one(&amp;db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 331 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 332 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;metadata,</code> | Dùng `metadata` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 333 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 334 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;member_id,</code> | Dùng `member_id` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 335 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;17.81,</code> | Dùng `17.81` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;3,</code> | Dùng `3` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"keep note".into(),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"manual-product".into()</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let sim_count: i64 = sqlx::query_scalar("SELECT count(*) FROM sims WHERE account_id=$1")</code> | `let` gắn tên `sim_count` với kết quả biểu thức bên phải. Kiểu được khai báo là `i64`, số nguyên có dấu 64 bit. Tạo truy vấn trả về một cột mỗi hàng. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(sim_count, 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let history: f64 = sqlx::query_scalar(</code> | `let` gắn tên `history` với kết quả biểu thức bên phải. Kiểu được khai báo là `f64`, số thực double precision. Tạo truy vấn trả về một cột mỗi hàng. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT used_mb FROM usage_history WHERE account_id=$1 AND sim_id=$2 AND month=$3",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(member_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;current_month)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(history, 17.81);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let aggregate: f64 = sqlx::query_scalar(</code> | `let` gắn tên `aggregate` với kết quả biểu thức bên phải. Kiểu được khai báo là `f64`, số thực double precision. Tạo truy vấn trả về một cột mỗi hàng. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT used_mb FROM master_sims WHERE account_id=$1 AND code='fixture-master'",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1` lúc thực thi. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(aggregate, 17.81);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let alerts: i64 = sqlx::query_scalar(</code> | `let` gắn tên `alerts` với kết quả biểu thức bên phải. Kiểu được khai báo là `i64`, số nguyên có dấu 64 bit. Tạo truy vấn trả về một cột mỗi hàng. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"SELECT count(*) FROM alert_checks WHERE account_id=$1 AND sim_id=$2 AND alert_id=$3 AND triggered_at IS NOT NULL",</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(member_id).bind(alert_id).fetch_one(&amp;db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(alerts, 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 370 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;monthly_pair(&amp;db, account, &amp;MASTER.to_string(), &amp;current_month).await,</code> | Tạo String từ dạng hiển thị của giá trị. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(9619.0, 307200)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;monthly_pair(&amp;db, account, MEMBER_ALIAS, &amp;current_month).await,</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(12.34, 1024)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 379 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (status, retry) = reply(&amp;app, Method::POST, &amp;retry_path, Some(&amp;token), None).await;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(status, StatusCode::ACCEPTED, "{retry}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let retry_detail = format!("/sync/runs/{}", retry["runId"].as_str().unwrap());</code> | `let` gắn tên `retry_detail` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let terminal = await_terminal(&amp;app, &amp;token, &amp;retry_detail).await;</code> | `let` gắn tên `terminal` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(terminal["status"], "completed", "{terminal}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(terminal["retryOfRunId"], id);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 386 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(terminal["source"], "retry");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;monthly_pair(&amp;db, account, MEMBER_ALIAS, &amp;current_month).await,</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(17.81, 2048)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reply(&amp;app, Method::GET, &amp;detail_path, Some(&amp;token), None)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.1["status"],</code> | Gọi phương thức `1["status"],` trên giá trị của dòng trước trong chuỗi xử lý. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"partial"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let query_path =</code> | `let` gắn tên `query_path` với kết quả biểu thức bên phải. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!("/sync/runs?retryOfRunId={id}&amp;job=monthlyUsage&amp;status=completed&amp;pageSize=1");</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (_, page) = reply(&amp;app, Method::GET, &amp;query_path, Some(&amp;token), None).await;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["total"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(page["data"][0]["id"], retry["runId"]);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 402 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let interrupted_id = Uuid::new_v4();</code> | `let` gắn tên `interrupted_id` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO sync_runs(id,account_id,source,status,jobs,scope,month,details,revision)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES ($1,$2,'manual','running','[\"sims\"]','{\"mode\":\"all\"}',$3,'{}',1)",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3` lúc thực thi. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(interrupted_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(&amp;current_month)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::recover_interrupted(&amp;app_state).await.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (_, recovered) = reply(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;app,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/sync/runs/{interrupted_id}"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(&amp;token),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(recovered["status"], "interrupted");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(recovered["revision"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(recovered["retryPlan"]["canRetry"], true);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;recovered["retryPlan"]["replaySteps"],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!(["ratingPlans", "sims", "members", "finalize"])</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reply(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;app,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sync/trigger",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some("wrong-secret"),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.0,</code> | Gọi phương thức `0,` trên giá trị của dòng trước trong chuỗi xử lý. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNAUTHORIZED</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;reply(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;app,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/sync/trigger",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 447 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some("wrong-secret"),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.0,</code> | Gọi phương thức `0,` trên giá trị của dòng trước trong chuỗi xử lý. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNAUTHORIZED</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 454 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM accounts WHERE id IN ($1,$2)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(other)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;provider.abort();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 462 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 463 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 464 | <code>async fn login(app: &amp;Router, db: &amp;PgPool) -&gt; (Uuid, String) {</code> | Khai báo hàm `login`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `(Uuid, String)`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let email = format!("sync-{}@example.test", Uuid::new_v4());</code> | `let` gắn tên `email` (địa chỉ tài khoản dùng tại bước xác thực) với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (status, reply) = reply(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app,</code> | Dùng `app` (router HTTP đang được ghép) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"/auth/login",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 470 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"email":email,"password":"fixture-password"})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(status, StatusCode::OK, "{reply}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let id = sqlx::query_scalar("SELECT id FROM accounts WHERE email=$1")</code> | `let` gắn tên `id` (khóa định danh duy nhất của bản ghi) với kết quả biểu thức bên phải. Tạo truy vấn trả về một cột mỗi hàng. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(email)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(id, reply["access_token"].as_str().unwrap().to_owned())</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 481 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 482 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 483 | <code>async fn monthly_pair(db: &amp;PgPool, account: Uuid, phone: &amp;str, month: &amp;str) -&gt; (f64, i32) {</code> | Khai báo hàm `monthly_pair`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `(f64, i32)`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 484 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_as("SELECT data_used_mb,total_data FROM monthly_data_usage WHERE account_id=$1 AND msisdn=$2 AND month=$3")</code> | Tạo truy vấn sẽ decode mỗi hàng thành kiểu Rust được chỉ định. |
| 485 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account).bind(phone).bind(month).fetch_one(db).await.unwrap()</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Đọc đúng một hàng kỳ vọng từ PostgreSQL. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 486 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 487 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 488 | <code>async fn await_terminal(app: &amp;Router, token: &amp;str, path: &amp;str) -&gt; Value {</code> | Khai báo hàm `await_terminal`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 489 | <code>&nbsp;&nbsp;&nbsp;&nbsp;timeout(Duration::from_secs(20), async {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;loop {</code> | Lặp đến khi gặp break, return hoặc lỗi lan truyền. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (status, body) = reply(app, Method::GET, path, Some(token), None).await;</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(status, StatusCode::OK, "{body}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if !matches!(body["status"].as_str(), Some("queued" &#124; "running")) {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return body;</code> | Kết thúc hàm ngay và trả giá trị cho caller. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 496 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tokio::time::sleep(Duration::from_millis(50)).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 497 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.expect("sync run timed out")</code> | Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 501 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 502 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 503 | <code>async fn request(</code> | Khai báo hàm `request`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;app: &amp;Router,</code> | Trường hoặc tham số `app` (router HTTP đang được ghép) có kiểu `&Router` là tham chiếu mượn để đọc. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;method: Method,</code> | Trường hoặc tham số `method` có kiểu `Method`. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;path: &amp;str,</code> | Trường hoặc tham số `path` có kiểu `&str` là tham chiếu mượn để đọc. |
| 507 | <code>&nbsp;&nbsp;&nbsp;&nbsp;token: Option&lt;&amp;str&gt;,</code> | Trường hoặc tham số `token` có kiểu `Option<&str>` cho phép có dữ liệu hoặc None. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Option&lt;Value&gt;,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 509 | <code>) -&gt; axum::response::Response {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut builder = Request::builder().method(method).uri(path);</code> | `let mut` gắn tên `builder` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if let Some(token) = token {</code> | Khớp một dạng dữ liệu cụ thể rồi chạy khối khi pattern khớp. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));</code> | Cập nhật `builder` bằng toán tử `=` từ kết quả biểu thức bên phải. Đọc hoặc thêm một header của giao thức HTTP. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let body = if let Some(body) = body {</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;builder = builder.header(header::CONTENT_TYPE, "application/json");</code> | Cập nhật `builder` bằng toán tử `=` từ kết quả biểu thức bên phải. Đọc hoặc thêm một header của giao thức HTTP. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Body::from(body.to_string())</code> | Tạo String từ dạng hiển thị của giá trị. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Body::empty()</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;app.clone()</code> | Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.oneshot(builder.body(body).unwrap())</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 524 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 525 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 526 | <code>async fn reply(</code> | Khai báo hàm `reply`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;app: &amp;Router,</code> | Trường hoặc tham số `app` (router HTTP đang được ghép) có kiểu `&Router` là tham chiếu mượn để đọc. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;method: Method,</code> | Trường hoặc tham số `method` có kiểu `Method`. |
| 529 | <code>&nbsp;&nbsp;&nbsp;&nbsp;path: &amp;str,</code> | Trường hoặc tham số `path` có kiểu `&str` là tham chiếu mượn để đọc. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;token: Option&lt;&amp;str&gt;,</code> | Trường hoặc tham số `token` có kiểu `Option<&str>` cho phép có dữ liệu hoặc None. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body: Option&lt;Value&gt;,</code> | Trường hoặc tham số `body` (dữ liệu body của request) có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 532 | <code>) -&gt; (StatusCode, Value) {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 533 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let response = request(app, method, path, token, body).await;</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 534 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let status = response.status();</code> | `let` gắn tên `status` với kết quả biểu thức bên phải. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let body = to_bytes(response.into_body(), 8 * 1024 * 1024)</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(status, serde_json::from_slice(&amp;body).unwrap())</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 539 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 540 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 541 | <code>fn test_config(database_url: String, provider_url: String) -&gt; Config {</code> | Khai báo hàm `test_config`. Phần sau -> là kiểu kết quả `Config`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Config {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;node_env: "production".into(),</code> | Gán `node_env` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app_env: "test".into(),</code> | Gán `app_env` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;rust_log: "warn".into(),</code> | Gán `rust_log` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;host: "127.0.0.1".parse().unwrap(),</code> | Gán `host` từ biểu thức bên phải trong struct hoặc tham số có tên. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;port: 0,</code> | Gán `port` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;api_prefix: String::new(),</code> | Trường hoặc tham số `api_prefix` có kiểu `String::new()`. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;frontend_origin: "http://localhost:5173".parse().unwrap(),</code> | Gán `frontend_origin` từ biểu thức bên phải trong struct hoặc tham số có tên. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;database_url,</code> | Dùng `database_url` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;database_max_connections: 5,</code> | Gán `database_max_connections` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jwt_secret: "fixture-sync-gateway-key".into(),</code> | Gán `jwt_secret` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;token_encryption_key: "11".repeat(32),</code> | Gán `token_encryption_key` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_base_url: provider_url.clone(),</code> | Gán `vinaphone_base_url` từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 555 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;oneiot_base_url: provider_url,</code> | Gán `oneiot_base_url` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 556 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vinaphone_email: String::new(),</code> | Trường hoặc tham số `vinaphone_email` có kiểu `String::new()`. |
| 557 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;upstream_timeout: Duration::from_secs(5),</code> | Trường hoặc tham số `upstream_timeout` có kiểu `Duration::from_secs(5)`. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;upstream_data_timeout: Duration::from_secs(5),</code> | Trường hoặc tham số `upstream_data_timeout` có kiểu `Duration::from_secs(5)`. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sync_cron: "*/10 * * * *".into(),</code> | Gán `sync_cron` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cron_secret: "sync-cron-fixture-key".into(),</code> | Gán `cron_secret` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;openai_api_key: String::new(),</code> | Trường hoặc tham số `openai_api_key` có kiểu `String::new()`. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;openai_model: String::new(),</code> | Trường hoặc tham số `openai_model` có kiểu `String::new()`. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;openai_base_url: String::new(),</code> | Trường hoặc tham số `openai_base_url` có kiểu `String::new()`. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;jobs_enabled: false,</code> | Gán `jobs_enabled` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;backup: BackupConfig {</code> | Trường hoặc tham số `backup` có kiểu `BackupConfig {`. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;cron: "0 18 * * 1-6".into(),</code> | Gán `cron` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;timezone: "Asia/Bangkok".into(),</code> | Gán `timezone` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;recipient: String::new(),</code> | Trường hoặc tham số `recipient` có kiểu `String::new()`. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;artifact_prefix: "test".into(),</code> | Gán `artifact_prefix` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;temp_directory: None,</code> | Trường hoặc tham số `temp_directory` có kiểu `None`. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_host: String::new(),</code> | Trường hoặc tham số `smtp_host` có kiểu `String::new()`. |
| 572 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_port: 587,</code> | Gán `smtp_port` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_secure: false,</code> | Gán `smtp_secure` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 574 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_user: String::new(),</code> | Trường hoặc tham số `smtp_user` có kiểu `String::new()`. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_password: String::new(),</code> | Trường hoặc tham số `smtp_password` có kiểu `String::new()`. |
| 576 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;smtp_from: String::new(),</code> | Trường hoặc tham số `smtp_from` có kiểu `String::new()`. |
| 577 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 579 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
