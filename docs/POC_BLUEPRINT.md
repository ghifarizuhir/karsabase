# karsabase — Proof of Concept (PoC) Blueprint & Test Matrix

Dokumen ini menjadi panduan terstruktur untuk memvalidasi kesiapan MVP **karsabase** di berbagai peran pengguna (**Developer/Engineer, Project Management, HR, Finance, dan Tech Lead**).

Fokus PoC bukan sekadar mengecek "apakah fitur tidak crash", melainkan membuktikan 4 hal:
1. **Flow Fit** — apakah alur kerja harian tiap persona terasa alami dari awal sampai selesai.
2. **Feature Sufficiency** — apakah kapabilitas MVP saat ini cukup, atau ada *blocker* nyata yang menghambat adopsi.
3. **Agent Reliability & Safety** — apakah AI Agent (via MCP / Local HTTP API / CLI) bekerja sesuai harapan, aman secara *scope*, tidak merusak editan manusia, dan teraudit.
4. **Target Audience Clarity** — persona mana yang merupakan **Core Fit** sekarang, mana yang **Conditional Fit** (butuh 1–2 fitur spesifik), dan mana yang sebaiknya **Out of Scope** untuk fase awal.

---

## 1. Baseline Kapabilitas MVP Saat Ini

Agar evaluasi objektif, berikut batas kemampuan yang sudah tersedia di MVP saat ini:

- **Spaces**: `db` (SQLite internal) dan `folder` (*Linked Folder Space* berbasis `.md` + `.kboard.json` kanonikal, *two-way sync* via file watcher, frontmatter dipertahankan utuh, hapus file masuk Recycle Bin).
- **Object & Schema**: Custom `ObjectType` (default: `Page`, `Note`, `Task`, `Bookmark`, `Board`) dan `PropertyDef` dengan tipe `text`, `number`, `checkbox`, `select`, `multi_select`, `date`, `url`, `relation`.
- **Views**: `table`, `kanban`, `list`, `gallery` (mendukung filter, sort, group-by, visible properties).
- **Editor & Knowledge Graph**: Block editor (`paragraph`, `heading_1..3`, `todo`, `bullet_list`, `numbered_list`, `quote`, `code` termasuk Mermaid, `divider`, `table`), `@mention` / `object_links` (backlinks), dan pencarian teks penuh (FTS5).
- **Visual Board**: Infinite canvas dengan elemen `card`, `group`, `object_ref`, `edge/arrow`, dan *freehand stroke*.
- **Agent Surface**:
  - MCP stdio (`karsabase-cli mcp`) & auto-connect (Antigravity, OpenCode, Claude Desktop, Claude Code, Cursor, dll.).
  - Local HTTP API (`http://127.0.0.1:31019`) + pairing + scoped API key (`read` / `read_write`, `allowed_space_ids`).
  - CLI (`karsabase-cli status|space|doc|board|key|mcp`).
  - Tools agent saat ini: `list_spaces`, `list_objects`, `search_objects`, `get_document`, `create_document`, `create_board`, `update_document` (dengan `expected_hash`), `delete_object`, `inspect_board`, `mutate_board` (`add_card`, `add_group`, `add_ref`, `connect`, `update_el`, `remove_el`).
  - Audit trail (`audit_log`) dengan ekspor JSON/CSV.

> **Catatan Hipotesis Awal:** Agent saat ini berfokus pada **Document (Markdown)** dan **Board**, belum memiliki tool langsung untuk membuat object bertipe khusus (`type_key`) atau memutasi `property_values` (mis. mengubah `Status`, `Due Date`, `Nominal`, `Stage`). PoC ini secara sengaja akan mengukur seberapa besar dampak keterbatasan ini pada tiap persona.

---

## 2. Kriteria Penilaian & Keputusan

Setiap langkah di Test Matrix dinilai menggunakan skala berikut:

| Status | Arti | Tindak Lanjut |
| :--- | :--- | :--- |
| **PASS** | Alur selesai mulus tanpa workaround aneh; hasil UI & Agent sesuai ekspektasi. | Pertahankan. |
| **FRICTION** | Bisa diselesaikan, tetapi terlalu banyak klik, membingungkan bagi persona tersebut, atau butuh workaround manual. | Catat untuk perbaikan UX/template. |
| **BLOCKER** | Pekerjaan inti persona tidak bisa diselesaikan secara realistis di dunia nyata. | Wajib diputuskan: bangun fitur atau keluarkan persona dari target MVP. |

