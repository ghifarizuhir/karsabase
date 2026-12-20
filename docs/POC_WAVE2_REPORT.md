# karsabase — PoC Wave 2 & Final Executive Summary

**Tanggal Uji:** 2026-12-20  
**Cakupan Wave 2:** **P4 Finance / Business Ops** & **P5 Tech Lead / Engineering Manager**  
**Sandbox Kit:**
- Seeder: [`src-tauri/examples/poc_wave2_seed.rs`](../src-tauri/examples/poc_wave2_seed.rs)
- Verifier (real MCP JSON-RPC 2.0 + cross-space + SQLite audit): [`scripts/poc_wave2_verify.mjs`](../scripts/poc_wave2_verify.mjs)
- Live sandbox lokal (gitignored): `.poc-sandbox-wave2/data/karsabase.db` & `.poc-sandbox-wave2/eng-core-repo/`

---

## 1. Hasil Wave 2 (Terverifikasi Empiris)

| Test ID | Persona | Status | Ringkasan |
| :--- | :---: | :---: | :--- |
| `A-09-P4` | P4 | **PASS** | API key `poc-fin-rw` hanya melihat `Finance Ops`; akses ke `Eng - Core Repo` dan `Product Delivery` ditolak. |
| `A-02-P4` | P4 | **FRICTION** | **Temuan baru `POC-005`:** Properti `Status` & `Due Date` milik `Budget Request` otomatis di-suffix menjadi `status_2` dan `due_date_2` karena `property_defs` memakai `UNIQUE(space_id, key)` dan bentrok dengan properti default `Task`. |
| `A4.1` | P4 | **PASS** | Agent membaca seluruh vendor & request, menghitung total bulanan (`$6810/mo`), approved (`$2980`), pending (`$3200`), 3 renewal dekat, lalu membuat `Monthly Finance Brief`. |
| `A-08-P4` | P4 | **PASS** | Relasi lintas-space ditolak bersih; `Budget Request` baru dengan `relation` ke `AWS Production` sukses dibuat & disetujui (`status_2 = 'Approved'`). |
| `A4.2` | P4 | **PASS** | `SOP Reimbursement & Approval` berhasil diterjemahkan ke board `Procurement Approval Flow` (4 cards, 3 edges, **0 overlaps**) memakai auto-layout. |
| `A-09-P5` | P5 | **PASS** | API key `poc-lead-rw` melihat tepat 2 space (`Eng - Core Repo` + `Product Delivery`) dan ditolak dari `Finance Ops`. |
| `A5.1` | P5 | **PASS** | Cross-space alignment review sukses membandingkan 3 ADR di Linked Folder dengan 3 Task di DB Space dan menemukan 2 ADR tanpa task (`ADR-002`, `ADR-003`). |
| `A5.2` | P5 | **FRICTION** | **`POC-004` (Improved):** `delete_object` di subprocess sandbox Windows kini mengembalikan kode `recycle_bin_unavailable` dan pesan jelas `'could not move linked file to Recycle Bin'` (bukan `internal server error` generik, tanpa leak path OS). |
| `A-10-AUDIT-W2` | ALL | **PASS** | 9 entri `audit_log` (`ok:7`, `error:2`), **0 kebocoran token `krt_`**. |

---

## 2. Temuan Baru Wave 2

### `POC-005` [FIXED] Kolisi Key Properti Lintas Object Type dalam Satu Space
- **Bukti Awal:** Di space `Finance Ops`, `seed_space_defaults` sudah membuat `status` (`Todo/In Progress/Done`) dan `due_date`. Saat membuat properti `Status` (`Draft/Pending Approval/Approved/Rejected`) dan `Due Date` untuk `Budget Request`, SQLite menyimpannya sebagai `status_2` dan `due_date_2`.
- **Perbaikan yang Diterapkan:**
  - **UI (`InspectorPanel.svelte`)**: Menambah input `Key` dengan *live slugify preview*, peringatan kolisi real-time (lengkap dengan tipe & ringkasan opsi properti yang bentrok), tombol cepat **`Reuse existing`** dan **`Use <type>_<key>`**, serta menampilkan `key` + `data_type` + opsi pada dropdown `Existing`.
  - **Agent/Schema (`agent_ops.rs`)**: Menambah `used_by_type_keys` pada tiap entri `get_space_schema.properties`, serta *disambiguating hint* yang menyebut sibling key bernama sama ketika opsi `select`/`multi_select` tidak cocok.
