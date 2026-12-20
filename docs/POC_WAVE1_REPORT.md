# karsabase — PoC Wave 1 Execution Report

**Tanggal Uji:** 2026-12-20  
**Cakupan Wave 1:** **P1 Developer/Engineer**, **P2 Project Manager**, **P3 HR / People Ops**  
**Sandbox Kit:**
- Seeder: [`src-tauri/examples/poc_wave1_seed.rs`](../src-tauri/examples/poc_wave1_seed.rs)
- Verifier (real MCP JSON-RPC 2.0 + Git + SQLite audit): [`scripts/poc_wave1_verify.mjs`](../scripts/poc_wave1_verify.mjs)
- Live sandbox lokal (gitignored): `.poc-sandbox/data/karsabase.db` & `.poc-sandbox/eng-core-repo/`

---

## 1. Ringkasan Eksekutif

Pengujian otomatis lintas **MCP stdio (`karsabase-cli mcp`)**, **Linked Folder + Git**, **Visual Board**, **Optimistic Concurrency**, **Scoped API Key**, dan **Audit Log** menghasilkan kesimpulan yang sangat jelas:

1. **P1 (Developer / Engineer) → Core Fit (Ready Now)**
   Alur kerja inti teknis sudah sangat solid: Linked Folder Space + Git diff bersih (`.kboard.json` tanpa noise `viewport`, YAML frontmatter dipertahankan verbatim), FTS5 akurat, MCP create/update/board berjalan mulus, dan `expected_hash` sukses menolak overwrite editan manusia.
2. **P2 (Project Manager) & P3 (HR / People Ops) → Conditional Fit (High Potential)**
   Fondasi UI/DB (custom `ObjectType`, `PropertyDef`, Kanban/Table/Gallery views, backlinks) serta isolasi keamanan HR (scoped API key + read-only `403` + audit log bersih tanpa kebocoran token) **sudah bekerja sangat baik**. Namun **keduanya terkena 1 BLOCKER dan 1 FRICTION yang sama pada lapisan Agent/MCP**.

---

## 2. Empat Temuan Nyata Wave 1 (Terverifikasi Empiris)

### `POC-001` [BLOCKER — P0] Agent Tidak Bisa Membuat Object Bertipe Khusus atau Mengubah Properti Terstruktur
- **Terdampak:** P2 (PM), P3 (HR) — dan hampir pasti P4 (Finance) di Wave 2.
- **Bukti:**
  - `create_document` di MCP hanya menerima `["folder_path", "markdown", "space_id", "title"]` sehingga selalu membuat `Page` biasa, bukan `Task`, `Risk`, atau `Candidate`.
  - `update_document` hanya menerima `["expected_hash", "folder_path", "markdown", "object_id", "title"]` sehingga agent tidak bisa mengubah `Status` (`In Progress → Done`), `Priority`, `Due Date`, atau `Stage` kandidat.
- **Dampak Bisnis:** Memenuhi **Aturan 2+ Persona** di Blueprint → layak menjadi prioritas **P0** sebelum Wave 2.
- **Rekomendasi Perbaikan:**
  - Tambah parameter opsional `type_key` dan `properties` (map key→value) pada `create_document` / `update_document` (atau tool khusus `set_object_properties` + `get_space_schema`), sekaligus sinkronkan ke Local HTTP API & CLI.

### `POC-002` [FRICTION — P0] Agent Membaca `property_values` Sebagai UUID Mentah Tanpa Nama Field
- **Terdampak:** P2 (PM), P3 (HR).
- **Bukti:**
  - Saat agent memanggil `get_document` pada Task `"Setup CI"` atau Candidate `"Dian Pratama"`, payload mengembalikan `property_values` berisi `{ object_id, property_id: "<uuid>", value_json }`.
  - Tidak ada map properti bernama (`{ "status": "In Progress", "score": 92 }`) dan tidak ada tool MCP `list_properties` / `get_space_schema` untuk menerjemahkan UUID tersebut.
- **Dampak Bisnis:** Bahkan pada alur **read-only** (merangkum progres sprint atau menyusun shortlist kandidat berdasarkan skor/stage), AI agent tidak dapat membaca metadata terstruktur dengan akurat.
- **Rekomendasi Perbaikan:**
  - Perkaya respons `get_document` (dan `GET /v1/objects/{id}`) dengan field `properties` berbentuk key-value yang ramah dibaca agent (mis. `{ "status": "In Progress", "priority": "High" }`) di samping `property_values` existing agar backward-compatible.
  - Tambah tool MCP `get_space_schema` (mengembalikan `object_types` beserta `property_defs` dan pilihan opsi `select`/`multi_select`).