### Verdict Akhir per Persona
- **Core Fit (Ready Now)**: 0 `BLOCKER`, mayoritas `PASS`, agent memberi nilai tambah nyata.
- **Conditional Fit (High Potential)**: 1–2 `BLOCKER` yang jelas dan berbiaya wajar (mis. agent property mutation atau starter template).
- **Out of Scope (For Now)**: Membutuhkan paradigma produk berbeda (mis. engine spreadsheet/akuntansi penuh atau multi-user realtime collaboration).

---

## 3. Setup Lingkungan PoC (Sandbox)

Gunakan direktori data terpisah agar eksperimen tidak mencemari workspace utama.

### 3.1 Isolasi Database & Linked Folder
```powershell
# 1. Buat direktori sandbox terpisah
New-Item -ItemType Directory -Force -Path "$env:USERPROFILE\karsabase-poc\data"
New-Item -ItemType Directory -Force -Path "$env:USERPROFILE\karsabase-poc\repo-dev-space"

# 2. Jalankan app / CLI dengan KARSABASE_DATA_DIR khusus PoC
$env:KARSABASE_DATA_DIR = "$env:USERPROFILE\karsabase-poc\data"
```

### 3.2 Struktur Space & Keamanan API Key
Buat Space terpisah per klaster persona agar dapat menguji **isolasi izin Agent**:

| Space | `source_kind` | Persona | Scoped API Key untuk Uji Agent |
| :--- | :--- | :--- | :--- |
| `Eng - Core Repo` | `folder` (init `git init`) | P1 Developer / Engineer | `poc-eng-rw` (`read_write`, hanya space ini) |
| `Product Delivery` | `db` | P2 Project Manager | `poc-pm-rw` (`read_write`, hanya space ini) |
| `People & HR` | `db` | P3 HR / People Ops | `poc-hr-rw` (`read_write`, hanya space ini) + `poc-hr-ro` (`read` saja) |
| `Finance Ops` | `db` | P4 Finance | `poc-fin-rw` (`read_write`, hanya space ini) |
| `Engineering Org` | `db` / lintas-space | P5 Tech Lead / EM | `poc-lead-rw` (`read_write`, `Eng - Core Repo` + `Product Delivery`) |

### 3.3 Pre-flight Check Sebelum Mulai
1. Pastikan `karsabase-cli` ter-build (`cargo build --manifest-path src-tauri/Cargo.toml --bin karsabase-cli`).
2. Aktifkan **Local API** di *Settings → Local API* (jika menguji HTTP API) atau sambungkan client MCP (mis. Claude Code / Cursor / Antigravity).
3. Verifikasi akses awal:
   ```powershell
   karsabase-cli --api-key "<KEY>" status --json
   ```
4. Pastikan **Audit Log** mencatat aktivitas di *Settings*.

---

## 4. Gelombang Eksekusi (Execution Waves)

- **Wave 1 (Wajib Duluan — Kontras Terbesar)**: **P1 (Developer/Engineer)**, **P2 (Project Management)**, dan **P3 (HR)**. Tiga persona ini sudah cukup untuk menguji ujung spektrum paling teknis, paling koordinatif, dan paling sensitif/non-teknis.
- **Wave 2 (Stress Test & Cross-Role)**: **P4 (Finance)** dan **P5 (Tech Lead / EM)** setelah evaluasi singkat Wave 1.

---

## 5. Skenario Uji End-to-End per Persona

---

### P1 — Developer / Software Engineer (Wave 1)

**Konteks:** Mengelola dokumentasi arsitektur, ADR (*Architecture Decision Record*), runbook insiden, dan diagram sistem di dalam repository Git, sambil berkolaborasi dengan AI coding agent.

#### A. Setup Workspace
- **Space**: `Eng - Core Repo` (`source_kind: folder`, diinisialisasi dengan `git init`).
- **Struktur Folder**: `adr/`, `rfc/`, `runbooks/`, `architecture/`.
- **Object Types**: Gunakan default `Page`, `Note`, `Board` + opsional custom type `ADR` (properti: `status` [`Proposed`, `Accepted`, `Superseded`], `owner` `text`, `date` `date`, `component` `multi_select`).
- **Board**: `System Architecture.kboard.json`.

