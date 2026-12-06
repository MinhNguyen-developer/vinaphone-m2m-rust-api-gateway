-- Stable fixture IDs make reruns additive. The Rust command allows only _dev and _test databases.
INSERT INTO master_sims (id, code, phone_number, package_name, package_capacity_mb, used_mb, description)
VALUES
  ('d0000001-0000-4000-8000-000000000001', 'm2m1', '0901900001', 'Gói M2M Lite 10GB', 10240, 1536, 'SIM chủ cho nhóm thiết bị IoT nhỏ'),
  ('d0000001-0000-4000-8000-000000000002', 'm2m2', '0901900002', 'Gói M2M Standard 30GB', 30720, 8704, 'SIM chủ cho nhóm giám sát công nghiệp'),
  ('d0000001-0000-4000-8000-000000000003', 'm2m3', '0901900003', 'Gói M2M Business 50GB', 51200, 3660, 'SIM chủ cho nhóm doanh nghiệp')
ON CONFLICT DO NOTHING;

INSERT INTO groups (id, name, description)
VALUES
  ('d0000002-0000-4000-8000-000000000001', 'Thiết bị IoT', 'Các thiết bị cảm biến và theo dõi từ xa'),
  ('d0000002-0000-4000-8000-000000000002', 'Khách hàng doanh nghiệp', 'SIM dùng cho máy POS, máy in hóa đơn, kiosk')
ON CONFLICT DO NOTHING;

INSERT INTO sims (id, phone_number, imsi, contract_code, product_code, master_sim_code,
                  system_status, status, used_mb, created_at, first_used_at, confirmed_at, note)
VALUES
  ('d0000003-0000-4000-8000-000000000001', '0901000001', '452040901000001', 'HDK-2026-0001', 'vina1200', 'm2m1', 'ACTIVE', 1, 0, '2026-01-10', NULL, NULL, NULL),
  ('d0000003-0000-4000-8000-000000000002', '0901000002', '452040901000002', 'HDK-2026-0002', 'vina1200', 'm2m1', 'PENDING', 1, 0, '2026-01-12', NULL, NULL, NULL),
  ('d0000003-0000-4000-8000-000000000003', '0901000003', '452040901000003', 'HDK-2026-0003', 'vina2400', 'm2m2', 'ACTIVE', 2, 512, '2026-01-15', '2026-02-01 08:00:00', NULL, NULL),
  ('d0000003-0000-4000-8000-000000000004', '0901000004', '452040901000004', 'HDK-2026-0004', 'vina2400', 'm2m2', 'ACTIVE', 2, 1100, '2026-01-15', '2026-02-05 09:30:00', NULL, 'Thiết bị giám sát kho hàng'),
  ('d0000003-0000-4000-8000-000000000005', '0901000005', '452040901000005', 'HDK-2026-0005', 'vina2400', 'm2m2', 'ACTIVE', 2, 2200, '2026-01-10', '2026-01-20 10:00:00', NULL, NULL),
  ('d0000003-0000-4000-8000-000000000006', '0901000006', '452040901000006', 'HDK-2025-0001', 'vina1200', 'm2m3', 'ACTIVE', 3, 3200, '2025-02-20', '2025-03-01 08:00:00', '2025-03-02 10:00:00', NULL),
  ('d0000003-0000-4000-8000-000000000007', '0901000007', '452040901000007', 'HDK-2025-0002', 'vina1200', 'm2m3', 'ACTIVE', 3, 460, '2025-03-01', '2025-04-10 07:00:00', '2025-04-11 09:15:00', NULL),
  ('d0000003-0000-4000-8000-000000000008', '0901000008', '452040901000008', 'HDK-2025-0003', 'vina4800', 'm2m3', 'SUSPENDED', 3, 0, '2025-05-15', '2025-06-01 08:00:00', '2025-06-01 14:00:00', 'SIM tạm khóa do chưa thanh toán'),
  ('d0000003-0000-4000-8000-000000000009', '0901000009', '452040901000009', 'HDK-2026-0009', 'vina4800', 'm2m3', 'ACTIVE', 2, 4800, '2025-12-20', '2026-01-05 08:00:00', NULL, NULL),
  ('d0000003-0000-4000-8000-000000000010', '0901000010', '452040901000010', 'HDK-2026-0010', 'vina2400', 'm2m1', 'INACTIVE', 1, 0, '2026-02-01', NULL, NULL, NULL)
