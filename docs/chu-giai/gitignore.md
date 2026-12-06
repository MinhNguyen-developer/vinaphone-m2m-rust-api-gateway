# Chú giải .gitignore

Giữ khóa bí mật, dữ liệu dump và sản phẩm biên dịch bên ngoài mã theo dõi bằng Git.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../.gitignore)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>/target/</code> | Bỏ qua file khớp mẫu `/target/`. |
| 2 | <code>/.env</code> | Bỏ qua file khớp mẫu `/.env`. |
| 3 | <code>/.env.*</code> | Bỏ qua file khớp mẫu `/.env.*`. |
| 4 | <code>!/.env.example</code> | Mẫu `!/.env.example` được đưa vào phạm vi theo dõi trở lại. |
| 5 | <code>*.dump</code> | Bỏ qua file khớp mẫu `*.dump`. |
| 6 | <code>.DS_Store</code> | Bỏ qua file khớp mẫu `.DS_Store`. |