#### B. Human Workflow (Uji UI & Sync)
1. **H1.1**: Buat dokumen `adr/ADR-001 Local-First Storage.md` di UI dengan heading, code block, tabel, dan blok Mermaid (`flowchart LR`).
2. **H1.2**: Tambah YAML frontmatter secara manual lewat editor teks eksternal (mis. VS Code) lalu simpan → verifikasi perubahan muncul di karsabase via file watcher dan edit ulang dari UI **tidak menghapus frontmatter**.
3. **H1.3**: Buat `runbooks/DB Recovery.md` dan hubungkan ke `ADR-001` dengan `@mention` → cek panel **Backlinks** di `ADR-001`.
4. **H1.4**: Buat Board `System Architecture` → tambahkan 2 Group (`Client`, `Backend`), 3 Card, 1 Object Ref ke `ADR-001`, dan panah konektor. Cek `git diff` pada file `.kboard.json` (harus rapi, tanpa noise koordinat viewport).

#### C. Agent Workflow (Uji MCP / CLI)
- **Prompt A1.1 (Discovery & ADR Drafting)**:
  > *"Cari semua dokumen di space `Eng - Core Repo` tentang storage atau recovery. Berdasarkan konteks yang ada, buat dokumen baru `ADR-002 Backup Strategy` di folder `adr` berisi konteks, opsi, trade-off dalam tabel Markdown, dan diagram Mermaid alur backup."*
  - **Ekspektasi**: Agent memanggil `list_spaces` → `search_objects` / `get_document` → `create_document`. File `.md` tercipta di disk dan langsung muncul di UI.
- **Prompt A1.2 (Visual Architecture Mapping)**:
  > *"Inspeksi board `System Architecture`, lalu tambahkan grup `Backup Pipeline`, 2 kartu (`Snapshot Worker`, `Encrypted Archive`), referensi objek ke `ADR-002`, dan hubungkan dari `Backend` ke `Snapshot Worker` lalu ke `Encrypted Archive`."*
  - **Ekspektasi**: Agent memanggil `inspect_board` → `mutate_board`. Layout terbaca rapi di UI dan file `.kboard.json` ter-mirror bersih untuk Git.
- **Prompt A1.3 (Concurrency Safety)**:
  > User mengedit `ADR-002` di UI tanpa memberi tahu agent; agent mencoba `update_document` memakai `expected_hash` lama.
  - **Ekspektasi**: Sistem menolak dengan konflik (`409` / conflict error), mencegah overwrite editan manusia.

#### D. Hipotesis Gap untuk Diamati
- Apakah auto-layout koordinat `x, y` saat agent memanggil `mutate_board` sering menumpuk (*overlapping*) kartu di canvas?
- Apakah properti terstruktur pada `Linked Folder Space` tersinkronisasi dengan YAML frontmatter atau terpisah di SQLite saja?

---

### P2 — Project Manager (Wave 1)

**Konteks:** Mengelola sprint/proyek lintas tim: merangkum meeting notes, memecah deliverable menjadi Task, memantau status di Kanban & Table View, serta memetakan roadmap & dependency risiko di Board.

#### A. Setup Workspace
- **Space**: `Product Delivery` (`source_kind: db`).
- **Object Types & Properties**:
  - `Task` (default + tambah property `owner` `text`, `sprint` `select` [`Sprint 1`, `Sprint 2`, `Backlog`], `epic` `relation`).
  - `Meeting Note` (properti: `meeting_date` `date`, `attendees` `multi_select`, `project` `select`).
  - `Risk` (properti: `severity` `select` [`Low`, `Medium`, `Critical`], `mitigation_status` `select` [`Open`, `Mitigated`]).
- **Views**:
  - `Tasks — Sprint Board` (`kanban`, group by `status`).
  - `Tasks — Master Tracker` (`table`, filter `sprint = Sprint 1`, sort by `due_date`).
  - `Risks — Register` (`table`, sort by `severity`).
- **Board**: `Q3 Roadmap & Dependencies`.

#### B. Human Workflow
1. **H2.1**: Buat 6 `Task` dengan kombinasi `status`, `priority`, `due_date`, dan `sprint`.
2. **H2.2**: Pindahkan kartu antar kolom di **Kanban View** → cek apakah nilai `status` ikut berubah konsisten di **Table View** dan halaman detail Task.
3. **H2.3**: Buat 3 `Meeting Note` berisi catatan diskusi, keputusan, dan blocker, lalu `@mention` beberapa `Task` terkait.
4. **H2.4**: Susun milestone Q3 di Board `Q3 Roadmap & Dependencies` menggunakan `Group` per bulan dan `Object Ref` ke Task kritikal.

