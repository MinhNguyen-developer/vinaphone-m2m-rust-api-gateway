# Chú giải fixtures/seed.sql

Nạp dữ liệu giả giống bộ seed cũ bằng SQL có khóa ổn định và có thể chạy lại.

[Mục lục từng file](index.md) · [Lộ trình học Rust](../hoc-rust.md) · [Mở file nguồn](../../fixtures/seed.sql)

| Dòng | Mã nguồn | Giải thích |
| ---: | --- | --- |
| 1 | <code>-- Stable fixture IDs make reruns additive. The Rust command allows only _dev and _test databases.</code> | Chú thích SQL ghi mục đích hoặc rủi ro của migration. PostgreSQL bỏ qua dòng này. |
| 2 | <code>INSERT INTO master_sims (id, code, phone_number, package_name, package_capacity_mb, used_mb, description)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 3 | <code>VALUES</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. |
| 4 | <code>&nbsp;&nbsp;('d0000001-0000-4000-8000-000000000001', 'm2m1', '0901900001', 'Gói M2M Lite 10GB', 10240, 1536, 'SIM chủ cho nhóm thiết bị IoT nhỏ'),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 5 | <code>&nbsp;&nbsp;('d0000001-0000-4000-8000-000000000002', 'm2m2', '0901900002', 'Gói M2M Standard 30GB', 30720, 8704, 'SIM chủ cho nhóm giám sát công nghiệp'),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 6 | <code>&nbsp;&nbsp;('d0000001-0000-4000-8000-000000000003', 'm2m3', '0901900003', 'Gói M2M Business 50GB', 51200, 3660, 'SIM chủ cho nhóm doanh nghiệp')</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 7 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 8 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 9 | <code>INSERT INTO groups (id, name, description)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 10 | <code>VALUES</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. |
| 11 | <code>&nbsp;&nbsp;('d0000002-0000-4000-8000-000000000001', 'Thiết bị IoT', 'Các thiết bị cảm biến và theo dõi từ xa'),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 12 | <code>&nbsp;&nbsp;('d0000002-0000-4000-8000-000000000002', 'Khách hàng doanh nghiệp', 'SIM dùng cho máy POS, máy in hóa đơn, kiosk')</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 13 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 14 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 15 | <code>INSERT INTO sims (id, phone_number, imsi, contract_code, product_code, master_sim_code,</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 16 | <code>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;system_status, status, used_mb, created_at, first_used_at, confirmed_at, note)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 17 | <code>VALUES</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. |
| 18 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000001', '0901000001', '452040901000001', 'HDK-2026-0001', 'vina1200', 'm2m1', 'ACTIVE', 1, 0, '2026-01-10', NULL, NULL, NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 19 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000002', '0901000002', '452040901000002', 'HDK-2026-0002', 'vina1200', 'm2m1', 'PENDING', 1, 0, '2026-01-12', NULL, NULL, NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 20 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000003', '0901000003', '452040901000003', 'HDK-2026-0003', 'vina2400', 'm2m2', 'ACTIVE', 2, 512, '2026-01-15', '2026-02-01 08:00:00', NULL, NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 21 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000004', '0901000004', '452040901000004', 'HDK-2026-0004', 'vina2400', 'm2m2', 'ACTIVE', 2, 1100, '2026-01-15', '2026-02-05 09:30:00', NULL, 'Thiết bị giám sát kho hàng'),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 22 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000005', '0901000005', '452040901000005', 'HDK-2026-0005', 'vina2400', 'm2m2', 'ACTIVE', 2, 2200, '2026-01-10', '2026-01-20 10:00:00', NULL, NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 23 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000006', '0901000006', '452040901000006', 'HDK-2025-0001', 'vina1200', 'm2m3', 'ACTIVE', 3, 3200, '2025-02-20', '2025-03-01 08:00:00', '2025-03-02 10:00:00', NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 24 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000007', '0901000007', '452040901000007', 'HDK-2025-0002', 'vina1200', 'm2m3', 'ACTIVE', 3, 460, '2025-03-01', '2025-04-10 07:00:00', '2025-04-11 09:15:00', NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 25 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000008', '0901000008', '452040901000008', 'HDK-2025-0003', 'vina4800', 'm2m3', 'SUSPENDED', 3, 0, '2025-05-15', '2025-06-01 08:00:00', '2025-06-01 14:00:00', 'SIM tạm khóa do chưa thanh toán'),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 26 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000009', '0901000009', '452040901000009', 'HDK-2026-0009', 'vina4800', 'm2m3', 'ACTIVE', 2, 4800, '2025-12-20', '2026-01-05 08:00:00', NULL, NULL),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 27 | <code>&nbsp;&nbsp;('d0000003-0000-4000-8000-000000000010', '0901000010', '452040901000010', 'HDK-2026-0010', 'vina2400', 'm2m1', 'INACTIVE', 1, 0, '2026-02-01', NULL, NULL, NULL)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 28 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 29 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 30 | <code>INSERT INTO sim_groups (account_id, sim_id, group_id)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 31 | <code>SELECT s.account_id, s.id, g.id</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 32 | <code>FROM (VALUES (1,1), (2,1), (3,1), (6,2), (7,2), (8,2), (9,2)) AS v(sim_number, group_number)</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 33 | <code>JOIN sims s ON s.id = ('d0000003-0000-4000-8000-' &#124;&#124; lpad(v.sim_number::text, 12, '0'))::uuid</code> | Ghép hàng với bảng hoặc tập con bên phải theo điều kiện ON. |
| 34 | <code>JOIN groups g ON g.id = ('d0000002-0000-4000-8000-' &#124;&#124; lpad(v.group_number::text, 12, '0'))::uuid</code> | Ghép hàng với bảng hoặc tập con bên phải theo điều kiện ON. |
| 35 | <code>&nbsp;&nbsp;AND g.account_id = s.account_id</code> | Bổ sung điều kiện SQL phải đồng thời đúng. |
| 36 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 37 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 38 | <code>INSERT INTO usage_history (id, account_id, sim_id, month, used_mb)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 39 | <code>SELECT gen_random_uuid(), s.account_id, s.id, v.month, v.used_mb</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 40 | <code>FROM (VALUES</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 41 | <code>&nbsp;&nbsp;(3,'2026-02',200), (3,'2026-03',312),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 42 | <code>&nbsp;&nbsp;(4,'2026-02',400), (4,'2026-03',700),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 43 | <code>&nbsp;&nbsp;(5,'2026-01',850), (5,'2026-02',1100), (5,'2026-03',250),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 44 | <code>&nbsp;&nbsp;(6,'2025-03',512), (6,'2025-04',1024), (6,'2025-05',800), (6,'2025-06',864),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 45 | <code>&nbsp;&nbsp;(7,'2025-04',48), (7,'2025-05',412),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 46 | <code>&nbsp;&nbsp;(9,'2026-01',2000), (9,'2026-02',1800), (9,'2026-03',1000)</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 47 | <code>) AS v(sim_number, month, used_mb)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 48 | <code>JOIN sims s ON s.id = ('d0000003-0000-4000-8000-' &#124;&#124; lpad(v.sim_number::text, 12, '0'))::uuid</code> | Ghép hàng với bảng hoặc tập con bên phải theo điều kiện ON. |
| 49 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 50 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 51 | <code>INSERT INTO alert_configs (id, account_id, label, threshold_mb, product_code, status)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 52 | <code>VALUES</code> | Cung cấp các hàng literal cho INSERT hoặc bảng biểu thức. |
| 53 | <code>&nbsp;&nbsp;('d0000004-0000-4000-8000-000000000001', '0f6462cc-2e64-4f50-931b-4e379023ad14', 'Cảnh báo 1GB', 1024, 'vina2400', 1),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 54 | <code>&nbsp;&nbsp;('d0000004-0000-4000-8000-000000000002', '0f6462cc-2e64-4f50-931b-4e379023ad14', 'Cảnh báo 2GB', 2048, 'vina2400', 1),</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 55 | <code>&nbsp;&nbsp;('d0000004-0000-4000-8000-000000000004', '0f6462cc-2e64-4f50-931b-4e379023ad14', 'Cảnh báo vina4800 3GB (tắt)', 3072, 'vina4800', 2)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 56 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 57 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 58 | <code>INSERT INTO alert_configs (id, account_id, label, threshold_mb, group_id, status)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 59 | <code>SELECT 'd0000004-0000-4000-8000-000000000003', account_id, 'Cảnh báo nhóm doanh nghiệp 4GB', 4096, id, 1</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 60 | <code>FROM groups WHERE id = 'd0000002-0000-4000-8000-000000000002'</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 61 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
| 62 | <code>&nbsp;</code> | Dòng trống giúp tách các nhóm SQL. |
| 63 | <code>INSERT INTO alert_checks (id, account_id, sim_id, alert_id, checked, checked_at, checked_by)</code> | Chèn hàng mới và chọn rõ cột nhận dữ liệu. |
| 64 | <code>SELECT gen_random_uuid(), s.account_id, s.id, a.id, v.checked, v.checked_at::timestamp, v.checked_by</code> | Chiếu cột hoặc giá trị tính toán từ các hàng đã chọn. |
| 65 | <code>FROM (VALUES</code> | Xác định bảng, truy vấn con hoặc dữ liệu VALUES được đọc. |
| 66 | <code>&nbsp;&nbsp;(4,1,true,'2026-03-15 09:00:00','admin'),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 67 | <code>&nbsp;&nbsp;(5,1,false,NULL,NULL),</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 68 | <code>&nbsp;&nbsp;(5,2,false,NULL,NULL)</code> | Một bộ giá trị dữ liệu cố định theo thứ tự cột trong INSERT hoặc VALUES. |
| 69 | <code>) AS v(sim_number, alert_number, checked, checked_at, checked_by)</code> | Tiếp tục danh sách cột, tên bảng, điều kiện hoặc giá trị của statement đang mở. |
| 70 | <code>JOIN sims s ON s.id = ('d0000003-0000-4000-8000-' &#124;&#124; lpad(v.sim_number::text, 12, '0'))::uuid</code> | Ghép hàng với bảng hoặc tập con bên phải theo điều kiện ON. |
| 71 | <code>JOIN alert_configs a ON a.id = ('d0000004-0000-4000-8000-' &#124;&#124; lpad(v.alert_number::text, 12, '0'))::uuid</code> | Ghép hàng với bảng hoặc tập con bên phải theo điều kiện ON. |
| 72 | <code>&nbsp;&nbsp;AND a.account_id = s.account_id</code> | Bổ sung điều kiện SQL phải đồng thời đúng. |
| 73 | <code>ON CONFLICT DO NOTHING;</code> | Định nghĩa hành vi khi unique key trùng để retry không tạo bản ghi lặp. |
