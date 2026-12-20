# karsabase — Desain Sistem Starter Space Templates

Dokumen ini merancang cara kerja, arsitektur, tingkat keketatan (*strictness*), alur onboarding, dan desain UI untuk fitur **Starter Space Templates** bawaan di **karsabase** (menindaklanjuti temuan PoC Wave 1 & Wave 2).

---

## 1. Filosofi Utama: *Scaffold-Once, Zero Lock-In*

Template di karsabase **bukan sistem tipe kaku** dan **bukan *theme* yang mengunci Space**.

| Aspek | Keputusan Desain | Alasan |
| :--- | :--- | :--- |
| **Seberapa strict?** | **Tidak strict (Longgar / Editable 100%)** | Template hanya dijalankan **1× saat `create_space`**. Setelah Space terbentuk, seluruh `ObjectType`, `PropertyDef`, `View`, folder, dan sample doc/board berubah menjadi **data SQLite biasa**. |
| **Apakah `template_id` disimpan di tabel `spaces`?** | **Tidak wajib untuk perilaku runtime** *(opsional `created_from_template TEXT` hanya untuk analitik/label lokal jika kelak dibutuhkan)* | Tidak ada "template drift", tidak ada migrasi paksa saat app update mengubah isi template, dan user bebas menghapus/mengubah properti atau tipe apa pun. |
| **Invariant Produk Minimum** | Setiap template **wajib** memiliki minimal 1 `document` type (`page`) dan 1 `board` type (`board`). | Memastikan tombol *New Page*, editor Markdown, `create_document`, dan `create_board` di MCP/Local API selalu bekerja di Space mana pun. |
| **Dukungan `folder` Space** | **Hanya untuk DB Space (`source_kind: "db"`)** pada versi 1. | Linked Folder Space sumber kebenarannya adalah file di disk milik user; kita tidak boleh diam-diam menaruh file contoh ke dalam repo Git user tanpa persetujuan eksplisit. |
| **Keamanan & Isolasi** | Tidak pernah membuat API key otomatis dari template. | Akses Agent tetap eksplisit & *opt-in* lewat Settings / pairing. |

---

## 2. Arsitektur & Cara Kerja Teknis

Satu **single source of truth** di Rust (`src-tauri/src/db/templates.rs`) agar definisi template tidak diduplikasi antara backend dan frontend.

```mermaid
flowchart LR
    UI["CreateSpaceModal.svelte"] -- "invoke('list_space_templates')" --> CmdList["list_space_templates_cmd"]
    CmdList --> Reg["templates.rs (Static Registry)"]
    UI -- "invoke('create_space', { name, icon, template_key, include_samples })" --> CmdCreate["create_space_cmd"]
    CmdCreate --> Tx["SQLite Transaction (create_space)"]
    Tx --> SeedSchema["1. Seed PropertyDefs, ObjectTypes, Views, Folders"]
    SeedSchema --> SeedSample{"include_samples == true?"}
    SeedSample -- "Ya" --> Samples["2. Seed Sample Docs + 1 Starter Board"]
    SeedSample -- "Tidak" --> Done["3. Return Space + landing target"]
    Samples --> Done
```

### 2.1 Struktur Data (Ringkas & Siap Evolusi ke JSON Nanti)
Di `src-tauri/src/db/templates.rs`, tiap template didefinisikan sebagai struct deklaratif:
- `SpaceTemplateInfo` (dikirim ke UI untuk *card* & *preview*):
  - `key`: `"blank" | "engineering" | "product_pm" | "hr_hiring" | "finance_ops"`
  - `name`, `tagline`, `icon` (**wajib emoji**, mis. `✨`, `🛠️`, `🚀`, `👥`, `💰` agar cocok dengan `isEmojiIcon()` di `SpacesMenu`/`SpacesRail` tanpa fallback ke ikon `sparkles`), `recommended_for`
  - `default_space_name`: saran nama awal di form
  - `landing_type_key`: `Option<String>` — menentukan View tipe mana yang otomatis dibuka setelah Space dibuat (`Some("task")`, `Some("adr")`, `Some("candidate")`, `Some("budget_request")`, atau `None` untuk membuka dokumen terbaru)
  - `object_type_names`: daftar nama tipe (untuk preview badge)
  - `view_names`: daftar view bawaan (untuk preview)
  - `folders`: daftar folder awal
  - `sample_doc_titles` & `sample_board_title`: agar user tahu persis apa yang ikut dibuat jika toggle *sample* aktif
