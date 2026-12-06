# Chú giải src/main.rs

Điểm chạy binary. Đọc cấu hình, tạo pool PostgreSQL, chọn lệnh CLI hoặc mở HTTP server và chờ tín hiệu dừng.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../src/main.rs)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>use std::{future::IntoFuture, net::SocketAddr, path::Path, time::Duration};</code> | use đưa bốn tên từ thư viện chuẩn vào scope. IntoFuture đổi server thành future, SocketAddr ghép IP và cổng, Path mượn đường dẫn, Duration biểu diễn khoảng thời gian. |
| 2 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 3 | <code>use anyhow::{Context, Result, bail};</code> | anyhow::Result chứa Ok hoặc lỗi CLI. Context thêm hành động đang thất bại vào lỗi. Macro bail! trả lỗi ngay. |
| 4 | <code>use gateway::{AppState, ai, backup, config::Config, database, router, sync};</code> | gateway là crate thư viện khai báo trong Cargo.toml. Binary dùng các module làm cấu hình, kết nối, router và job nền. |
| 5 | <code>use tokio::net::TcpListener;</code> | TcpListener là listener bất đồng bộ của Tokio để server chấp nhận kết nối TCP. |
| 6 | <code>use tracing_subscriber::EnvFilter;</code> | EnvFilter điều khiển event log được ghi dựa trên mức log và tên module. |
| 7 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 8 | <code>#[tokio::main]</code> | Macro thuộc tính tạo runtime Tokio rồi chạy future của main. Các thao tác I/O async cần runtime này. |
| 9 | <code>async fn main() -&gt; Result&lt;()&gt; {</code> | async fn cho phép chờ I/O bằng await. Result<()> biểu thị chạy thành công với giá trị unit hoặc kết thúc CLI bằng lỗi. |
| 10 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let mut arguments = std::env::args().skip(1);</code> | args() tạo iterator chuỗi đối số. skip(1) bỏ tên binary. let mut cần vì next() sửa vị trí của iterator. |
| 11 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let command = arguments.next();</code> | next() lấy đối số đầu tiên dưới dạng Option<String>. None tương ứng chạy không kèm lệnh. |
| 12 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if arguments.next().is_some() {</code> | Nếu đọc được đối số thứ hai, cú pháp lệnh sai. is_some() kiểm tra Option đang có đối số. |
| 13 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;bail!("Usage: vinaphone-m2m-rust-api-gateway [serve&#124;migrate&#124;seed]");</code> | bail! tạo lỗi với thông báo sử dụng và thoát main ngay. Dấu thẳng trong chuỗi trình bày các lựa chọn lệnh. |
| 14 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 15 | <code>&nbsp;&nbsp;&nbsp;&nbsp;if matches!(command.as_deref(), Some("help" &#124; "--help" &#124; "-h")) {</code> | as_deref() biến Option<String> thành Option<&str> để giữ biến gốc. matches! chấp nhận ba pattern chuỗi ngăn bởi dấu thẳng. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;println!("Usage: vinaphone-m2m-rust-api-gateway [serve&#124;migrate&#124;seed]");</code> | println! in hướng dẫn ra stdout. Đây là nhánh trợ giúp nên người dùng chưa cần tạo DB hoặc cấu hình khóa. |
| 17 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return Ok(());</code> | return Ok(()) kết thúc trợ giúp với mã thoát thành công. Cặp ngoặc bên trong tạo giá trị unit. |
| 18 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 19 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 20 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let config = Config::from_env()?;</code> | Config::from_env() đọc biến hệ điều hành và file .env. Toán tử ? chuyển lỗi đọc hoặc validation lên CLI. |
| 21 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tracing_subscriber::fmt()</code> | fmt() bắt đầu dựng tracing subscriber để các event được định dạng thành dòng log. |
| 22 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.with_env_filter(</code> | with_env_filter đăng ký bộ lọc log lấy từ cấu hình của ứng dụng. |
| 23 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;EnvFilter::try_new(&amp;config.rust_log).unwrap_or_else(&#124;_&#124; EnvFilter::new("info")),</code> | try_new đọc biểu thức lọc bằng tham chiếu &. Nếu cấu hình không parse được, closure bỏ đối số lỗi và dùng mức info. |
| 24 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 25 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.init();</code> | init() đăng ký subscriber ở cấp tiến trình trước khi kết nối DB. |
| 26 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let database = database::connect(&amp;config).await?;</code> | Mượn config để kết nối PostgreSQL bằng pool. await chờ driver, dấu ? báo lỗi khi kết nối thất bại. |
| 27 | <code>&nbsp;&nbsp;&nbsp;&nbsp;match command.as_deref().unwrap_or("serve") {</code> | as_deref() mượn đối số. unwrap_or chọn serve khi giá trị là None. match dispatch theo tên lệnh. |
| 28 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"serve" =&gt; serve(AppState::new(database, config)?).await,</code> | Khởi tạo state từ pool và config rồi chuyển ownership vào serve. Dấu ? kiểm bước tạo HTTP client, await chờ server chạy. |
| 29 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"migrate" =&gt; {</code> | Nhánh migrate mở khối để chạy SQL và in kết quả tách riêng. |
| 30 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let count = database::migrate(&amp;database, Path::new("migrations")).await?;</code> | Path::new tạo đường dẫn mượn từ literal. migrate đọc các file theo thứ tự và trả số mục đã áp. |
| 31 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;println!("Applied {count} database migration(s)");</code> | println! nội suy số migration vào {count} khi in kết quả. |
| 32 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 33 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 34 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;"seed" =&gt; {</code> | Nhánh seed chạy bộ dữ liệu giả nếu DB cục bộ dùng tên thử nghiệm hợp lệ. |
| 35 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;database::seed(&amp;database).await?;</code> | database::seed mượn pool, ghi fixture theo giao dịch và có thể trả lỗi qua dấu ?. |
| 36 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;println!("Seed fixtures are available");</code> | In xác nhận sau khi bước nạp fixture trả thành công. |
| 37 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 38 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 39 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ =&gt; bail!("Usage: vinaphone-m2m-rust-api-gateway [serve&#124;migrate&#124;seed]"),</code> | Pattern _ khớp mọi lệnh còn lại và trả hướng dẫn dạng lỗi. |
| 40 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 41 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 42 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 43 | <code>async fn serve(state: AppState) -&gt; Result&lt;()&gt; {</code> | serve nhận quyền sở hữu AppState và trả Result<()> khi máy chủ dừng hay lỗi. |
| 44 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let address = SocketAddr::new(state.config.host, state.config.port);</code> | Ghép IP và cổng đã parse thành kiểu SocketAddr mà listener cần. |
| 45 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let listener = TcpListener::bind(address)</code> | TcpListener::bind yêu cầu hệ điều hành mở socket trên địa chỉ đã chọn. |
| 46 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.await</code> | await cho phép Tokio chờ việc bind hoàn tất mà vẫn chạy được task khác. |
| 47 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.context("Could not bind HTTP port")?;</code> | Thêm bối cảnh mở cổng vào lỗi, ví dụ khi một tiến trình khác đang dùng cổng đó. |
| 48 | <code>&nbsp;&nbsp;&nbsp;&nbsp;sync::recover_interrupted(&amp;state).await?;</code> | Đợi khôi phục trạng thái sync gián đoạn trong PostgreSQL trước khi nhận request. |
| 49 | <code>&nbsp;&nbsp;&nbsp;&nbsp;backup::start_background(state.clone())?;</code> | Clone state để backup task dùng cùng pool và config. Dấu ? bắt lỗi cấu hình cron hoặc SMTP. |
| 50 | <code>&nbsp;&nbsp;&nbsp;&nbsp;ai::start_background(state.clone());</code> | Đăng ký job dọn hội thoại. Job nhận state riêng để quyết định có chạy theo cấu hình. |
| 51 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 52 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tracing::info!(address = %listener.local_addr()?, "Vinaphone M2M API is listening");</code> | Ghi địa chỉ thực tế của listener bằng tracing. Dấu % định dạng địa chỉ theo trait Display. |
| 53 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let (stop, stopping) = tokio::sync::oneshot::channel();</code> | Tạo kênh có một tín hiệu dừng. Tuple destructuring tách đầu gửi stop và đầu nhận stopping. |
| 54 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let server = axum::serve(</code> | Tạo server Axum từ TCP listener và router chứa handler. |
| 55 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;listener,</code> | Đưa tên `listener` từ nhóm use vào scope của file. |
| 56 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;router(state).into_make_service_with_connect_info::&lt;SocketAddr&gt;(),</code> | Biến router thành service có địa chỉ peer. Giới hạn đọc kết quả AI dùng IP kết nối như NestJS. |
| 57 | <code>&nbsp;&nbsp;&nbsp;&nbsp;)</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 58 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.with_graceful_shutdown(async move {</code> | Đăng ký future báo ngừng nhận kết nối. async move chuyển đầu nhận tín hiệu vào future này. |
| 59 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let _ = stopping.await;</code> | Chờ tín hiệu qua oneshot. let _ bỏ kết quả vì việc có tín hiệu hay đầu gửi biến mất đều cho phép dừng. |
| 60 | <code>&nbsp;&nbsp;&nbsp;&nbsp;})</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 61 | <code>&nbsp;&nbsp;&nbsp;&nbsp;.into_future();</code> | Đổi server builder thành future để dùng trong tokio::select!. |
| 62 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tokio::pin!(server);</code> | pin! ghim future tại chỗ để hai nhánh có thể poll mà không di chuyển state bên trong. |
| 63 | <code>&nbsp;&nbsp;&nbsp;&nbsp;tokio::select! {</code> | tokio::select! chờ song song server hoàn tất hoặc hệ điều hành gửi tín hiệu dừng. |
| 64 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;result = &amp;mut server =&gt; result?,</code> | Nếu server kết thúc trước, lấy kết quả. &mut cho phép poll lại cùng future trong nhánh dừng. |
| 65 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ = shutdown_signal() =&gt; {</code> | Nếu có Ctrl+C hoặc SIGTERM, chuyển sang nhánh dừng có thời hạn. |
| 66 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;let _ = stop.send(());</code> | Gửi giá trị unit qua oneshot để Axum bắt đầu graceful shutdown. |
| 67 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;// A browser can hold an SSE connection open indefinitely.</code> | Chú thích ghi lý do dùng timeout. SSE trên dashboard có thể duy trì kết nối lâu. |
| 68 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;match tokio::time::timeout(Duration::from_secs(10), server).await {</code> | Cho các request đang chạy tối đa 10 giây để kết thúc rồi xét hai dạng kết quả thời hạn. |
| 69 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Ok(result) =&gt; result?,</code> | Khi server kết thúc trong thời hạn, chuyển lỗi thực từ server lên caller nếu có. |
| 70 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;Err(_) =&gt; tracing::warn!("Shutdown grace period elapsed"),</code> | Nếu quá thời hạn, ghi log chuẩn bị dừng tiến trình. |
| 71 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 72 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 73 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 74 | <code>&nbsp;&nbsp;&nbsp;&nbsp;Ok(())</code> | Bọc kết quả thành công vào Result để caller xử lý theo kiểu. |
| 75 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 76 | <code>&nbsp;</code> | Dòng trống tách hai đoạn xử lý để dễ đọc. |
| 77 | <code>async fn shutdown_signal() {</code> | Hàm async gom cách chờ tín hiệu của nền tảng. Nó trả unit sau khi có sự kiện dừng. |
| 78 | <code>&nbsp;&nbsp;&nbsp;&nbsp;#[cfg(unix)]</code> | cfg(unix) chỉ biên dịch khối tiếp theo trên hệ Unix, vì module tín hiệu thuộc nền tảng đó. |
| 79 | <code>&nbsp;&nbsp;&nbsp;&nbsp;{</code> | Mở phạm vi khối hoặc mở danh sách thành phần. Các dòng tiếp theo nằm bên trong biểu thức. |
| 80 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;use tokio::signal::unix::{SignalKind, signal};</code> | Đưa hàm đăng ký signal và enum SignalKind từ Tokio vào scope của khối. |
| 81 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;if let Ok(mut terminate) = signal(SignalKind::terminate()) {</code> | Nếu đăng ký SIGTERM thành công, if let Ok tách stream tín hiệu và cho phép recv() mượn để cập nhật. |
| 82 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;tokio::select! {</code> | Chờ Ctrl+C hoặc SIGTERM trong cùng select để hỗ trợ Terminal và container. |
| 83 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ = tokio::signal::ctrl_c() =&gt; {},</code> | Nhánh Ctrl+C chạy khối rỗng sau khi Tokio nhận được tín hiệu. |
| 84 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;_ = terminate.recv() =&gt; {},</code> | Nhánh SIGTERM hoàn tất khi receiver nhận tín hiệu dừng từ hệ điều hành. |
| 85 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 86 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;return;</code> | Sau khi một trong hai tín hiệu đã đến, quay về caller để kích hoạt shutdown. |
| 87 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 88 | <code>&nbsp;&nbsp;&nbsp;&nbsp;}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
| 89 | <code>&nbsp;&nbsp;&nbsp;&nbsp;let _ = tokio::signal::ctrl_c().await;</code> | Đường dự phòng trên nền khác hoặc khi chưa đăng ký SIGTERM. Chờ Ctrl+C rồi kết thúc hàm. |
| 90 | <code>}</code> | Đóng khối, lời gọi hoặc danh sách đã mở phía trên. |
