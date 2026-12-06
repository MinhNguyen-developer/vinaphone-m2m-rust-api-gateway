# Chú giải .dockerignore

Giảm nội dung gửi vào Docker build và loại file môi trường khỏi build context.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../.dockerignore)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>.git</code> | Bỏ qua file khớp mẫu `.git`. |
| 2 | <code>target</code> | Bỏ qua file khớp mẫu `target`. |
| 3 | <code>.env</code> | Bỏ qua file khớp mẫu `.env`. |
| 4 | <code>.env.*</code> | Bỏ qua file khớp mẫu `.env.*`. |
| 5 | <code>*.dump</code> | Bỏ qua file khớp mẫu `*.dump`. |
| 6 | <code>docs/chu-giai/</code> | Bỏ qua file khớp mẫu `docs/chu-giai/`. |