### `POC-003` [FRICTION — P1] Auto-Layout `mutate_board` Menumpuk Kartu di `(100, 100)` Bila `x, y` Dikosongkan
- **Terdampak:** P1 (Dev/Eng), P2 (PM), P3 (HR).
- **Bukti:**
  - Saat agent memanggil `mutate_board` dengan 3 operasi `add_card` tanpa koordinat `x`/`y`, ketiganya ditempatkan di `[["auto1",100,100],["auto2",100,100],["auto3",100,100]]` (3/3 overlap total).
  - Sebaliknya, ketika agent memberi koordinat eksplisit, 5 card + 3 group + 2 ref + 4 edge tersusun rapi dengan 0 overlap.
- **Rekomendasi Perbaikan:**
  - Di `src-tauri/src/board_ops.rs`, saat `x` atau `y` bernilai `None`, hitung posisi otomatis berdasarkan bounding-box elemen yang sudah ada (mis. grid/cascade offset `+280px` horizontal atau baris baru tiap 3–4 kartu) agar output AI agent langsung enak dilihat di canvas tanpa harus menghitung piksel manual.

### `POC-004` [FRICTION — P2] `delete_object` pada Linked Folder di Proses Ter-Sandbox Mengembalikan `internal server error` Generik
- **Terdampak:** P1 (Dev/Eng) ketika MCP/CLI dijalankan di dalam subprocess agent yang ter-sandbox di Windows.
- **Bukti:**
  - `trash::delete` gagal memanggil Windows Shell Recycle Bin (`0x80270021: access denied to the source`), lalu `agent_ops` membungkusnya sebagai `internal server error` tanpa hint.
- **Catatan Penting:** Perlu diverifikasi manual di desktop app (non-sandbox) untuk memastikan Recycle Bin normal bekerja 100%, sekaligus mempertimbangkan error code/hint yang lebih informatif saat Recycle Bin tidak tersedia di lingkungan headless/sandbox.

---

## 3. Hal yang Sudah Terbukti Sangat Kuat (`PASS`)

- **Linked Folder + Git Workflow (`P1`)**: File `.md` tercipta rapi, YAML frontmatter utuh verbatim saat diedit agent, `.kboard.json` kanonikal bebas noise `viewport`, dan `git status` bersih.
- **Optimistic Concurrency (`A1.3`)**: `update_document` dengan stale `expected_hash` ditolak tegas (`hash_conflict`), menjaga editan manusia tetap aman.
- **Full-Text Search FTS5 (`F-05`)**: Pencarian `"storage"` (P1) dan `"system design"` (P3: 3/3 kandidat Backend) cepat dan tepat.
- **Backlinks (`F-04`)**: `@mention` di `Meeting Note` otomatis muncul pada `backlinks` milik Task `"Setup CI"`.
- **Keamanan Multi-Space & Governance (`A3.2`, `A-10`)**:
  - API key HR hanya melihat space `People & HR` dan **ditolak** saat mencoba akses space Eng/PM.
  - API key read-only HR mengizinkan baca tetapi **memblokir** `create_document` & `delete_object`.
  - `audit_log` merekam seluruh 19 aktivitas (`ok`, `denied`, `error`) dengan **0 kebocoran token `krt_`**.

---

## 4. Checklist Verifikasi Manual di Desktop UI (3–5 Menit)

Sandbox Wave 1 sudah hidup dan terisi penuh (termasuk hasil kerja Agent!). Jalankan perintah berikut di PowerShell dari root repo untuk membuka aplikasi desktop langsung ke sandbox Wave 1:

```powershell
$env:KARSABASE_DATA_DIR = "$PWD\.poc-sandbox\data"
npm run tauri dev
```

Setelah aplikasi terbuka, cek 5 hal berikut secara visual:
1. **Space `Eng - Core Repo` (P1)**:
   - Buka `adr/ADR-001 Local-First Storage` → pastikan tabel & diagram **Mermaid** ter-render rapi dan teks *Addendum* dari Agent muncul.
   - Buka `adr/ADR-002 Backup Strategy` (dibuat oleh Agent).
   - Buka Board `System Architecture` → cek 3 grup (`Client Layer`, `Backend & Storage`, `Backup Pipeline`), panah konektor, dan `Object Ref` ke `ADR-001` & `ADR-002`.
   - Coba hapus `Auto Layout Probe` dari UI (non-sandbox) → pastikan masuk ke Windows Recycle Bin.