#### C. Agent Workflow
- **Prompt A2.1 (Weekly Status Synthesis)**:
  > *"Baca seluruh meeting notes dan task di space `Product Delivery`. Buat dokumen `Weekly Executive Summary - Week 1` di folder `reports` yang merangkum progres, 3 risiko terbesar, dan daftar action item per PIC."*
  - **Ekspektasi**: Agent memanggil `list_objects` + `get_document` → `create_document`.
- **Prompt A2.2 (Action Item to Board Visualization)**:
  > *"Tambahkan risiko dan dependency dari `Weekly Executive Summary - Week 1` ke board `Q3 Roadmap & Dependencies` dalam grup `Active Blockers`, lengkap dengan panah ke kartu milestone yang terdampak."*
  - **Ekspektasi**: `inspect_board` → `mutate_board` tanpa merusak elemen existing.
- **Prompt A2.3 (Stress Test — Structured Task Update)**:
  > *"Dari meeting notes terbaru, buat 3 Task baru dengan Priority High dan Status Todo, lalu ubah status Task 'Setup CI' menjadi Done."*
  - **Ekspektasi (uji hipotesis)**: Amati apakah agent **gagal / terpaksa membuat Page biasa** karena MCP belum mendukung `type_key` pada create dan belum ada endpoint update `property_values`. Catat sebagai temuan `FRICTION` atau `BLOCKER`.

#### D. Hipotesis Gap untuk Diamati
- Kemampuan agent membuat/mengubah `Task` dan properti terstruktur (`Status`, `Priority`, `Due Date`).
- Kemudahan membuat filter majemuk & view per sprint untuk user PM.
- Kebutuhan tampilan kalender/timeline (Gantt) dibanding Kanban + Board.

---

### P3 — HR / People Ops (Wave 1 — Stress Test Non-Tech & Privasi)

**Konteks:** Mengelola pipeline rekrutmen kandidat, catatan wawancara, SOP onboarding karyawan baru, dan evaluasi yang bersifat rahasia (harus lokal & akses agent dibatasi ketat).

#### A. Setup Workspace
- **Space**: `People & HR` (`source_kind: db`).
- **Object Types & Properties**:
  - `Candidate` (properti: `role` `select` [`Frontend`, `Backend`, `PM`], `stage` `select` [`Applied`, `Screening`, `Interview`, `Offer`, `Rejected`], `score` `number`, `portfolio_url` `url`, `interview_date` `date`, `hired` `checkbox`).
  - `Onboarding Checklist` (properti: `department` `select`, `start_date` `date`, `status` `select`).
- **Views**:
  - `Recruitment Pipeline` (`kanban`, group by `stage`).
  - `Candidate Directory` (`table`, sort by `score` descending).
  - `Team / Candidate Cards` (`gallery`).
- **Board**: `Hiring & Onboarding Flow`.

#### B. Human Workflow
1. **H3.1**: Tanpa menyentuh Markdown/kode, buat 5 `Candidate` langsung dari **Table/Kanban View**, isi semua properti (`stage`, `score`, `interview_date`), dan tulis catatan interview di isi halaman memakai block editor (heading, bullet, todo).
2. **H3.2**: Pindahkan kandidat dari `Screening` → `Interview` → `Offer` di Kanban; filter hanya kandidat `role = Backend`.
3. **H3.3**: Cari kandidat tertentu lewat pencarian (FTS5) berdasarkan kata kunci di catatan wawancara (mis. `"system design"`).
4. **H3.4**: Buat Board `Hiring & Onboarding Flow` untuk memetakan tahapan Day-1 sampai Day-30 karyawan baru.

#### C. Agent Workflow & Security Test
- **Prompt A3.1 (Interview Comparison Matrix)**:
  > *"Baca catatan wawancara semua kandidat di space `People & HR`. Buat dokumen `Shortlist Comparison - Backend` berupa tabel perbandingan kelebihan, risiko, dan rekomendasi pertanyaan lanjutan tanpa mengarang fakta di luar catatan."*
  - **Ekspektasi**: Agent merangkum akurat dari catatan lokal; tidak mengklaim data yang tidak ada.