- `SpaceTemplateSpec` (internal Rust, nantinya bisa di-deserialize dari JSON bila fitur *custom template* dibangun):
  - `properties`: daftar `(key, name, data_type, options)` — **dijamin unik per space, zero `status_2` collision!**
  - `object_types`: daftar `(key, name, icon, layout, default_property_keys)`
  - `views`: daftar `(name, source_type_key, view_type, group_by_key, visible_property_keys)` *(catatan: `sorts_json` diset `"[]"` pada v1 karena `CollectionView.svelte` belum mem-parse `sorts_json`)*
  - `folders`: daftar folder kosong awal
  - `sample_docs`: daftar 1–2 dokumen ringkas + panduan `Getting Started` sesuai template (dengan properti, Markdown/Mermaid)
  - `sample_board`: opsional 1 board awal dengan `BoardMutationOp` (lewat `board_ops::apply_board_ops` + `save_board` di dalam transaksi)

### 2.2 Transaksional & Atomik (Catatan Implementasi Rust)
- Ubah signature `create_space(conn: &mut Connection, input: CreateSpaceInput)` (dan `let mut conn = lock_conn(&state)?;` di `lib.rs`) agar dapat membuka `let tx = conn.transaction()?;`.
- **Hindari nested transaction:** jangan panggil `save_object_blocks` di dalam `tx` karena `save_object_blocks` membuka `conn.transaction()` sendiri. Insert sample blocks langsung ke `&tx` (seperti `seed_onboarding_doc` di `seed.rs`) lalu panggil `sync_object_fts(&tx, &object_id)?`.
- `create_object`, `set_property_value`, `create_folder`, `create_view`, dan `save_board` semuanya menerima `&Connection` (deref dari `&tx`) sehingga aman dan atomik dalam 1 transaksi.
- `CreateSpaceInput` diberi `#[serde(default)]` (dan `#[derive(Default)]`) untuk `template_key: Option<String>` serta `include_samples: Option<bool>`:
  - Jika `template_key` kosong / `None` / `"blank"`:
    - `include_samples == Some(true)` → buat 1 dokumen **General `Getting Started`** (sesuai keputusan UI default ON).
    - `include_samples == None | Some(false)` → 0 objek (mempertahankan kompatibilitas penuh dengan unit test existing `assert_eq!(work_snap.objects.len(), 0)` dan opsi Space benar-benar kosong).
  - Jika `template_key` adalah template bernama (`engineering`, `product_pm`, `hr_hiring`, `finance_ops`): default `include_samples` adalah `true` bila `None`.
  - Jika `template_key` tidak dikenal → kembalikan `invalid_input` (bukan fallback diam-diam).

### 2.3 Kontrak Tauri Command & Bridge (`workspace.ts`)
- Command baru: `list_space_templates_cmd` → `listSpaceTemplates()` (dengan fallback preview non-Tauri di `workspace.ts`).
- Perluas `CreateSpaceInput`:
  ```ts
  export interface CreateSpaceInput {
    name: string;
    icon?: string;
    template_key?: string;
    include_samples?: boolean;
  }
  ```