2. **Space `Product Delivery` (P2)**:
   - Buka view **Tasks - Sprint Board (Kanban)** → drag `Setup CI` dari `In Progress` ke `Done`, lalu cek **Tasks - Master Tracker (Table)**.
   - Buka `Setup CI` → cek panel **Backlinks** (harus muncul link dari `Sprint 1 Kickoff Meeting`).
   - Buka `reports/Weekly Executive Summary - Week 1` dan Board `Q3 Roadmap & Dependencies` (cek grup `Active Blockers` dari Agent).
3. **Space `People & HR` (P3)**:
   - Buka **Recruitment Pipeline (Kanban)**, **Candidate Directory (Table)**, dan **Candidate Cards (Gallery)**.
   - Buka `shortlists/Shortlist Comparison - Backend` (dibuat oleh Agent).
4. **Settings → Audit Log**:
   - Pastikan log aksi Agent (`doc.create`, `doc.update`, `board.mutate`, dan aksi `denied`) tampil jelas di UI dan coba tombol ekspor CSV/JSON.

---

## 5. Status Perbaikan & Hasil Re-Test Wave 1 (2026-12-20)

Perbaikan **`POC-001`**, **`POC-002`**, dan **`POC-003`** telah diimplementasikan dan diverifikasi end-to-end di seluruh surface (`agent_ops.rs`, `mcp.rs`, `local_api/`, `karsabase-cli`, dan `board_ops.rs`):

- **`POC-001` [FIXED]** — `create_document` & `update_document` kini mendukung `type_key` dan `properties` opsional (validasi *all-or-nothing* sebelum menulis, dukung `null` untuk menghapus nilai, cegah konversi silang `board ↔ document`, serta mengembalikan `type_key` + `properties` pada respons).
- **`POC-002` [FIXED]** — Ditambahkan `get_space_schema` (`MCP` + `GET /v1/spaces/{space_id}/schema` + `karsabase-cli space schema`) serta map `properties` (`key → value` siap baca) di `get_document` dengan tetap mempertahankan `property_values` mentah.
- **`POC-003` [FIXED]** — `board_ops.rs` kini memiliki auto-layout grid 3 kolom (`resolve_auto_position`) untuk `add_card` dan `add_ref` saat `x` atau `y` dikosongkan.

### Hasil Verifikasi Setelah Perbaikan
- **`cargo fmt --check`** & **`cargo clippy --all-targets -- -D warnings`**: **PASS**
- **`cargo test --manifest-path src-tauri/Cargo.toml`**: **58 passed, 0 failed** (termasuk test baru untuk auto-layout, schema/typed create/property validation/orphan guard, dan alur MCP end-to-end).
- **Re-test MCP live (`.poc-sandbox-retest`)**:
  - `A-01 (P1)`: **PASS** — 11 tools termasuk `get_space_schema`.
  - `A1.2-AUTOLAYOUT (P1)`: **PASS** — 3 kartu tanpa `x/y` ditempatkan di `(100,100)`, `(380,100)`, `(660,100)` (**0 overlap**).
  - `A2.1-READ-PROPS (P2)`: **PASS** — `get_space_schema` + `Task 'Setup CI'` menampilkan map `properties` lengkap.
  - `A2.3 (P2)`: **PASS** — membuat `Task` bertipe khusus (`type_key: "task"`, `priority: "High"`), menolak opsi `select` tidak valid (`InvalidStatus`), dan memindahkan `Setup CI` ke `'Done'`.
  - `A3.1-CANDIDATE-READ (P3)`: **PASS** — `Candidate` mengembalikan `role`, `stage`, `score`, `interview_date`, `portfolio_url`, `hired`.
  - `A-10-AUDIT (ALL)`: **PASS** — 22 entri audit (`ok:17`, `error:3`, `denied:2`), 0 kebocoran token `krt_`.
  - `A-10-DELETE (P1)`: masih `POC-004` (P2 backlog: error Recycle Bin Windows `0x80270021` di dalam subprocess sandbox).

Dengan hasil ini, **P1 (Dev/Eng), P2 (PM), dan P3 (HR)** semuanya telah naik ke **Core Fit (Ready Now)** pada layer backend/agent (tinggal verifikasi manual tampilan UI & lanjut **Wave 2: P4 Finance & P5 Tech Lead**).