- **Prompt A3.2 (Scope & Permission Isolation Test)**:
  1. Pakai key `poc-hr-rw`: suruh agent `list_spaces` → **hanya boleh melihat `People & HR`**, tidak boleh bisa membaca/mencari `Eng - Core Repo` atau `Finance Ops`.
  2. Pakai key `poc-hr-ro` (read-only): suruh agent membuat/menghapus dokumen → **harus ditolak (`403 Forbidden`)**.
  3. Buka **Audit Log** di Settings → pastikan seluruh operasi baca, tulis, dan penolakan `403` tercatat jelas, lalu coba ekspor ke CSV/JSON.

#### D. Hipotesis Gap untuk Diamati
- Apakah HR membutuhkan **lampiran file lokal** (PDF CV, surat penawaran) di dalam objek?
- Seberapa besar hambatan setup schema dari nol bagi user non-teknis tanpa *Template Space*?
- Apakah HR butuh agent bisa otomatis mengisi properti `score` / `stage` pada `Candidate`?

---

### P4 — Finance / Business Ops (Wave 2 — Stress Test Data Numerik)

**Konteks:** Mengelola catatan budget bulanan, daftar vendor & kontrak, SOP approval pengeluaran, dan ringkasan pengeluaran operasional secara lokal.

#### A. Setup Workspace
- **Space**: `Finance Ops` (`source_kind: db`).
- **Object Types & Properties**:
  - `Vendor` (properti: `category` `select` [`Cloud`, `SaaS`, `Legal`, `Office`], `contract_end` `date`, `monthly_cost` `number`, `auto_renew` `checkbox`, `portal_url` `url`).
  - `Budget Request` (properti: `department` `select`, `amount` `number`, `status` `select` [`Draft`, `Pending Approval`, `Approved`, `Rejected`], `due_date` `date`, `vendor` `relation`).
- **Views**:
  - `Active Vendors` (`table`, sort by `contract_end`).
  - `Approval Queue` (`kanban`, group by `status`).
- **Board**: `Procurement Approval Flow`.

#### B. Human Workflow
1. **H4.1**: Input 6 `Vendor` dan 5 `Budget Request` yang terhubung lewat properti `relation` ke `Vendor`.
2. **H4.2**: Cek apakah user Finance bisa dengan cepat melihat **total biaya bulanan** (`SUM` kolom `monthly_cost`) atau menghitung total budget `Approved` di Table View. *(Sengaja diuji untuk memvalidasi batas MVP!)*
3. **H4.3**: Buat dokumen `SOP Reimbursement & Approval.md` memakai tabel threshold nominal dan checklist dokumen wajib.
4. **H4.4**: Buat alur persetujuan (Requester → Dept Lead → Finance → CFO) di Board `Procurement Approval Flow`.

#### C. Agent Workflow
- **Prompt A4.1 (Contract Renewal & Spend Digest)**:
  > *"Periksa semua dokumen vendor dan budget di space `Finance Ops`. Buat dokumen `Monthly Finance Brief` yang menyoroti kontrak yang segera habis, potensi duplikasi vendor, dan item yang masih berstatus pending."*
- **Prompt A4.2 (SOP to Visual Flowchart)**:
  > *"Baca `SOP Reimbursement & Approval` lalu terjemahkan alur eskalasi berdasarkan nominal ke dalam board `Procurement Approval Flow`."*

#### D. Hipotesis Gap untuk Diamati
- Tidak adanya **agregasi kolom (`SUM`, `AVG`, `COUNT`)** dan **formula** pada Table View: apakah ini *Friction* atau *Blocker* fatal untuk Finance?
- Kebutuhan **import/export CSV** untuk interoperabilitas dengan Excel/Google Sheets.
- Kebutuhan lampiran bukti bayar / invoice (PDF/gambar).

---

### P5 — Tech Lead / Engineering Manager (Wave 2 — Cross-Space Workflow)

**Konteks:** Menjembatani dunia teknis (kode/ADR/arsitektur di Linked Folder) dan dunia manajemen (roadmap/task/risiko di DB Space).

#### A. Setup Workspace
- Gunakan `Eng - Core Repo` (`folder`) + `Product Delivery` (`db`) secara bersamaan dengan API key `poc-lead-rw` yang memiliki akses ke kedua space.

