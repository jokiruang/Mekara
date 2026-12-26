-- Data contoh untuk database berakhiran _demo. Jalankan sekali setelah migrasi.
\set ON_ERROR_STOP on
SELECT current_database() LIKE '%\_demo' AS is_demo \gset
\if :is_demo
\else
  \echo 'Batal: nama database harus berakhiran _demo'
  \quit
\endif
BEGIN;
INSERT INTO users (name, email, role, status, provider_id, school, domicile, referral_source, onboarded_at, created_at, updated_at)
SELECT v.name, v.email, v.role, 'active', 'demo-' || v.email, 'SMAN 1 Contoh', 'Malang', 'instagram', now(), now(), now()
FROM (VALUES ('Raka Contoh','student@demo.test','user'), ('Admin Contoh','admin@demo.test','admin'),
             ('Superadmin Contoh','superadmin@demo.test','SuperAdmin')) v(name,email,role);
INSERT INTO users (name, email, role, status, provider_id, school, domicile, referral_source, onboarded_at, created_at, updated_at)
SELECT 'Siswa ' || n, n || '@demo.test', 'user', 'active', 'demo-' || n, 'SMAN ' || (n % 9 + 1), 'Surabaya',
       (ARRAY['instagram','tiktok','whatsapp','teman'])[n % 4 + 1], now() - (n % 60) * interval '1 day', now() - (n % 60) * interval '1 day', now()
FROM generate_series(1, 500) n;

DO $$
DECLARE
  item RECORD; subtest TEXT; content BIGINT; version BIGINT; section BIGINT; question BIGINT; pos INT; n INT; total INT;
  seven TEXT[] := ARRAY['pu','ppu','pbm','pk','lip','lbe','pm'];
BEGIN
  FOR item IN SELECT * FROM (VALUES
      ('LAT-001','Latihan Lengkap 1','latihan',seven,20), ('LAT-002','Latihan Lengkap 2','latihan',seven,20),
      ('SIM-001','Simulasi SNBT 1','simulasi',seven,20), ('SIM-002','Simulasi SNBT 2','simulasi',seven,20),
      ('SUB-001','Penalaran Umum 1','subtes',ARRAY['pu'],20), ('SUB-002','Penalaran Matematika 1','subtes',ARRAY['pm'],20),
      ('SUB-003','Literasi Bahasa Inggris 1','subtes',ARRAY['lbe'],20)) v(code,title,category,subtests,questions)
  LOOP
    INSERT INTO contents (code,title,kind,mode,status) VALUES (item.code,item.title,
      CASE item.category WHEN 'subtes' THEN 'subtest' ELSE 'tryout' END, NULLIF(item.category,'subtes'),'ready') RETURNING id INTO content;
    INSERT INTO content_versions (content_id,version_no,transition_seconds,frozen_at) VALUES (content,1,10,now()) RETURNING id INTO version;
    UPDATE contents SET current_version_id = version WHERE id = content;
    pos := 0;
    FOREACH subtest IN ARRAY item.subtests LOOP
      INSERT INTO content_sections (version_id,subtest_type,position,duration_minutes,question_target)
      VALUES (version,subtest,pos,30,item.questions) RETURNING id INTO section;
      FOR n IN 0 .. item.questions - 1 LOOP
        INSERT INTO questions (section_id,position,kind,stimulus,body,explanation,quick_trick,numeric_answer,topic,domain)
        VALUES (section,n,(ARRAY['pg','majemuk','benar_salah','isian_angka'])[n % 4 + 1],
          CASE WHEN n % 4 = 0 THEN E'| Bulan | Penjualan |\n| Januari | 120 |\n| Februari | 150 |' ELSE '' END,
          CASE n % 4 WHEN 0 THEN 'Berapa persen kenaikan penjualan dari Januari ke Februari?'
                     WHEN 1 THEN 'Pilih semua pernyataan yang setara dengan $x^2 - 4 = 0$.'
                     WHEN 2 THEN 'Tentukan benar atau salah setiap pernyataan tentang fungsi $f(x) = \frac{1}{2}x + 3$.'
                     ELSE 'Hitung nilai $\frac{5}{2}$ dalam bentuk desimal.' END,
          'Hitung selisihnya, lalu bagi dengan nilai awal: $\frac{30}{120} = 25\%$.',
          CASE WHEN n % 2 = 0 THEN 'Coret opsi yang jauh dari perkiraan kasar.' END,
          CASE WHEN n % 4 = 3 THEN 2.5 END, 'Contoh',
          CASE WHEN subtest = 'lip' THEN (ARRAY['saintek','soshum'])[n % 2 + 1] END) RETURNING id INTO question;
        IF n % 4 = 0 THEN
          INSERT INTO question_options (question_id,label,body,is_correct) VALUES
            (question,'A','15%',false),(question,'B','25%',true),(question,'C','30%',false),(question,'D','35%',false),(question,'E','40%',false);
        ELSIF n % 4 = 1 THEN
          INSERT INTO question_options (question_id,label,body,is_correct) VALUES
            (question,'A','$x = 2$ atau $x = -2$',true),(question,'B','$x = 4$',false),(question,'C','$(x-2)(x+2) = 0$',true),(question,'D','$x = 0$',false);
        ELSIF n % 4 = 2 THEN
          INSERT INTO question_statements (question_id,position,body,correct_value) VALUES
            (question,0,'$f(0) = 3$',true),(question,1,'$f(2) = 5$',false),(question,2,'$f(4) = 5$',true);
        END IF;
      END LOOP;
      pos := pos + 1;
    END LOOP;
  END LOOP;