ON CONFLICT DO NOTHING;

INSERT INTO sim_groups (account_id, sim_id, group_id)
SELECT s.account_id, s.id, g.id
FROM (VALUES (1,1), (2,1), (3,1), (6,2), (7,2), (8,2), (9,2)) AS v(sim_number, group_number)
JOIN sims s ON s.id = ('d0000003-0000-4000-8000-' || lpad(v.sim_number::text, 12, '0'))::uuid
JOIN groups g ON g.id = ('d0000002-0000-4000-8000-' || lpad(v.group_number::text, 12, '0'))::uuid
  AND g.account_id = s.account_id
ON CONFLICT DO NOTHING;

INSERT INTO usage_history (id, account_id, sim_id, month, used_mb)
SELECT gen_random_uuid(), s.account_id, s.id, v.month, v.used_mb
FROM (VALUES
  (3,'2026-02',200), (3,'2026-03',312),
  (4,'2026-02',400), (4,'2026-03',700),
  (5,'2026-01',850), (5,'2026-02',1100), (5,'2026-03',250),
  (6,'2025-03',512), (6,'2025-04',1024), (6,'2025-05',800), (6,'2025-06',864),
  (7,'2025-04',48), (7,'2025-05',412),
  (9,'2026-01',2000), (9,'2026-02',1800), (9,'2026-03',1000)
) AS v(sim_number, month, used_mb)
JOIN sims s ON s.id = ('d0000003-0000-4000-8000-' || lpad(v.sim_number::text, 12, '0'))::uuid
ON CONFLICT DO NOTHING;

INSERT INTO alert_configs (id, account_id, label, threshold_mb, product_code, status)
VALUES
  ('d0000004-0000-4000-8000-000000000001', '0f6462cc-2e64-4f50-931b-4e379023ad14', 'Cảnh báo 1GB', 1024, 'vina2400', 1),
  ('d0000004-0000-4000-8000-000000000002', '0f6462cc-2e64-4f50-931b-4e379023ad14', 'Cảnh báo 2GB', 2048, 'vina2400', 1),
  ('d0000004-0000-4000-8000-000000000004', '0f6462cc-2e64-4f50-931b-4e379023ad14', 'Cảnh báo vina4800 3GB (tắt)', 3072, 'vina4800', 2)
ON CONFLICT DO NOTHING;

INSERT INTO alert_configs (id, account_id, label, threshold_mb, group_id, status)
SELECT 'd0000004-0000-4000-8000-000000000003', account_id, 'Cảnh báo nhóm doanh nghiệp 4GB', 4096, id, 1
FROM groups WHERE id = 'd0000002-0000-4000-8000-000000000002'
ON CONFLICT DO NOTHING;

INSERT INTO alert_checks (id, account_id, sim_id, alert_id, checked, checked_at, checked_by)
SELECT gen_random_uuid(), s.account_id, s.id, a.id, v.checked, v.checked_at::timestamp, v.checked_by
FROM (VALUES
  (4,1,true,'2026-03-15 09:00:00','admin'),
  (5,1,false,NULL,NULL),
  (5,2,false,NULL,NULL)
) AS v(sim_number, alert_number, checked, checked_at, checked_by)
JOIN sims s ON s.id = ('d0000003-0000-4000-8000-' || lpad(v.sim_number::text, 12, '0'))::uuid
JOIN alert_configs a ON a.id = ('d0000004-0000-4000-8000-' || lpad(v.alert_number::text, 12, '0'))::uuid
  AND a.account_id = s.account_id
ON CONFLICT DO NOTHING;