#### B. Human & Agent Workflow
1. **H5.1 (Tab & Context Switching)**: Buka dokumen ADR di `Eng - Core Repo` dan Kanban Task di `Product Delivery` secara bergantian; uji auto-save (`flushPendingEdits`) dan history navigasi agar tidak ada editan hilang.
2. **A5.1 (Cross-Space Alignment Report)**:
   > *"Bandingkan keputusan teknis di `Eng - Core Repo` dengan daftar task & risiko di `Product Delivery`. Buat dokumen `Tech-Product Alignment Review` di `Product Delivery` yang mengidentifikasi keputusan arsitektur mana yang belum punya task implementasi."*
3. **A5.2 (Recycle Bin Safety)**:
   > Suruh agent menghapus 1 dokumen draft lama di `Eng - Core Repo` (`delete_object`) → verifikasi file pindah ke **Recycle Bin** (bukan hilang permanen) dan tercatat di `audit_log`.

---

## 6. Master Test Matrix (Scorecard Siap Isi)

Isi kolom **Hasil** (`PASS` / `FRICTION` / `BLOCKER`) dan **Catatan** saat menjalankan PoC.

### 6.1 Feature & UX Matrix (Human Flow)

| ID | Dimensi Uji | P1 Dev/Eng | P2 PM | P3 HR | P4 Finance | P5 Tech Lead | Catatan Utama |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **F-01** | Onboarding & Setup Schema dari nol (ObjectType + Property + View) | `UI` | `UI` | `UI` | `FRICTION` | `UI` | **POC-005:** Properti bernama sama (`Status`, `Due Date`) di 2 tipe berbeda dalam 1 space otomatis di-suffix jadi `status_2`/`due_date_2`; belum ada *Starter Space Templates*. |
| **F-02** | Penulisan Dokumen (Block editor, tabel, todo, kode, Mermaid) | `UI` | `UI` | `UI` | `UI` | `UI` | Konten Markdown + Mermaid + `@mention` sudah terisi di sandbox; verifikasi render di UI. |
| **F-03** | Structured Views (Table filter/sort, Kanban drag, Gallery/List) | `N/A` | `UI` | `UI` | `UI` | `UI` | View Kanban/Table/Gallery P2, P3, & P4 sudah dibuat; verifikasi drag-and-drop & sort di UI. |
| **F-04** | Knowledge Graph (`@mention`, Backlinks, Relasi antar objek) | `UI` | `PASS` | `UI` | `PASS` | `UI` | Backlinks (P2) & properti `relation` `Budget Request → Vendor` (P4) bekerja mulus; relasi lintas-space ditolak bersih. |
| **F-05** | Pencarian FTS5 (kecepatan & relevansi judul + isi) | `PASS` | `PASS` | `PASS` | `PASS` | `PASS` | Akurat di semua space teruji. |
| **F-06** | Visual Board (Card, Group, Object Ref, Connector, Pan/Zoom) | `UI` | `UI` | `UI` | `UI` | `UI` | Data board P1–P4 terverifikasi di JSON (0 overlap); verifikasi pan/zoom di UI. |
| **F-07** | Linked Folder & Git Sync (Watcher, Frontmatter utuh, `.kboard.json` bersih) | `PASS` | `N/A` | `N/A` | `N/A` | `PASS` | Frontmatter `ADR-001` utuh verbatim; `.kboard.json` bebas noise `viewport`; `git status` bersih. |
| **F-08** | Stabilitas Multi-Tab, Auto-Save & Switching Space | `UI` | `UI` | `UI` | `UI` | `UI` | Verifikasi manual di desktop app dengan multi-space. |
| **F-09** | Kebutuhan Non-Teks (Agregasi angka, CSV, Lampiran PDF/Gambar) | `N/A` | `UI` | `FRICTION` | `BLOCKER` | `N/A` | **POC-006 (terverifikasi di kode):** `TableView.svelte` belum ada `SUM`/`AVG`/formula & belum ada import/export CSV untuk view; `blocks` belum mendukung lampiran PDF/gambar. |

### 6.2 Agent, MCP & Security Matrix

