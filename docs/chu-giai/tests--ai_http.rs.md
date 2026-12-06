# Chú giải tests/ai_http.rs

Ca kiểm thử tích hợp dùng route, dữ liệu giả hoặc logic ở đúng ranh giới của module.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../tests/ai_http.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::sync::{</code> | Đưa tên vào scope từ `std`, thư viện chuẩn Rust. |
| 2 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Arc,</code> | Đưa tên `Arc` từ nhóm use vào scope của file. |
| 3 | <code>&nbsp;&nbsp;&nbsp;&nbsp;atomic::{AtomicUsize, Ordering},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 4 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 5 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 6 | <code>use axum::{</code> | Đưa tên vào scope từ `axum`, router, extractor hoặc kiểu HTTP của Axum. |
| 7 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json, Router,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 8 | <code>&nbsp;&nbsp;&nbsp;&nbsp;body::{Body, Bytes, to_bytes},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 9 | <code>&nbsp;&nbsp;&nbsp;&nbsp;extract::State,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;http::{Method, Request, StatusCode, header::CONTENT_TYPE},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;response::IntoResponse,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;routing::post,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 13 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 14 | <code>use chrono::Utc;</code> | Đưa tên vào scope từ `chrono`, kiểu ngày giờ, timezone và định dạng timestamp. |
| 15 | <code>use gateway::{</code> | Đưa tên vào scope từ `gateway`, module hoặc crate chỉ rõ trong đường dẫn. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;AppState,</code> | Đưa tên `AppState` từ nhóm use vào scope của file. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;auth::{Account, issue_token},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;config::Config,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 19 | <code>&nbsp;&nbsp;&nbsp;&nbsp;router,</code> | Đưa tên `router` từ nhóm use vào scope của file. |
| 20 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 21 | <code>use serde_json::{Value, json};</code> | Đưa tên vào scope từ `serde_json`, kiểu Value, tạo JSON và parse JSON. |
| 22 | <code>use sqlx::{</code> | Đưa tên vào scope từ `sqlx`, công cụ truy vấn async và kiểu PostgreSQL. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;PgPool,</code> | Đưa tên `PgPool` từ nhóm use vào scope của file. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;postgres::{PgConnectOptions, PgPoolOptions},</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 25 | <code>};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 26 | <code>use tower::ServiceExt;</code> | Đưa tên vào scope từ `tower`, module hoặc crate chỉ rõ trong đường dẫn. |
| 27 | <code>use uuid::Uuid;</code> | Đưa tên vào scope từ `uuid`, kiểu UUID dùng cho account và khóa bản ghi. |
| 28 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 29 | <code>async fn mock_provider(</code> | Khai báo hàm `mock_provider`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;State(calls): State&lt;Arc&lt;AtomicUsize&gt;&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Json(request): Json&lt;Value&gt;,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 32 | <code>) -&gt; impl IntoResponse {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;calls.fetch_add(1, Ordering::SeqCst);</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(request["max_output_tokens"], 2000);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(request["stream"], true);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(request.get("max_tokens").is_none());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm tra Option đang vắng mặt. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let tools = request["tools"].as_array().unwrap();</code> | `let` gắn tên `tools` với kết quả biểu thức bên phải. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(tools.len(), 4);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(tools.iter().all(&#124;tool&#124; !matches!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Tạo iterator mượn các phần tử. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. Cặp dấu thẳng bao đối số của closure. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tool["name"].as_str(),</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 41 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some("confirm" &#124; "execute" &#124; "select")</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 42 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 43 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let input = request["input"].as_array().unwrap();</code> | `let` gắn tên `input` với kết quả biểu thức bên phải. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let frames = if input.last().unwrap()["type"] == "function_call_output" {</code> | `let` gắn tên `frames` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vec![</code> | Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.output_text.delta","delta":"Đã xử lý."}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.completed","response":{"status":"completed","output":[]}}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let user = input</code> | `let` gắn tên `user` với kết quả biểu thức bên phải. |
| 51 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rev()</code> | Gọi phương thức `rev` trên giá trị của dòng trước trong chuỗi xử lý. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;item&#124; item["role"] == "user")</code> | Cặp dấu thẳng bao đối số của closure. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()["content"]</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_str()</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (tool, args) = if user.contains("VN37") {</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"search_resources",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"resource":"groups","query":"VN37"}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if user.contains("thống kê") {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"query_statistics",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"resource":"sims","metric":"monthlyUsage","month":"2026-11","groupBy":"group",</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"filters":{"groups":["VN38"],"groupMatch":"all"},"sort":{"field":"ownerSum","direction":"desc"}}),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if user.contains("danh sách đã nhập") {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let selected = input</code> | `let` gắn tên `selected` với kết quả biểu thức bên phải. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;message&#124; message["content"].as_str())</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Cặp dấu thẳng bao đối số của closure. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find_map(&#124;message&#124; message.strip_prefix("Danh sách user đang chọn: "))</code> | Trả kết quả Some đầu tiên khi áp closure lên từng phần tử. Cặp dấu thẳng bao đối số của closure. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let selected: Value = serde_json::from_str(selected).unwrap();</code> | `let` gắn tên `selected` với kết quả biểu thức bên phải. Kiểu được khai báo là `Value`, JSON có kiểu xác định khi chạy. Parse dữ liệu từ tham chiếu chuỗi sang kiểu đích. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 75 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 76 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"prepare_action",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 77 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"command":{"operation":"export_sims","columns":["phone"],</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"scope":{"type":"import","importId":selected["importId"]}}}),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else if user.starts_with("Xuất") {</code> | Thử điều kiện tiếp theo sau khi nhánh trước không khớp. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"prepare_action",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"command":{"operation":"export_sims","columns":["phone","simGroups"],</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"scope":{"type":"group","target":"VN38"}}}),</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"prepare_action",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"command":{"operation":"set_sim_status","identifiers":["0912345678"],"status":1}}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 90 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 91 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 92 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let args = args.to_string();</code> | `let` gắn tên `args` với kết quả biểu thức bên phải. Tạo String từ dạng hiển thị của giá trị. |
| 93 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let split = args.char_indices().nth(20).map_or(args.len(), &#124;(i, _)&#124; i);</code> | `let` gắn tên `split` với kết quả biểu thức bên phải. |
| 94 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let cid = format!("call_{}", Uuid::new_v4().simple());</code> | `let` gắn tên `cid` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 95 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;vec![</code> | Macro vec! tạo dãy Vec sở hữu các phần tử. |
| 96 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.reasoning_summary_text.delta","delta":"private reasoning"}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 97 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.output_text.delta","delta":"Đang kiểm tra."}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 98 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.output_item.added","output_index":1,"item":{"type":"function_call","call_id":cid,"name":tool,"arguments":""}}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 99 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.function_call_arguments.delta","output_index":1,"delta":&amp;args[..split]}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 100 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.function_call_arguments.delta","output_index":1,"delta":&amp;args[split..]}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 101 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;json!({"type":"response.completed","response":{"status":"completed","output":[]}}),</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 102 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;]</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 103 | <code>&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 104 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let bytes = frames</code> | `let` gắn tên `bytes` với kết quả biểu thức bên phải. |
| 105 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 106 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;frame&#124; format!("event: response\r\ndata: {frame}\r\n\r\n"))</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Cặp dấu thẳng bao đối số của closure. |
| 107 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;String&gt;()</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 108 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_bytes();</code> | Gọi phương thức `into_bytes` trên giá trị của dòng trước trong chuỗi xử lý. |
| 109 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let chunks = bytes</code> | `let` gắn tên `chunks` với kết quả biểu thức bên phải. |
| 110 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.chunks(17)</code> | Gọi phương thức `chunks` trên giá trị của dòng trước trong chuỗi xử lý. |
| 111 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(Bytes::copy_from_slice)</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 112 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect::&lt;Vec&lt;_&gt;&gt;();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 113 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stream =</code> | `let` gắn tên `stream` với kết quả biểu thức bên phải. |
| 114 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;futures_util::stream::iter(chunks.into_iter().map(Ok::&lt;_, std::convert::Infallible&gt;));</code> | Tạo iterator mượn các phần tử. Tạo iterator từ giá trị được chuyển ownership. Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. |
| 115 | <code>&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 116 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;[(CONTENT_TYPE, "text/event-stream")],</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 117 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Body::from_stream(stream),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 118 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 119 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.into_response()</code> | Gọi phương thức `into_response` trên giá trị của dòng trước trong chuỗi xử lý. |
| 120 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 121 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 122 | <code>struct Fixture {</code> | Khai báo `struct` `Fixture` để nhóm các trường hoặc phần tử thành một kiểu. |
| 123 | <code>&nbsp;&nbsp;&nbsp;&nbsp;app: Router,</code> | Trường hoặc tham số `app` (router HTTP đang được ghép) có kiểu `Router`. |
| 124 | <code>&nbsp;&nbsp;&nbsp;&nbsp;db: PgPool,</code> | Trường hoặc tham số `db` (pool kết nối PostgreSQL) có kiểu `PgPool`, pool chia sẻ kết nối PostgreSQL. |
| 125 | <code>&nbsp;&nbsp;&nbsp;&nbsp;account: Uuid,</code> | Trường hoặc tham số `account` (tài khoản của phiên đã xác thực) có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 126 | <code>&nbsp;&nbsp;&nbsp;&nbsp;other: Uuid,</code> | Trường hoặc tham số `other` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 127 | <code>&nbsp;&nbsp;&nbsp;&nbsp;member: Uuid,</code> | Trường hoặc tham số `member` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 128 | <code>&nbsp;&nbsp;&nbsp;&nbsp;group: Uuid,</code> | Trường hoặc tham số `group` có kiểu `Uuid`, UUID có kiểu rõ ràng. |
| 129 | <code>&nbsp;&nbsp;&nbsp;&nbsp;token: String,</code> | Trường hoặc tham số `token` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 130 | <code>&nbsp;&nbsp;&nbsp;&nbsp;other_token: String,</code> | Trường hoặc tham số `other_token` có kiểu `String`, chuỗi UTF-8 sở hữu bộ nhớ. |
| 131 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 132 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 133 | <code>impl Fixture {</code> | Bắt đầu khối impl cho `Fixture`. Nếu có for, kiểu phía sau đang triển khai trait ở phía trước. |
| 134 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn new(provider: String) -&gt; Self {</code> | Khai báo hàm `new`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Self`. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 135 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let url = std::env::var("AI_TEST_DATABASE_URL")</code> | `let` gắn tên `url` với kết quả biểu thức bên phải. |
| 136 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.expect("set the disposable migrated PostgreSQL URL");</code> | Lấy giá trị và panic với thông điệp nếu giả định sai. |
| 137 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let options = url.parse::&lt;PgConnectOptions&gt;().unwrap();</code> | `let` gắn tên `options` với kết quả biểu thức bên phải. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 138 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(matches!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro matches! trả bool khi pattern khớp. Dấu thẳng trong pattern cho phép một trong nhiều lựa chọn. |
| 139 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;options.get_host(),</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 140 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"127.0.0.1" &#124; "localhost" &#124; "::1"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 141 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;));</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 142 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 143 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;options</code> | Dùng `options` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 144 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get_database()</code> | Gọi phương thức `get_database` trên giá trị của dòng trước trong chuỗi xử lý. |
| 145 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.is_some_and(&#124;name&#124; name.ends_with("_test"))</code> | Kiểm điều kiện chỉ khi Option chứa Some. Cặp dấu thẳng bao đối số của closure. |
| 146 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 147 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let db = PgPoolOptions::new()</code> | `let` gắn tên `db` (pool kết nối PostgreSQL) với kết quả biểu thức bên phải. |
| 148 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.max_connections(4)</code> | Gọi phương thức `max_connections` trên giá trị của dòng trước trong chuỗi xử lý. |
| 149 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.connect_with(options)</code> | Gọi phương thức `connect_with` trên giá trị của dòng trước trong chuỗi xử lý. |
| 150 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 151 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 152 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let mut config = Config::from_env().unwrap();</code> | `let mut` gắn tên `config` (cấu hình runtime đã được parse) với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 153 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config.api_prefix = "api/v1".to_owned();</code> | Cập nhật `config.api_prefix` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 154 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config.app_env = "staging".to_owned();</code> | Cập nhật `config.app_env` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 155 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config.openai_api_key = "local-fixture-key".to_owned();</code> | Cập nhật `config.openai_api_key` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 156 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config.openai_model = "local-fixture-model".to_owned();</code> | Cập nhật `config.openai_model` bằng toán tử `=` từ kết quả biểu thức bên phải. Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 157 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;config.openai_base_url = provider;</code> | Cập nhật `config.openai_base_url` bằng toán tử `=` từ kết quả biểu thức bên phải. |
| 158 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let state = AppState::new(db.clone(), config).unwrap();</code> | `let` gắn tên `state` (trạng thái chia sẻ gồm pool, HTTP client và cấu hình) với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 159 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let (account, other, member, owner, foreign, group) = (</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 160 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4(),</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 161 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4(),</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 162 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4(),</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 163 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4(),</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 164 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4(),</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 165 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Uuid::new_v4(),</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 166 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 167 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for id in [account, other] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 168 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO accounts(id,email,updated_at) VALUES($1,$2,now())")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 169 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 170 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(format!("{id}@assistant.example"))</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 171 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 172 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 173 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 174 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 175 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO groups(id,account_id,name) VALUES($1,$2,'VN38')")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 176 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(group)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 177 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 178 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 179 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 180 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 181 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;for (id, tenant, phone, imsi, number, is_owner, data) in [</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 182 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 183 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;member,</code> | Dùng `member` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 184 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 185 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"0912345678",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 186 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"001234567890123",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 187 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"4567890123",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 188 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false,</code> | Dùng `false` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 189 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;10.75,</code> | Dùng `10.75` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 190 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 191 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 192 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;owner,</code> | Dùng `owner` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 193 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 194 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"0912345679",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 195 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"001234567890124",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 196 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"4567890124",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 197 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Dùng `true` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 198 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;50.50,</code> | Dùng `50.50` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 199 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 200 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 201 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;foreign,</code> | Dùng `foreign` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 202 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;other,</code> | Dùng `other` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 203 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"0912345678",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 204 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"001234567890123",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 205 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"4567890123",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 206 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false,</code> | Dùng `false` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 207 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;99.75,</code> | Dùng `99.75` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 208 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 209 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;] {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 210 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO sims(id,account_id,phone_number,imsi,internal_imsi,product_code,status,sog_is_owner,created_at)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 211 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES($1,$2,$3,$4,$5,'TEST',2,$6,CURRENT_DATE)").bind(id).bind(tenant).bind(phone).bind(imsi).bind(number).bind(is_owner)</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4`, `$5`, `$6` lúc thực thi. |
| 212 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db).await.unwrap();</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 213 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO monthly_data_usage(id,account_id,msisdn,month,data_used_mb) VALUES($1,$2,$3,'2026-11',$4)")</code> | Biểu thức SQL tham chiếu đến tham số bind của driver. |
| 214 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4()).bind(tenant).bind(phone).bind(data).execute(&amp;db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 215 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if tenant == account {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 216 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("INSERT INTO sim_groups(account_id,sim_id,group_id) VALUES($1,$2,$3)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 217 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 218 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 219 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(group)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 220 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 221 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 222 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 223 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 224 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 225 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let token = &#124;id&#124; {</code> | `let` gắn tên `token` với kết quả biểu thức bên phải. Cặp dấu thẳng bao đối số của closure. |
| 226 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;issue_token(</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 227 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;state,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 228 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;Account {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 229 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;id,</code> | Dùng `id` (khóa định danh duy nhất của bản ghi) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 230 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;email: format!("{id}@assistant.example"),</code> | Gán `email` (địa chỉ tài khoản dùng tại bước xác thực) từ biểu thức bên phải trong struct hoặc tham số có tên. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 231 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;},</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 232 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Utc::now().timestamp() + 120,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 233 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 234 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 235 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;};</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 236 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Self {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 237 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;app: router(state.clone()),</code> | Gán `app` (router HTTP đang được ghép) từ biểu thức bên phải trong struct hoặc tham số có tên. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 238 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;db,</code> | Dùng `db` (pool kết nối PostgreSQL) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 239 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;account,</code> | Dùng `account` (tài khoản của phiên đã xác thực) làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 240 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;other,</code> | Dùng `other` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 241 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;member,</code> | Dùng `member` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 242 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;group,</code> | Dùng `group` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 243 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;token: token(account),</code> | Gán `token` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 244 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;other_token: token(other),</code> | Gán `other_token` từ biểu thức bên phải trong struct hoặc tham số có tên. |
| 245 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 246 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 247 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 248 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn request(</code> | Khai báo hàm `request`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 249 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 250 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;method: Method,</code> | Trường hoặc tham số `method` có kiểu `Method`. |
| 251 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;path: &amp;str,</code> | Trường hoặc tham số `path` có kiểu `&str` là tham chiếu mượn để đọc. |
| 252 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data: Option&lt;Value&gt;,</code> | Trường hoặc tham số `data` (payload nghiệp vụ đang được xử lý) có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 253 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: StatusCode,</code> | Trường hoặc tham số `status` có kiểu `StatusCode`, mã trạng thái HTTP. |
| 254 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;other: bool,</code> | Trường hoặc tham số `other` có kiểu `bool`, giá trị đúng hoặc sai. |
| 255 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; (String, String) {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 256 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let request = Request::builder()</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. |
| 257 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.method(method)</code> | Gọi phương thức `method` trên giá trị của dòng trước trong chuỗi xử lý. |
| 258 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.uri(format!("/api/v1{path}"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 259 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header(</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 260 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"authorization",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 261 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;format!(</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 262 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"Bearer {}",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 263 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if other {</code> | Chỉ chạy khối kế tiếp khi biểu thức điều kiện đúng. |
| 264 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self.other_token</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 265 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;} else {</code> | Chạy nhánh dự phòng khi điều kiện trước sai. |
| 266 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self.token</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 267 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 268 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;),</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu phẩy ngăn các mục cùng cấp. |
| 269 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 270 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.header(CONTENT_TYPE, "application/json")</code> | Đọc hoặc thêm một header của giao thức HTTP. |
| 271 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.body(data.map_or_else(Body::empty, &#124;value&#124; Body::from(value.to_string())))</code> | Tạo String từ dạng hiển thị của giá trị. Cặp dấu thẳng bao đối số của closure. |
| 272 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 273 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let response = self.app.clone().oneshot(request).await.unwrap();</code> | `let` gắn tên `response` (phản hồi từ API, database hoặc handler) với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 274 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let observed = response.status();</code> | `let` gắn tên `observed` với kết quả biểu thức bên phải. |
| 275 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let content_type = response</code> | `let` gắn tên `content_type` với kết quả biểu thức bên phải. |
| 276 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.headers()</code> | Gọi phương thức `headers` trên giá trị của dòng trước trong chuỗi xử lý. |
| 277 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.get(CONTENT_TYPE)</code> | Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. |
| 278 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.and_then(&#124;value&#124; value.to_str().ok())</code> | Tiếp tục qua bước có thể thiếu hoặc lỗi, tùy Option hay Result. Cặp dấu thẳng bao đối số của closure. |
| 279 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap_or_default()</code> | Lấy giá trị hiện tại hoặc giá trị mặc định của kiểu. |
| 280 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_owned();</code> | Tạo giá trị sở hữu độc lập với tham chiếu hiện tại. |
| 281 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let body = String::from_utf8(</code> | `let` gắn tên `body` (dữ liệu body của request) với kết quả biểu thức bên phải. |
| 282 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;to_bytes(response.into_body(), 2_097_152)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 283 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 284 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 285 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.to_vec(),</code> | Gọi phương thức `to_vec` trên giá trị của dòng trước trong chuỗi xử lý. |
| 286 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 287 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 288 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(observed, status, "{path} {body}");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 289 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;(content_type, body)</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 290 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 291 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 292 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn json(</code> | Khai báo hàm `json`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 293 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;self,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 294 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;method: Method,</code> | Trường hoặc tham số `method` có kiểu `Method`. |
| 295 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;path: &amp;str,</code> | Trường hoặc tham số `path` có kiểu `&str` là tham chiếu mượn để đọc. |
| 296 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;data: Option&lt;Value&gt;,</code> | Trường hoặc tham số `data` (payload nghiệp vụ đang được xử lý) có kiểu `Option<Value>` cho phép có dữ liệu hoặc None. |
| 297 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;status: StatusCode,</code> | Trường hoặc tham số `status` có kiểu `StatusCode`, mã trạng thái HTTP. |
| 298 | <code>&nbsp;&nbsp;&nbsp;&nbsp;) -&gt; Value {</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 299 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;serde_json::from_str(&amp;self.request(method, path, data, status, false).await.1).unwrap()</code> | Parse dữ liệu từ tham chiếu chuỗi sang kiểu đích. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 300 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 301 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn detail(&amp;self, path: &amp;str) -&gt; Value {</code> | Khai báo hàm `detail`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 302 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.json(Method::GET, path, None, StatusCode::OK).await</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 303 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 304 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn message(&amp;self, path: &amp;str, content: &amp;str) -&gt; Value {</code> | Khai báo hàm `message`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `Value`, JSON có kiểu xác định khi chạy. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 305 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;self.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 306 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 307 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{path}/messages"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 308 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"requestId":Uuid::new_v4(),"content":content})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 309 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 310 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 311 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 312 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 313 | <code>&nbsp;&nbsp;&nbsp;&nbsp;async fn sim_status(&amp;self) -&gt; i32 {</code> | Khai báo hàm `sim_status`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Phần sau -> là kiểu kết quả `i32`, số nguyên có dấu 32 bit. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 314 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query_scalar("SELECT status FROM sims WHERE account_id=$1 AND id=$2")</code> | Tạo truy vấn trả về một cột mỗi hàng. |
| 315 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(self.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 316 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(self.member)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 317 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.fetch_one(&amp;self.db)</code> | Đọc đúng một hàng kỳ vọng từ PostgreSQL. |
| 318 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 319 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 320 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 321 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 322 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 323 | <code>fn latest_assistant(detail: &amp;Value) -&gt; &amp;Value {</code> | Khai báo hàm `latest_assistant`. Phần sau -> là kiểu kết quả `&Value` là tham chiếu mượn để đọc. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 324 | <code>&nbsp;&nbsp;&nbsp;&nbsp;detail["messages"]</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 325 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.as_array()</code> | Kiểm JSON là mảng và mượn danh sách phần tử. |
| 326 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 327 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 328 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.rev()</code> | Gọi phương thức `rev` trên giá trị của dòng trước trong chuỗi xử lý. |
| 329 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;message&#124; message["role"] == "assistant")</code> | Cặp dấu thẳng bao đối số của closure. |
| 330 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 331 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 332 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 333 | <code>#[tokio::test]</code> | Đánh dấu hàm kiểm thử. Thuộc tính Tokio còn cấp runtime để hàm có thể await. |
| 334 | <code>#[ignore = "requires a disposable migrated PostgreSQL at AI_TEST_DATABASE_URL and a local provider mock"]</code> | Test này cần phụ thuộc ngoài, thường là DB test. Chạy tường minh với tham số --ignored. |
| 335 | <code>async fn assistant_stream_confirm_import_export_and_hydrate() {</code> | Khai báo hàm `assistant_stream_confirm_import_export_and_hydrate`. async tạo future, cần await hoặc runtime để chạy đến khi hoàn tất. Tên hàm chỉ ra thao tác của khối bên dưới. |
| 336 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();</code> | `let` gắn tên `listener` với kết quả biểu thức bên phải. Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 337 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let address = listener.local_addr().unwrap();</code> | `let` gắn tên `address` với kết quả biểu thức bên phải. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 338 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let calls = Arc::new(AtomicUsize::new(0));</code> | `let` gắn tên `calls` với kết quả biểu thức bên phải. |
| 339 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let provider = Router::new()</code> | `let` gắn tên `provider` với kết quả biểu thức bên phải. |
| 340 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.route("/v1/responses", post(mock_provider))</code> | Gắn HTTP `POST` tại `/v1/responses` với handler `mock_provider`. |
| 341 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_state(calls.clone());</code> | Cung cấp AppState cho các extractor State của Axum. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 342 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let server = tokio::spawn(async move {</code> | `let` gắn tên `server` với kết quả biểu thức bên phải. Đăng ký future chạy nền trên Tokio. Khối async move chuyển các biến được capture vào future. |
| 343 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;axum::serve(listener, provider).await.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 344 | <code>&nbsp;&nbsp;&nbsp;&nbsp;});</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 345 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let fixture = Fixture::new(format!("http://{address}/v1")).await;</code> | `let` gắn tên `fixture` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 346 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let conversation = fixture</code> | `let` gắn tên `conversation` với kết quả biểu thức bên phải. |
| 347 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(Method::POST, "/ai/conversations", None, StatusCode::CREATED)</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 348 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 349 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let c = format!("/ai/conversations/{}", conversation["id"].as_str().unwrap());</code> | `let` gắn tên `c` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 350 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 351 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.request(Method::GET, &amp;c, None, StatusCode::NOT_FOUND, true)</code> | Gọi phương thức `request` trên giá trị của dòng trước trong chuỗi xử lý. |
| 352 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 353 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let workbook = json!({"requestId":Uuid::new_v4(),"filename":"SIM.xlsx","sheet":"Sheet 1",</code> | `let` gắn tên `workbook` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 354 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"mapping":{"phone":0,"imsi":1,"internalImsi":2},</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 355 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"rows":[{"row":2,"phone":"(091) 234-5678","imsi":"001234567890123","internalImsi":"4567890123"}]});</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 356 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let info = fixture</code> | `let` gắn tên `info` với kết quả biểu thức bên phải. |
| 357 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 358 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 359 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{c}/imports"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 360 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(workbook.clone()),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 361 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 362 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 363 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 364 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(info["simCount"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 365 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let replay = fixture</code> | `let` gắn tên `replay` với kết quả biểu thức bên phải. |
| 366 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 367 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 368 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{c}/imports"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 369 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(workbook.clone()),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 370 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 371 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 372 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 373 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(replay["id"], info["id"]);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 374 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut invalid = workbook;</code> | `let mut` gắn tên `invalid` với kết quả biểu thức bên phải. Có thể ghi lại hoặc mượn biến để sửa. |
| 375 | <code>&nbsp;&nbsp;&nbsp;&nbsp;invalid["requestId"] = json!(Uuid::new_v4());</code> | Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 376 | <code>&nbsp;&nbsp;&nbsp;&nbsp;invalid["rows"][0]["imsi"] = json!("001234567890124");</code> | Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 377 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let issues = fixture</code> | `let` gắn tên `issues` với kết quả biểu thức bên phải. |
| 378 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 379 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 380 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{c}/imports"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 381 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(invalid),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 382 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::UNPROCESSABLE_ENTITY,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 383 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 384 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 385 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(issues["issues"][0]["row"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 386 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 387 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let request = json!({"requestId":Uuid::new_v4(),"content":"Đặt 0912345678 về Mới"});</code> | `let` gắn tên `request` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 388 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (headers, body) = fixture</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 389 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.request(</code> | Gọi phương thức `request` trên giá trị của dòng trước trong chuỗi xử lý. |
| 390 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 391 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{c}/messages/stream"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 392 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(request.clone()),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. |
| 393 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 394 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;false,</code> | Dùng `false` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 395 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 396 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 397 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(headers.starts_with("text/event-stream"));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 398 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(!body.contains("private reasoning"));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 399 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(!body.contains("Đã xử lý."));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Kiểm tra tập hoặc chuỗi có chứa giá trị mục tiêu. |
| 400 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let packets: Vec&lt;Value&gt; = body</code> | `let` gắn tên `packets` với kết quả biểu thức bên phải. Kiểu được khai báo là `Vec<Value>` là danh sách có thể tăng độ dài. |
| 401 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.lines()</code> | Gọi phương thức `lines` trên giá trị của dòng trước trong chuỗi xử lý. |
| 402 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.filter_map(&#124;line&#124; line.strip_prefix("data: "))</code> | Vừa biến đổi phần tử vừa bỏ các kết quả None. Cặp dấu thẳng bao đối số của closure. |
| 403 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.map(&#124;line&#124; serde_json::from_str(line).unwrap())</code> | Áp closure cho mỗi phần tử hoặc giá trị Some/Ok của receiver. Parse dữ liệu từ tham chiếu chuỗi sang kiểu đích. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Cặp dấu thẳng bao đối số của closure. |
| 404 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.collect();</code> | Thu kết quả iterator vào collection mà kiểu đích yêu cầu. |
| 405 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(packets[0]["type"], "ready");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 406 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 407 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;packets</code> | Dùng `packets` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 408 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 409 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.any(&#124;event&#124; event["type"] == "text" &amp;&amp; event["text"] == "Đang kiểm tra.")</code> | Cặp dấu thẳng bao đối số của closure. && đòi cả hai vế đúng và có cơ chế đoản mạch. |
| 410 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 411 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(packets.iter().any(&#124;event&#124; event["type"] == "reset"));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Tạo iterator mượn các phần tử. Cặp dấu thẳng bao đối số của closure. |
| 412 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(packets.last().unwrap()["status"], "completed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 413 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let action = fixture.detail(&amp;c).await["actions"][0].clone();</code> | `let` gắn tên `action` (yêu cầu thay đổi do AI đưa ra, gắn trạng thái và hạn) với kết quả biểu thức bên phải. Sao chép giá trị theo hợp đồng Clone. Với Arc và pool, bản sao dùng chung tài nguyên. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 414 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let action_id = action["id"].as_str().unwrap();</code> | `let` gắn tên `action_id` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 415 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(action["status"], "pending");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 416 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(fixture.sim_status().await, 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 417 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 418 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.request(</code> | Gọi phương thức `request` trên giá trị của dòng trước trong chuỗi xử lý. |
| 419 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 420 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/ai/actions/{action_id}/confirm"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 421 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 422 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 423 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Dùng `true` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 424 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 425 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 426 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let confirm_path = format!("/ai/actions/{action_id}/confirm");</code> | `let` gắn tên `confirm_path` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 427 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (first, second) = tokio::join!(</code> | Dùng pattern để tách giá trị thành các thành phần. Với let ... else, nhánh else thoát sớm nếu pattern không khớp. |
| 428 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture.json(Method::POST, &amp;confirm_path, None, StatusCode::CREATED),</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 429 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture.json(Method::POST, &amp;confirm_path, None, StatusCode::CREATED),</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 430 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 431 | <code>&nbsp;&nbsp;&nbsp;&nbsp;for confirmed in [first, second] {</code> | Duyệt iterator hoặc khoảng giá trị, nhận từng phần tử vào biến vòng lặp. |
| 432 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(confirmed["status"], "succeeded");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 433 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(confirmed["result"]["affected"], 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 434 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 435 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(fixture.sim_status().await, 1);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 436 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let prior = calls.load(Ordering::SeqCst);</code> | `let` gắn tên `prior` với kết quả biểu thức bên phải. |
| 437 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let saved = fixture</code> | `let` gắn tên `saved` với kết quả biểu thức bên phải. |
| 438 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 439 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 440 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{c}/messages"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 441 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(request),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. |
| 442 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 443 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 444 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 445 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(saved["status"], "completed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 446 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(calls.load(Ordering::SeqCst), prior);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 447 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 448 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let outcome = fixture.message(&amp;c, "Đặt 0912345678 về Mới lần 2").await;</code> | `let` gắn tên `outcome` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 449 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(outcome["status"], "completed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 450 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let current = fixture.detail(&amp;c).await;</code> | `let` gắn tên `current` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 451 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let stale = latest_assistant(&amp;current)["actionId"].as_str().unwrap();</code> | `let` gắn tên `stale` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 452 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE sims SET status=6 WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 453 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(fixture.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 454 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(fixture.member)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 455 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;fixture.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 456 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 457 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 458 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 459 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 460 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 461 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 462 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/ai/actions/{stale}/confirm"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 463 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 464 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CONFLICT</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 465 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 466 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await["status"],</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 467 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"stale"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 468 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 469 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(fixture.sim_status().await, 6);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 470 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 471 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let query = fixture</code> | `let` gắn tên `query` (đầu vào lọc hoặc đối tượng biểu diễn câu truy vấn) với kết quả biểu thức bên phải. |
| 472 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.message(&amp;c, "Hãy thống kê dung lượng tháng 2026-11 của nhóm VN38")</code> | Gọi phương thức `message` trên giá trị của dòng trước trong chuỗi xử lý. |
| 473 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 474 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(query["status"], "completed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 475 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let detail = fixture.detail(&amp;c).await;</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 476 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let message = latest_assistant(&amp;detail);</code> | `let` gắn tên `message` với kết quả biểu thức bên phải. |
| 477 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = message["queryResults"][0]["id"].as_str().unwrap();</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 478 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let summary = message["queryResults"][0]["summary"].as_array().unwrap();</code> | `let` gắn tên `summary` với kết quả biểu thức bên phải. Kiểm JSON là mảng và mượn danh sách phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 479 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 480 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;summary.iter().find(&#124;item&#124; item["key"] == "sum").unwrap()["value"],</code> | Tạo iterator mượn các phần tử. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Cặp dấu thẳng bao đối số của closure. |
| 481 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;10.75</code> | Dùng `10.75` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 482 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 483 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 484 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;summary</code> | Dùng `summary` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 485 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.iter()</code> | Tạo iterator mượn các phần tử. |
| 486 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.find(&#124;item&#124; item["key"] == "ownerSum")</code> | Cặp dấu thẳng bao đối số của closure. |
| 487 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap()["value"],</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 488 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;50.5</code> | Dùng `50.5` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 489 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 490 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let results_path = format!(</code> | `let` gắn tên `results_path` với kết quả biểu thức bên phải. Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 491 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"{c}/messages/{}/results/{result}?pageSize=20",</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 492 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;message["id"].as_str().unwrap()</code> | Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 493 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 494 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let hydrated = fixture.detail(&amp;results_path).await;</code> | `let` gắn tên `hydrated` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 495 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(hydrated["id"], result);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 496 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(hydrated["rows"][0]["label"], "VN38");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 497 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(hydrated["rows"][0]["ownerSum"], 50.5);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 498 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 499 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.request(</code> | Gọi phương thức `request` trên giá trị của dòng trước trong chuỗi xử lý. |
| 500 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::GET,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 501 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;results_path,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 502 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 503 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::NOT_FOUND,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 504 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;true,</code> | Dùng `true` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 505 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 506 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 507 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 508 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 509 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture.message(&amp;c, "Tìm nhóm VN37").await["status"],</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 510 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"completed"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 511 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 512 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let detail = fixture.detail(&amp;c).await;</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 513 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let choice = latest_assistant(&amp;detail);</code> | `let` gắn tên `choice` với kết quả biểu thức bên phải. |
| 514 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let resolution = &amp;choice["resolution"];</code> | `let` gắn tên `resolution` với kết quả biểu thức bên phải. Dấu & tạo tham chiếu vào dữ liệu đang tồn tại. |
| 515 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(resolution["candidates"][0]["id"], json!(fixture.group));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 516 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert!(resolution.get("context").is_none());</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Đọc phần tử theo khóa hoặc chỉ số và giữ khả năng mục đó vắng mặt. Kiểm tra Option đang vắng mặt. |
| 517 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let choice = json!({"sourceMessageId":choice["id"],"resolutionId":resolution["id"],"candidateId":fixture.group});</code> | `let` gắn tên `choice` với kết quả biểu thức bên phải. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 518 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let prior = calls.load(Ordering::SeqCst);</code> | `let` gắn tên `prior` với kết quả biểu thức bên phải. |
| 519 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let result = fixture</code> | `let` gắn tên `result` với kết quả biểu thức bên phải. |
| 520 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 521 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 522 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("{c}/messages"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 523 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"requestId":Uuid::new_v4(),"content":"Chọn nhóm","selection":choice})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 524 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 525 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 526 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 527 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(result["status"], "completed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 528 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(calls.load(Ordering::SeqCst), prior);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 529 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 530 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 531 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 532 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.message(&amp;c, "Xuất phone và nhóm nội bộ của VN38")</code> | Gọi phương thức `message` trên giá trị của dòng trước trong chuỗi xử lý. |
| 533 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await["status"],</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 534 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"completed"</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 535 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 536 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let detail = fixture.detail(&amp;c).await;</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 537 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let export = latest_assistant(&amp;detail)["actionId"].as_str().unwrap();</code> | `let` gắn tên `export` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 538 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let data = fixture</code> | `let` gắn tên `data` (payload nghiệp vụ đang được xử lý) với kết quả biểu thức bên phải. |
| 539 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 540 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 541 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/ai/actions/{export}/export"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 542 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 543 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 544 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 545 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 546 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(data["total"], 2);</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 547 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(data["rows"][0]["simGroups"], "VN38");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 548 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 549 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 550 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 551 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/ai/actions/{export}/cancel"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 552 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 553 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 554 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 555 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 556 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 557 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 558 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 559 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/ai/actions/{export}/export"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 560 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 561 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CONFLICT,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 562 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 563 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 564 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let imported_action = fixture.json(Method::POST, &amp;format!("{c}/messages"), Some(json!({</code> | `let` gắn tên `imported_action` với kết quả biểu thức bên phải. Đọc hoặc ghi body JSON theo kiểu của receiver. Macro format! điền các giá trị vào chuỗi mẫu và trả String. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 565 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"requestId":Uuid::new_v4(),"content":"Xuất phone của danh sách đã nhập","importId":info["id"],</code> | Chuỗi literal. Dạng r# giữ nội dung thô, tiện cho SQL, JSON hoặc regex chứa dấu gạch chéo. |
| 566 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})), StatusCode::CREATED).await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 567 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(imported_action["status"], "completed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 568 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let detail = fixture.detail(&amp;c).await;</code> | `let` gắn tên `detail` với kết quả biểu thức bên phải. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 569 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let export = latest_assistant(&amp;detail)["actionId"].as_str().unwrap();</code> | `let` gắn tên `export` với kết quả biểu thức bên phải. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 570 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let from_import = fixture</code> | `let` gắn tên `from_import` với kết quả biểu thức bên phải. |
| 571 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 572 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::POST,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 573 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;format!("/ai/actions/{export}/export"),</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 574 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;None,</code> | Biểu thị không có dữ liệu để caller xử lý theo kiểu. |
| 575 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::CREATED,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 576 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 577 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 578 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(from_import["rows"], json!([{"phone":"0912345678"}]));</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 579 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 580 | <code>&nbsp;&nbsp;&nbsp;&nbsp;fixture</code> | Dùng `fixture` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 581 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 582 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Method::PATCH,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 583 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&amp;c,</code> | Một phần tử của danh sách, phép chiếu, struct literal hoặc danh sách đối số đang mở. |
| 584 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Some(json!({"archived":true})),</code> | Bọc dữ liệu đang có vào Option để caller xử lý theo kiểu. Macro json! dựng serde_json::Value để lưu hoặc trả qua HTTP. |
| 585 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;StatusCode::OK,</code> | Chọn biến thể hoặc hằng số trong kiểu đã chỉ rõ bằng đường dẫn ::. |
| 586 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 587 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 588 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 589 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;fixture.detail("/ai/conversations?archived=true").await["total"],</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 590 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;1</code> | Dùng `1` làm đối số, phần tử hoặc giá trị của biểu thức bao ngoài. |
| 591 | <code>&nbsp;&nbsp;&nbsp;&nbsp;);</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. Dấu chấm phẩy kết thúc câu lệnh. |
| 592 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 593 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expired = fixture</code> | `let` gắn tên `expired` với kết quả biểu thức bên phải. |
| 594 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.json(Method::POST, "/ai/conversations", None, StatusCode::CREATED)</code> | Đọc hoặc ghi body JSON theo kiểu của receiver. |
| 595 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 596 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expired_id: Uuid = expired["id"].as_str().unwrap().parse().unwrap();</code> | `let` gắn tên `expired_id` với kết quả biểu thức bên phải. Kiểu được khai báo là `Uuid`, UUID có kiểu rõ ràng. Mượn chuỗi &str từ giá trị hiện tại, hoặc kiểm kiểu chuỗi nếu receiver là JSON. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Chuyển chuỗi sang kiểu đích và báo lỗi nếu định dạng sai. |
| 597 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let expired_request = Uuid::new_v4();</code> | `let` gắn tên `expired_request` với kết quả biểu thức bên phải. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 598 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("UPDATE ai_conversations SET active_turn_id=$3,lease_expires_at=now()-interval '1 minute' WHERE account_id=$1 AND id=$2")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 599 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind(fixture.account).bind(expired_id).bind(expired_request).execute(&amp;fixture.db).await.unwrap();</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 600 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query(</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 601 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"INSERT INTO ai_messages(id,account_id,conversation_id,request_id,role,status,content)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 602 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;VALUES($1,$2,$3,$4,'user','processing','Lượt bị gián đoạn')",</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. Ứng dụng bind `$1`, `$2`, `$3`, `$4` lúc thực thi. |
| 603 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 604 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(Uuid::new_v4())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. Sinh UUID v4 ngẫu nhiên cho bản ghi hoặc fixture. |
| 605 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(fixture.account)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 606 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(expired_id)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 607 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.bind(expired_request)</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 608 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;fixture.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 609 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 610 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 611 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let recovered = fixture</code> | `let` gắn tên `recovered` với kết quả biểu thức bên phải. |
| 612 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.detail(&amp;format!("/ai/conversations/{expired_id}"))</code> | Macro format! điền các giá trị vào chuỗi mẫu và trả String. |
| 613 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await;</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 614 | <code>&nbsp;&nbsp;&nbsp;&nbsp;assert_eq!(recovered["messages"][0]["status"], "failed");</code> | So sánh kết quả với điều kiện hoặc giá trị mong đợi của test. |
| 615 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 616 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sqlx::query("DELETE FROM accounts WHERE id=ANY($1)")</code> | Khởi tạo truy vấn database hoặc thêm query string vào HTTP request theo receiver. |
| 617 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.bind([fixture.account, fixture.other].as_slice())</code> | Truyền giá trị làm tham số SQL. Driver giữ giá trị tách biệt với văn bản SQL. |
| 618 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.execute(&amp;fixture.db)</code> | Thực thi statement và nhận kết quả thực thi, thường dùng cho ghi dữ liệu. |
| 619 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | Tạm nhường quyền chạy trong lúc chờ future hoàn tất. |
| 620 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.unwrap();</code> | Lấy giá trị khi dữ liệu fixture hoặc invariant đảm bảo tồn tại. |
| 621 | <code>&nbsp;&nbsp;&nbsp;&nbsp;server.abort();</code> | Tiếp tục biểu thức từ dòng trên. Kiểu và tác dụng phụ thuộc vào lời gọi hoặc khối mà dòng này nằm trong. |
| 622 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