END $$;

INSERT INTO products (code,name,kind,series,price_idr,summary,description,status,created_by)
SELECT v.code,v.name,v.kind,v.series,v.price,v.summary,v.summary,'published',(SELECT id FROM users WHERE role='SuperAdmin')
FROM (VALUES
 ('PRD-1','First Step','single','discovery',0,'Coba satu latihan lengkap tanpa biaya.'),
 ('PRD-2','Practice 1','single','practice',7000,'Satu latihan lengkap dengan pembahasan.'),
 ('PRD-3','Simulation Pack','bundle','simulation',19000,'Dua simulasi dengan urutan acak seperti ujian.'),
 ('PRD-4','Focus Penalaran','bundle','focus',8000,'Dua subtes penalaran untuk latihan terarah.'),
 ('PRD-5','Focus English','single','focus',3000,'Satu subtes literasi bahasa Inggris.')) v(code,name,kind,series,price,summary);
INSERT INTO product_items (product_id,content_id,position)
SELECT p.id,c.id,v.pos FROM (VALUES ('PRD-1','LAT-001',0),('PRD-2','LAT-002',0),('PRD-3','SIM-001',0),('PRD-3','SIM-002',1),
 ('PRD-4','SUB-001',0),('PRD-4','SUB-002',1),('PRD-5','SUB-003',0)) v(product,content,pos)
JOIN products p ON p.code=v.product JOIN contents c ON c.code=v.content;

-- Siswa contoh punya semua konten, siswa bernomor punya satu subtes untuk load test.
INSERT INTO entitlements (user_id,content_id,source_type,product_id,reason)
SELECT u.id,c.id,'manual',i.product_id,'data contoh' FROM users u, contents c JOIN product_items i ON i.content_id=c.id
WHERE u.email='student@demo.test' AND c.code <> 'SUB-003';
INSERT INTO entitlements (user_id,content_id,source_type,reason)
SELECT u.id,c.id,'manual','data contoh' FROM users u, contents c WHERE u.provider_id ~ '^demo-[0-9]+$' AND c.code IN ('SUB-001','SIM-001');

INSERT INTO orders (invoice,user_id,product_id,product_name,product_kind,amount_idr,content_ids,idempotency_key,status,access_status,created_at,expires_at,paid_at)
SELECT 'TRX-DEMO-' || lpad(n::text,3,'0'), u.id, p.id, p.name, p.kind, p.price_idr, '[]', 'demo-' || n,
  (ARRAY['paid','paid','paid','expired'])[n % 4 + 1], CASE WHEN n % 4 = 3 THEN 'none' ELSE 'granted' END,
  now() - n * interval '12 hours', now() - n * interval '12 hours' + interval '15 minutes',
  CASE WHEN n % 4 <> 3 THEN now() - n * interval '12 hours' + interval '2 minutes' END
FROM generate_series(1,40) n JOIN users u ON u.email = (CASE WHEN n <= 3 THEN 'student' ELSE n::text END) || '@demo.test'
JOIN products p ON p.code = 'PRD-' || (n % 4 + 2);
INSERT INTO payments (order_id,provider_reference,provider_status)
SELECT id, 'demo-' || id, CASE status WHEN 'paid' THEN 'settlement' ELSE 'expire' END FROM orders;
COMMIT;