| ID | Skenario Uji Agent | Surface (MCP / HTTP / CLI) | P1 | P2 | P3 | P4 | P5 | Catatan Utama |
| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **A-01** | Koneksi & Pairing / Auto-Connect tanpa konfigurasi rumit | MCP / API | `PASS` | `PASS` | `PASS` | `PASS` | `PASS` | `initialize` (`2025-03-26`) & `tools/list` (11 tools termasuk `get_space_schema`) sukses via `karsabase-cli mcp`. |
| **A-02** | Discovery (`list_spaces`, `list_objects`, `search_objects`, `get_space_schema`) akurat | MCP / API | `PASS` | `PASS` | `PASS` | `PASS` | `PASS` | **Fixed (`POC-005`):** `get_space_schema.properties` kini menyertakan `used_by_type_keys` & hint sibling key saat opsi `select`/`multi_select` bentrok nama. |
| **A-03** | Membaca & merangkum multi-dokumen (`get_document`) | MCP / API | `PASS` | `PASS` | `PASS` | `PASS` | `PASS` | **Fixed (`POC-002`):** `get_document` menyertakan map `properties` (`key → value` siap baca). |
| **A-04** | Membuat & memperbarui dokumen Markdown (`create_document`, `update_document`) | MCP / API | `PASS` | `PASS` | `PASS` | `PASS` | `PASS` | Dokumen laporan, brief bulanan, & cross-space alignment review sukses dibuat. |
| **A-05** | Inspeksi & mutasi Board (`inspect_board`, `mutate_board`) rapi tanpa overlap parah | MCP / API | `PASS` | `PASS` | `UI` | `PASS` | `N/A` | **Fixed (`POC-003`):** SOP Reimbursement diterjemahkan ke `Procurement Approval Flow` (4 cards, 3 edges, 0 overlap) tanpa koordinat manual. |
| **A-06** | Live Refresh di UI desktop setelah mutasi oleh Agent (`data_version` / event) | UI + Agent | `UI` | `UI` | `UI` | `UI` | `UI` | Verifikasi manual dengan membuka app bersamaan saat agent menulis. |
| **A-07** | Optimistic Concurrency (`expected_hash` menolak overwrite editan manusia) | MCP / API | `PASS` | `N/A` | `N/A` | `N/A` | `PASS` | `update_document` dengan stale `expected_hash` ditolak bersih (`hash_conflict`). |
| **A-08** | Mutasi Object Type & Property terstruktur (mis. ubah Status Task / Stage Kandidat / Budget) | MCP / API | `N/A` | `PASS` | `PASS` | `PASS` | `N/A` | **Fixed (`POC-001`):** `budget_request` bertipe khusus dengan `relation` vendor sukses dibuat & disetujui; relasi lintas-space ditolak. |
| **A-09** | Isolasi Scope API Key (`allowed_space_ids`) & Read-Only Enforcement (`403`) | MCP / API | `PASS` | `N/A` | `PASS` | `PASS` | `PASS` | Key HR/Finance terisolasi penuh; key Tech Lead melihat tepat 2 space (`Eng` + `PM`) & diblokir dari `Finance Ops`. |
| **A-10** | Audit Log lengkap & ekspor JSON/CSV + Recycle Bin saat `delete_object` | Security | `FRICTION` | `N/A` | `PASS` | `PASS` | `FRICTION` | `audit_log` bersih (0 kebocoran `krt_`). **POC-004 (Improved):** `delete_object` di proses sandbox Windows kini mengembalikan kode `recycle_bin_unavailable` + pesan jelas. |

### 6.3 Persona Verdict Summary

| Persona | Wave | Jumlah PASS | Jumlah FRICTION | Jumlah BLOCKER | Verdict (`Core Fit` / `Conditional` / `Out of Scope`) | Gap Terbesar |
| :--- | :---: | :---: | :---: | :---: | :--- | :--- |
| **P1 — Developer / Engineer** | 1 | `9` | `1` | `0` | **Core Fit (Ready Now)** | Residual Recycle Bin di subprocess sandbox (`POC-004`). |
| **P2 — Project Manager** | 1 | `8` | `0` | `0` | **Core Fit (Ready Now)** | Gap Agent/MCP (`POC-001`, `POC-002`) sudah tertutup; tinggal cek manual UI. |
| **P3 — HR / People Ops** | 1 | `8` | `1` | `0` | **Core Fit (Docs/Pipeline)** / **Conditional (Lampiran CV)** | Evaluasi UX *cold start* tanpa template & kebutuhan lampiran PDF CV (`POC-006`). |
| **P4 — Finance / Ops** | 2 | `6` | `1` | `1` | **Conditional Fit (SOP & Vendor Knowledge)** / **Out of Scope (Akuntansi/Spreadsheet)** | Tidak ada agregasi tabel `SUM`/formula, CSV view, & lampiran invoice PDF (`POC-006`); kolisi key `status_2` (`POC-005`). |
| **P5 — Tech Lead / EM** | 2 | `5` | `1` | `0` | **Core Fit (Ready Now)** | Sama dengan P1 (`POC-004` di subprocess sandbox); cross-space alignment sangat kuat. |

