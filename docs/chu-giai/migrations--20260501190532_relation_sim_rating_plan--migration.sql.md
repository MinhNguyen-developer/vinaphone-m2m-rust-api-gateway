# Chú giải migrations/20260501190532_relation_sim_rating_plan/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260501190532_relation_sim_rating_plan` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260501190532_relation_sim_rating_plan/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>ALTER TABLE "sims" ADD CONSTRAINT "sims_rating_plan_id_fkey" FOREIGN KEY ("rating_plan_id") REFERENCES "rating_plans"("rating_plan_id") ON DELETE SET NULL ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
