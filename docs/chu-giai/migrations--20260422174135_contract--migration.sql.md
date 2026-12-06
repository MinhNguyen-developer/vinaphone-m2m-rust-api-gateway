# Chú giải migrations/20260422174135_contract/migration.sql

Một bước thay đổi PostgreSQL từ lịch sử NestJS. Tên thư mục `20260422174135_contract` xác định thứ tự và khóa trong ledger.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../migrations/20260422174135_contract/migration.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>/*</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 2 | <code>&nbsp;&nbsp;Warnings:</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 3 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 4 | <code>&nbsp;&nbsp;- You are about to drop the column &#96;contract_info&#96; on the &#96;contracts&#96; table. All the data in the column will be lost.</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 5 | <code>&nbsp;&nbsp;- A unique constraint covering the columns &#96;[contract_id]&#96; on the table &#96;contracts&#96; will be added. If there are existing duplicate values, this will fail.</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 6 | <code>&nbsp;&nbsp;- Added the required column &#96;contract_id&#96; to the &#96;contracts&#96; table without a default value. This is not possible if the table is not empty.</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 7 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 8 | <code>*/</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 9 | <code>-- AlterTable</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 10 | <code>ALTER TABLE "contracts" DROP COLUMN "contract_info",</code> | Đổi cấu trúc của bảng đã tồn tại. |
| 11 | <code>ADD COLUMN     "birthday" DATE,</code> | Bổ sung cột vào bảng hiện có. |
| 12 | <code>ADD COLUMN     "center_code" VARCHAR(20),</code> | Bổ sung cột vào bảng hiện có. |
| 13 | <code>ADD COLUMN     "contact_address" TEXT,</code> | Bổ sung cột vào bảng hiện có. |
| 14 | <code>ADD COLUMN     "contact_phone" VARCHAR(20),</code> | Bổ sung cột vào bảng hiện có. |
| 15 | <code>ADD COLUMN     "contract_id" INTEGER NOT NULL,</code> | Bổ sung cột vào bảng hiện có. |
| 16 | <code>ADD COLUMN     "contractor" VARCHAR(50),</code> | Bổ sung cột vào bảng hiện có. |
| 17 | <code>ADD COLUMN     "customer_code" VARCHAR(100),</code> | Bổ sung cột vào bảng hiện có. |
| 18 | <code>ADD COLUMN     "customer_name" VARCHAR(255),</code> | Bổ sung cột vào bảng hiện có. |
| 19 | <code>ADD COLUMN     "payment_address" TEXT,</code> | Bổ sung cột vào bảng hiện có. |
| 20 | <code>ADD COLUMN     "payment_name" VARCHAR(255),</code> | Bổ sung cột vào bảng hiện có. |
| 21 | <code>ADD COLUMN     "route_code" VARCHAR(50);</code> | Bổ sung cột vào bảng hiện có. |
| 22 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 23 | <code>-- CreateIndex</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 24 | <code>CREATE UNIQUE INDEX "contracts_contract_id_key" ON "contracts"("contract_id");</code> | Tạo unique index để khóa trường có thể tra cứu nhanh và không có hai giá trị khóa giống nhau. |
| 25 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 26 | <code>-- AddForeignKey</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 27 | <code>ALTER TABLE "contracts" ADD CONSTRAINT "contracts_customer_code_fkey" FOREIGN KEY ("customer_code") REFERENCES "customers"("customer_code") ON DELETE SET NULL ON UPDATE CASCADE;</code> | Đổi cấu trúc của bảng đã tồn tại. |