---

## 7. Template Log Temuan (Friction & Blocker Tracker)

Setiap kali menemukan `FRICTION` atau `BLOCKER`, catat dengan format seragam agar mudah diprioritaskan ke backlog:

| Issue ID | Persona | Layer (`UI` / `DB` / `Board` / `Sync` / `Agent-MCP` / `Security`) | Tipe (`FRICTION` / `BLOCKER`) | Deskripsi Singkat & Langkah Reproduksi | Keputusan (`Fix Now` / `Backlog` / `Won't Fix`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `POC-001` | P2 PM, P3 HR, P4 Fin | `Agent-MCP` | `BLOCKER` | `create_document` & `update_document` tidak mendukung `type_key` dan `properties`. | **Fixed & Verified** (`agent_ops`, `mcp`, `local_api`, `cli`) |
| `POC-002` | P2 PM, P3 HR, P4 Fin | `Agent-MCP` | `FRICTION` | `get_document` hanya mengembalikan `property_id` UUID mentah tanpa `get_space_schema`. | **Fixed & Verified** (`get_space_schema` + `properties` map) |
| `POC-003` | P1 Dev/Eng, P4 Fin | `Board` | `FRICTION` | `mutate_board` → `add_card` tanpa `x`/`y` menumpuk semua kartu di `(100, 100)`. | **Fixed & Verified** (auto-layout grid 3 kolom, 0 overlap) |
| `POC-004` | P1 Dev/Eng, P5 Lead | `Sync` / `Agent-MCP` | `FRICTION` | `delete_object` di linked folder dari proses sandbox Windows gagal akses Recycle Bin (`0x80270021`). | **Improved (P2)** — kini mengembalikan `409 recycle_bin_unavailable` + hint jelas (tanpa leak path OS). |
| `POC-005` | P4 Finance (multi-type space) | `UI` / `Agent-MCP` | `FRICTION` | `property_defs` memakai `UNIQUE(space_id, key)`, sehingga membuat properti `Status`/`Due Date` baru untuk `Budget Request` otomatis di-suffix `status_2`/`due_date_2` karena bentrok dengan default `Task`. | **Fixed & Verified** — live key preview, collision warning, one-click `Reuse existing` & `Use <type>_<key>` di `InspectorPanel.svelte`; `used_by_type_keys` & sibling-key hint di `agent_ops.rs`. |
| `POC-006` | P4 Finance, P3 HR | `UI` / `DB` | `BLOCKER` (P4) / `FRICTION` (P3) | `TableView.svelte` belum memiliki agregasi kolom (`SUM`/`AVG`/formula) & import/export CSV untuk view; `blocks` belum mendukung lampiran file lokal (PDF invoice/CV). | **Backlog / Positioning Decision** — putuskan apakah masuk scope atau di luar target MVP. |

---

## 8. Panduan Pengambilan Keputusan Pasca-PoC

Setelah **Wave 1** selesai (sebelum langsung menulis banyak kode baru), gunakan aturan berikut untuk menentukan langkah selanjutnya:

1. **Aturan 2+ Persona (Cross-Persona Multiplier)**
   Jika satu `BLOCKER` muncul di **≥ 2 persona** (mis. Agent belum bisa set `type_key` & `property_values`, atau kurangnya *Starter Space Templates*), jadikan itu prioritas **P0** sebelum meluas ke Wave 2.
2. **Aturan Diferensiasi Produk**
   Bedakan antara *gap inti karsabase* (knowledge + structured objects + visual board + local AI agent) dan *fitur kategori produk lain*. Misalnya, jika Finance membutuhkan pivot table/rumus akuntansi berat, lebih sehat memposisikan karsabase untuk **SOP, Vendor Knowledge, & Approval Flow** (bukan pengganti Excel).
3. **Output Akhir PoC**
   Dari dokumen ini, kita harus menghasilkan 3 keluaran konkret:
   - **Positioning Statement**: Daftar 2–3 persona utama yang paling cocok (*beachhead users*).
   - **Prioritized Fix List (Top 3–5)**: Daftar pendek perbaikan produk & agent yang paling tinggi dampaknya.
   - **Demo / Showcase Flow**: 1–2 skenario terbaik yang terbukti `PASS` untuk dijadikan materi demo produk.