- **Verifikasi:** `npm run check` (0 error), `npm run build`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test` (**58 passed, 0 failed**).

### `POC-006` [BLOCKER untuk Finance Spreadsheet / FRICTION untuk HR] Gap Non-Teks (`F-09`)
Terverifikasi langsung dari kode frontend & backend:
- **`TableView.svelte` & `CollectionView.svelte`**: Belum ada agregasi kolom (`SUM`, `AVG`, `COUNT` per grup), formula, ataupun import/export CSV untuk data view (saat ini ekspor CSV hanya ada di `audit_log` pada `SettingsModal.svelte`).
- **`src-tauri/src/db/blocks.rs`**: Tipe blok belum mendukung lampiran file lokal (PDF invoice, CV, gambar, kontrak).
- **`src-tauri/src/db/objects.rs`**: Tipe properti belum mendukung `file`, `currency`, `formula`, atau `rollup`.

---

## 3. Kesimpulan Final PoC (Seluruh 5 Persona)

| Persona | Verdict Akhir | Alasan Utama |
| :--- | :--- | :--- |
| **P1 — Developer / Engineer** | **Core Fit (Ready Now)** | Linked Folder + Git diff bersih, frontmatter utuh, Mermaid, Board, FTS5, `expected_hash`, dan MCP coding agent semuanya matang. |
| **P2 — Project Manager** | **Core Fit (Ready Now)** | Setelah fix `POC-001`–`POC-003`, agent bisa baca skema, buat `Task` bertipe khusus, ubah `Status`/`Priority`, rangkum meeting notes, dan susun Roadmap Board rapi. |
| **P5 — Tech Lead / EM** | **Core Fit (Ready Now)** | Jembatan lintas-space (`Eng` Git folder + `Product` DB space) dengan multi-space scoped key bekerja mulus dan teraudit. |
| **P3 — HR / People Ops** | **Core Fit (Pipeline & Notes)** / *Conditional (CV PDF)* | Sangat kuat untuk privasi lokal, scoped API key, audit log, Kanban kandidat, dan shortlist AI; kurang lampiran PDF CV & starter template. |
| **P4 — Finance / Ops** | **Conditional Fit (SOP & Vendor Knowledge)** / *Out of Scope (Akuntansi)* | Cocok untuk SOP approval, direktori vendor, & ringkasan AI berbasis data teks/angka ringan, tetapi **bukan pengganti Excel/software akuntansi** tanpa `SUM`/formula/CSV/lampiran invoice. |

---

## 4. Tiga Keluaran Strategis Pasca-PoC (Sesuai Blueprint §8)

### A. Positioning Statement
> **karsabase** adalah workspace lokal-first untuk **tim engineering, product management, dan tech lead** yang menyatukan dokumen Markdown berbasis Git, object/kanban terstruktur, visual board, dan AI Agent (MCP/CLI/Local API) yang **aman, ter-scope per space, dan teraudit**. Untuk tim **HR/Ops**, karsabase sangat kuat sebagai *local-private pipeline & knowledge hub* (bukan ATS/accounting suite penuh).

### B. Prioritized Fix List (Top 5 Berikutnya)
1. **P1 — Starter Space Templates (`Engineering`, `Product/PM`, `HR Hiring`, `Finance SOP`)** — memangkas waktu *cold start* dari >15 menit menjadi <1 menit bagi user non-teknis.
2. **P1 — Solusi Kolisi Key Properti (`POC-005`)** — UX *explicit key/reuse* di UI dan panduan eksplisit pada `get_space_schema` agar tidak muncul `status_2`/`due_date_2` yang membingungkan.
3. **P2 — Lampiran File Lokal (PDF/Gambar) untuk Block & Property** — langsung membuka adopsi penuh **HR** (CV/offer letter) dan **Finance** (invoice/bukti bayar) sambil tetap *local-first*.
4. **P2 — Agregasi Ringan `TableView` (`SUM`/`COUNT`/`AVG`) + Export CSV** — menambah nilai nyata bagi PM (total effort/story points) dan Finance Ops ringan tanpa membangun engine spreadsheet penuh.
5. **P3 — Cek Manual Visual UI & `POC-004` di Non-Sandbox** — pastikan alur Recycle Bin desktop, drag Kanban, Mermaid, dan live-refresh `data_version` mulus di Windows/macOS.

### C. Dua Demo / Showcase Flow Terbaik (Siap Dipresentasikan)
1. **"AI Engineering + PM Co-Pilot" (`P1 + P2 + P5`)**:
   Satu repo Git terhubung (`Eng - Core Repo`) + satu space roadmap (`Product Delivery`). Tunjukkan bagaimana AI Agent membaca ADR + Meeting Notes lintas-space, menulis ADR-002 dengan diagram Mermaid tanpa merusak YAML frontmatter, menolak overwrite stale `expected_hash`, membuat `Task` bertipe khusus di Kanban, memindahkan `Setup CI → Done`, dan menata diagram arsitektur di Board tanpa overlap.
2. **"Private Local-First HR Assistant" (`P3`)**:
   Tunjukkan API key yang hanya diizinkan membaca space `People & HR` (diblokir dari space Eng/PM), key read-only yang menolak mutasi, FTS5 mencari `"system design"` across kandidat, agent merangkum shortlist perbandingan akurat dari catatan wawancara lokal, dan **Audit Log** menampilkan seluruh aktivitas + percobaan `denied` tanpa membocorkan token.