- **Landing navigation di `App.svelte`**: `handleCreateSpace` memakai `landing_type_key` dari `SpaceTemplateInfo`:
  - Jika `landing_type_key` terisi → panggil `openCollection(typeId)` (karena `CollectionView.svelte` otomatis memilih `savedViews[0]` untuk tipe tersebut).
  - Jika `None` (`blank`) → biarkan default `data.objects[0]` membuka dokumen terbaru (dokumen `Getting Started` di-insert terakhir agar selalu terpilih deterministik).

---

## 3. Spesifikasi 5 Template Bawaan (Ramping & Anti-Kolisi)

Prinsip konten contoh: **beberapa dokumen fokus + 1 board ringkas** per template (2–6 dokumen termasuk `Getting Started`) — cukup untuk memperlihatkan *cara kerja* tiap tipe dan view, tanpa memenuhi sidebar dengan data dummy yang malas dihapus user.

| Key | Nama & Ikon | Tipe & Properti (Anti-Kolisi) | Default Views | Folders | Sample (Jika ON) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `blank` | **Blank Space** (`✨`) | `Page`, `Note`, `Task` (`status`, `priority`, `due_date`), `Bookmark` (`url`, `tags`), `Board` | `Task`: Table (`All`), Kanban (`Board`) | — | General `Getting Started` (jika *samples* ON) |
| `engineering` | **Engineering** (`🛠️`) | `Page`, `Board`, `ADR` (`adr_status`, `owner`, `decided_date`, `components`), `RFC` (`rfc_status`, `owner`, `review_due`, `components`), `Runbook` (`severity`, `service`, `owner`, `runbook_status`, `last_reviewed`) | `ADR Register` (Table), `ADR Decision Board` (Kanban by `adr_status`, *landing `adr`*), `RFC Register` (Table), `Runbooks` (Table) | `adr`, `rfc`, `runbooks`, `architecture` | `ADR-001 Local-First Storage with SQLite + FTS5` (Mermaid), `RFC-001 Linked Folder Sync with Self-Write Tracking`, `Runbook: Rebuild Search Index` + Board `System Architecture` + `Getting Started — Engineering` |
| `product_pm` | **Product / PM** (`🚀`) | `Page`, `Board`, `Task` (`status`, `priority`, `due_date`, `owner`, `sprint`), `Meeting Note` (`meeting_date`, `attendees`), `Risk` (`severity`, `mitigation_status`, `owner`) | `Sprint Board` (Kanban by `status`, *landing `task`*), `Master Tracker` (Table), `Risk Register` (Table), `Meeting Notes` (Table) | `tasks`, `meetings`, `risks`, `reports`, `roadmap` | 3 sample `Task` (Todo/In Progress/Done), `Sprint 1 Kickoff Notes`, `Risk: Sprint 1 Scope Creep` + Board `Roadmap` + `Getting Started — Product & PM` |
| `hr_hiring` | **HR & Hiring** (`👥`) | `Page`, `Board`, `Candidate` (`role`, `stage`, `score`, `interview_date`, `email`, `source`, `portfolio_url`, `hired`), `Onboarding Plan` (`department`, `start_date`, `manager`, `onboarding_status`) | `Recruitment Pipeline` (Kanban by `stage`, *landing `candidate`*), `Candidate Directory` (Table), `Candidate Cards` (Gallery), `Onboarding Tracker` (Table) | `candidates`, `onboarding`, `sop`, `shortlists`, `flows` | 3 sample `Candidate` across stages (Screening/Interview/Offer), `Day-1 to Day-30 Onboarding Plan` + Board `Hiring & Onboarding Flow` + `Getting Started — HR & Hiring` |
| `finance_ops` | **Finance & Ops** (`💰`) | `Page`, `Board`, `Vendor` (`category`, `monthly_cost`, `contract_end`, `auto_renew`, `portal_url`, `vendor_status`, `owner`), `Budget Request` (`department`, `amount`, `approval_status`, `requester`, `request_due_date`, `vendor` relation) | `Approval Queue` (Kanban by `approval_status`, *landing `budget_request`*), `Request Register` (Table), `Active Vendors` (Table) | `vendors`, `requests`, `sop`, `reports`, `flows` | 2 sample `Vendor`, 2 sample `Budget Request` (Pending Approval/Approved), `SOP Reimbursement & Approval` + Board `Procurement Approval Flow` + `Getting Started — Finance & Ops` |

> **Catatan penting:** `hr_hiring` & `finance_ops` sengaja memakai key eksplisit (`adr_status`, `onboarding_status`, `approval_status`, `request_due_date`) sehingga **zero collision** (`status_2`/`due_date_2` tidak akan pernah muncul dari template).

---

## 4. Desain UI: Dari Popover Sempit ke *Create Space Modal*

Saat ini [SpacesMenu.svelte](file:///c:/Users/ghifa/Projects/kurobar/karsabase/src/lib/components/SpacesMenu.svelte) (lebar `248px`) dan [SpacesRail.svelte](file:///c:/Users/ghifa/Projects/kurobar/karsabase/src/lib/components/SpacesRail.svelte) menaruh form *New Space* di dalam popover kecil. Untuk menampilkan pilihan template + preview yang nyaman dibaca, **form inline diganti dengan satu modal bersama**: `CreateSpaceModal.svelte`.

### Tata Letak Modal (2 Kolom, ~680px × 440px)
```
+-------------------------------------------------------------------+
|  Create a Space                                              [×]  |
+---------------------------+---------------------------------------+
|  TEMPLATE                 |  PREVIEW: Product / PM                |
|  -----------------------  |  For sprints, tasks, risks & roadmap  |
|  [ ] Blank Space          |                                       |
|  [ ] Engineering          |  Types    : Task · Meeting Note · Risk|
|  [*] Product / PM         |  Views    : Sprint Board · Tracker    |
|  [ ] HR & Hiring          |  Folders  : tasks, meetings, risks…   |
|  [ ] Finance & Ops        |  Samples  : 2 docs · 1 board          |
|                           |  -----------------------------------  |
|  -----------------------  |  Name     [ Product Delivery       ]  |
|  Need a local repo?       |  Icon     [🚀][📁][🛠️][📋][👥][💰]…   |
|  [ Open live folder… ]    |  [x] Include starter docs & board     |
|  [ Import folder copy… ]  |                                       |
+---------------------------+---------------------------------------+
|                                       [ Cancel ]  [ Create Space ]|
+-------------------------------------------------------------------+
```

Detail perilaku UI:
- Mengikuti konvensi modal existing (`ArchiveModal.svelte`): `role="dialog"`, `aria-modal="true"`, `z-index: 95`, `fade`/`fly` transition, tutup dengan `Esc` atau klik backdrop.
- Saat user mengklik kartu template lain, `Name` & `Icon` ikut ter-update otomatis **selama user belum mengeditnya secara manual** (pola yang sama seperti `keyTouched` pada `InspectorPanel.svelte`).
- `Open live folder…` dan `Import folder as copy…` tetap 1 klik dari modal yang sama (dan tetap tampil di `SpacesMenu` dropdown untuk akses cepat).
- Toggle `Include Getting Started & starter samples` default **ON** untuk semua template (termasuk `Blank Space` agar menyertakan General `Getting Started`; matikan bila ingin Space kosong 0 dokumen).
- Guard di `TitleBar.svelte` (`spacesMenuOpen && onSelectSpace && ...`) serta prop `SpacesMenu`/`SpacesRail` disesuaikan untuk membuka `CreateSpaceModal` bersama.

---

## 5. User Flow Onboarding (Keputusan Disetujui)

### A. Prinsip *Getting Started* Adaptif
- **Jika user memilih template (`engineering`, `product_pm`, `hr_hiring`, `finance_ops`)**: Space baru menyertakan panduan **`Getting Started — <Role>`** yang disesuaikan dengan alur kerja template tersebut (cara pakai views, tipe objek, board, dan contoh prompt AI Agent/MCP untuk peran itu).
- **Jika user tidak memilih template (first-run default atau `blank`)**: memakai **General `Getting Started`** yang berlaku umum (seperti onboarding default saat ini di [seed.rs](file:///c:/Users/ghifa/Projects/kurobar/karsabase/src-tauri/src/db/seed.rs)).

### B. First-Run & Subsequent Space Creation (`+ New Space`)
1. **First-run (DB kosong)**: Tetap langsung membuka default Space dengan General `Getting Started` (tidak memblokir user), dengan akses cepat ke **`CreateSpaceModal`** untuk membuat Space berbasis template.
2. **Membuat Space baru**: User klik **`+ New`** di `SpacesRail` atau **`New space…`** di `SpacesMenu` → membuka satu **`CreateSpaceModal`** bersama (menggantikan form inline popover).
3. Toggle **`Include starter docs & board`** default **ON** (menyertakan `Getting Started` sesuai template + sample doc/board ringkas).
4. Setelah **`Create Space`**, aplikasi langsung berpindah ke Space baru dan menampilkan **landing item** paling relevan:
   - `product_pm`, `hr_hiring`, `finance_ops` → langsung tampilkan **Kanban View** (atau View pertama) agar user langsung merasakan *structured workflow* (sementara `Getting Started — <Role>` tampil rapi di root/sidebar).
   - `engineering` → langsung buka **ADR Register** (collection tipe `adr`).
   - `blank` → sama seperti perilaku sekarang.

---

## 6. Batasan v1 (Non-Goals) & Jalur Evolusi

### Non-Goals v1
- Tidak ada editor template kustom di UI.
- Tidak ada import/export file `.ktemplate.json`.
- Tidak ada *template gallery* online / sinkronisasi cloud.
- Tidak menerapkan template ke Space yang sudah ada atau *Linked Folder Space*.

### Jalur Evolusi (Bila Dibutuhkan Nanti)
Karena `SpaceTemplateSpec` sudah deklaratif (hanya data: properties, types, views, folders, sample docs, sample board), di fase berikutnya kita bisa dengan mudah menambah:
1. **"Save Space as Template"** → serialize schema Space menjadi JSON lokal.
2. **Import `.ktemplate.json`** → jalankan parser yang sama lewat `apply_template_spec(tx, space_id, spec)`.
3. **Onboarding card** untuk pengguna baru jika hasil *user testing* menunjukkan user melewatkan tombol `+ New Space`.

---

## 7. Rencana Implementasi (2 Tahap Kecil)

1. **Tahap 1 — Backend & Test (`src-tauri/src/`)**
   - Tambah `db/templates.rs` (registry 5 template, `list_space_templates()`, `apply_space_template(...)`).
   - Perluas `CreateSpaceInput` (`template_key`, `include_samples`) di `db/models.rs` & `db/spaces.rs`.
   - Expose `list_space_templates_cmd` di `lib.rs` dan daftarkan di `generate_handler!`.
   - Tambah unit tests: verifikasi semua 5 template punya `page` + `board`, tidak ada kolisi key (`_2`), semua `view` valid, `include_samples = false` tidak membuat sample docs/board, dan template invalid mengembalikan error.
2. **Tahap 2 — Frontend & Integration (`src/`)**
   - Tambah tipe & fungsi `listSpaceTemplates()` + update `CreateSpaceInput` di `src/lib/workspace.ts`.
   - Buat komponen `src/lib/components/CreateSpaceModal.svelte`.
   - Hubungkan tombol `+ New Space` di `SpacesMenu.svelte`, `SpacesRail.svelte`, dan `App.svelte` ke satu modal bersama, termasuk *landing view* setelah Space dibuat.
   - Verifikasi `npm run check`, `npm run build`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test`.
