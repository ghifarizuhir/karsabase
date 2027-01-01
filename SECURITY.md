# Security Checklist — karsabase

Checklist keamanan berdasarkan **OWASP Top 10 (2021)** hasil review kode. Ini bukan hasil pentest dan bukan jaminan bebas celah; perbarui saat arsitektur atau permukaan serangan berubah (Local API, CLI, linked folder).

Status: ✅ ada kontrol · ⚠️ parsial / ada gap · ❌ belum ada

## Threat model singkat

- Aplikasi desktop single-user, local-first. Database SQLite dan file linked folder **tidak terenkripsi at rest** — dianggap data lokal milik user dan dilindungi oleh permission OS.
- Batas kepercayaan utama: **Local HTTP API** (`127.0.0.1:31019`, default off) dan **`karsabase-cli`** (dengan `--api-key` scoped ke space/akses tertentu).
- CLI tanpa `--api-key` membuka DB langsung dengan akses penuh — ini by design untuk user lokal, bukan untuk dipakai agent tanpa scoping.
- Konten workspace adalah input tak tepercaya bagi AI agent (risiko prompt injection); scoping key per-space dan `read`/`read_write` adalah kontrol utamanya.

## Checklist OWASP Top 10

### A01 — Broken Access Control ⚠️

- [x] API key scoped per-space + mode `read`/`read_write` (`src-tauri/src/auth.rs`)
- [x] Enforcement terpusat `require_read` / `require_write` di `src-tauri/src/agent_ops.rs`
- [x] CLI dengan `--api-key` memvalidasi key + scope tiap invocation (`verify_api_key_by_id`/`resolve_access`), sehingga revoke/expiry langsung berlaku
- [x] Local API bind ke `127.0.0.1` saja; Host allowlist + tolak semua header `Origin` (anti DNS rebinding/CSRF) — `local_api/http.rs` (didokumentasikan di `docs/LOCAL_API.md`; klien non-browser saja)
- [x] Validasi resource/query terpusat (`agent_ops.rs`): UUID invalid → 400, space/object tidak ada → 404, non-board → 400 `not_a_board`, `q`/`kind`/`limit` divalidasi; tidak ada false-success
- [x] Error HTTP terstruktur (`error`, `code`, `hint`); error internal 500 tidak membocorkan detail SQL/DB ke klien; path mentah tidak di-echo
- [x] `GET /v1` manifest publik hanya metadata statis tanpa data workspace; `405 + Allow` untuk method salah
- [x] Path jail linked folder: tolak `..`, absolute path, drive prefix, symlink escape, file rahasia (`.env`, `*.pem`, `*.key`, dll) — `vault.rs`; dites di `db/tests/markdown_and_linked.rs`
- [x] Audit log persisten untuk operasi mutasi agent/API, pairing, auth failure, manajemen API key (`apikey.*`), dan toggle Local API (`local_api.*`) (`db/audit.rs`, `agent_ops.rs`, `local_api/server.rs`, `commands/*.rs`)
- [x] Trust boundary CLI tanpa `--api-key` didokumentasikan (lihat bagian Threat model singkat)
- [ ] Nama aplikasi pada pairing (`app_name`) tetap bisa di-impersonate secara tampilan (sudah disanitasi/dibatasi 64 char, tetapi user tetap harus memverifikasi & approve manual)

### A02 — Cryptographic Failures ⚠️

- [x] API key `krt_...` berentropi tinggi (2×UUIDv4), disimpan hanya sebagai hash SHA-256, prefix untuk display (`auth.rs`)
- [x] Pairing code 6 digit dibandingkan constant-time + batas percobaan/enkapsulasi (`pairing.rs`)
- [x] `atomic_write_secret_text` men-set permission `0600` di Unix dan DACL owner-only di Windows (`vault.rs`, memakai `windows-sys`)
- [x] Kegagalan restrict permission pada file secret dilaporkan sebagai error (tidak lagi di-ignore)
- [x] SQLite DB + file vault tidak terenkripsi at rest didokumentasikan sebagai accepted risk (lihat Threat model)

### A03 — Injection ✅

- [x] Semua query SQL memakai parameter (`params!`); satu-satunya `format!` adalah `PRAGMA table_info` dengan nama tabel hardcoded (`db/schema.rs`)
- [x] Tidak ada `{@html}` / `innerHTML` di frontend — Svelte escaping aktif
- [x] Mermaid `securityLevel: "strict"` + sanitasi DOMPurify sebelum render (`src/lib/mermaid.ts`)
- [x] CSP ketat: `script-src 'self'` tanpa `unsafe-eval`, `object-src 'none'`, `frame-ancestors 'none'` (`src-tauri/tauri.conf.json`)
- [x] `agent_runner` hanya men-spawn binary CLI dari allowlist adapter (`agy`, `opencode`, `claude`, `codex`) dan `git` dengan argumen statis tanpa shell injection (`src-tauri/src/agent_runner/`); prompt panjang dikirim via stdin atau temp file (`--file`) dan dibersihkan otomatis saat run selesai.
- [ ] Jika nanti link markdown dirender sebagai `<a href>`, allowlist skema `http`/`https` saja

### Agent Runner & BYOK Controls (`v0.3.0`) ✅

- [x] **Ephemeral scoped keys**: setiap run menerbitkan key `krt_` sementara dengan `is_ephemeral = 1` scoped ketat ke 1 `space_id`, otomatis di-revoke via `Drop` guard dan saat startup recovery (`auth.rs`, `agent_runner/mod.rs`).
- [x] **Process tree termination**: Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) dan Unix process group (`killpg`) mencegah sub-proses zombie saat user menekan **Stop Agent** atau menutup aplikasi (`agent_runner/process_guard.rs`).
- [x] **Secure BYOK secret store**: API key provider opsional disimpan terpisah di `<app_data_dir>/agent_secrets.json` (bukan di SQLite), ketat berbasis allowlist 5 key (`GEMINI_API_KEY`, `GOOGLE_API_KEY`, `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPENROUTER_API_KEY`), ditulis atomik dengan permission owner-only (`0600` Unix / DACL Windows), hanya mengembalikan preview ter-masking ke frontend, dan hanya mencatat nama key di `audit_log` (`agent_runner/secrets.rs`).

### A04 — Insecure Design ⚠️

- [x] Pairing butuh approval user; code expiry 5 menit; max 5 percobaan; max 10 pending; rate limit 20 request/menit (`local_api/mod.rs`, `pairing.rs`)
- [x] Limit request: body 2 MB, header/request-line dibatasi, max 32 koneksi, timeout 5s
- [x] Rate limit kegagalan autentikasi Bearer: maks 30 kegagalan / 60 detik per token (bucket hash SHA-256), lockout 30 detik + `Retry-After`; token valid lain tidak ikut terkunci (`local_api/server.rs`)
- [x] Linked folder: `file_hash` + `expected_hash` conflict guard, atomic write, delete ke recycle bin
- [x] State pairing/rate-limit in-memory (reset saat restart) — batasan yang diterima dan terdokumentasi
- [x] Risiko prompt injection dari konten workspace untuk AI agent terdokumentasi (Threat model)

### A05 — Security Misconfiguration ✅

- [x] Local API default **off** (`local_api_enabled` default `false`, `lib.rs`)
- [x] Capabilities Tauri minimal: `core:default`, window controls, `dialog:allow-open` — tanpa plugin shell (`src-tauri/capabilities/default.json`)
- [x] Window `decorations: false` dengan custom titlebar; `dragDropEnabled: false`
- [x] Header hardening Local API: `Content-Type: application/json; charset=utf-8`, `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`, `WWW-Authenticate` pada 401, dukungan `Retry-After` (`local_api/http.rs`)
- [x] `bundle.active: true` + set ikon lengkap (`32x32`, `128x128`, `128x128@2x`, `icon.icns`, `icon.ico`) di `src-tauri/tauri.conf.json`; build rilis + installer NSIS sudah diverifikasi
- [x] Devtools tidak diaktifkan di rilis (fitur `devtools` tidak ada di dependency `tauri`; release build tidak membuka devtools)
- [x] Keputusan signing/updater: auto-updater (download + install otomatis) **belum** dipakai; signing rilis dilakukan manual bila diperlukan. Pengecekan update hanya notifikasi read-only ke GitHub Releases API dan tombol di sidebar membuka halaman rilis (lihat bagian bawah)
- [x] Plugin/kapabilitas Tauri tidak bertambah untuk update check: request HTTP dilakukan di Rust (`reqwest` + OS TLS) dan URL dibuka lewat command tervalidasi (`open_release_page_cmd`), bukan plugin shell/opener di frontend

### A06 — Vulnerable & Outdated Components ⚠️

- [x] `Cargo.lock` dan `package-lock.json` tersedia; dependency Rust minim
- [x] CI (`.github/workflows/ci.yml`) menjalankan `npm run check`, `npm run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm audit --omit=dev --audit-level=high`, dan `cargo audit`
- [x] Dependency tarball tak terpakai `kurobar-ui` dihapus dari `package.json`/lockfile; supply-chain surface dikecilkan
- [x] `.github/dependabot.yml` aktif untuk npm, cargo (`/src-tauri`), dan GitHub Actions (update mingguan/bulanan, grouped)
- [ ] Rutin tinjau PR Dependabot/CI audit dan update Tauri, Mermaid, DOMPurify, rusqlite

### A07 — Identification & Authentication Failures ⚠️

- [x] API key punya expiry, revoke, `last_used_at`
- [x] Verifikasi key tiap HTTP request dan tiap pemakaian CLI dengan `--api-key`
- [x] Pairing: constant-time compare, attempt limit, key hanya dikeluarkan sekali (`exchanged`)
- [x] Rate limit/backoff untuk tebakan key invalid di Local API (loopback-only, entropy key tinggi; limiter per-token)
- [x] Response HTTP memakai pesan auth generik `invalid or expired API key`; alasan detail hanya di audit log; auth header error dibedakan (`missing_auth`, `unsupported_auth_scheme`, `empty_auth_token`) dengan `WWW-Authenticate: Bearer`
- [x] `app_name` pairing disanitasi: trim, buang karakter kontrol, collapse whitespace, maks 64 karakter (`pairing.rs`)

### A08 — Software & Data Integrity Failures ⚠️

- [x] Atomic write via temp file + rename (`vault.rs`)
- [x] Canonical board JSON (sorted keys, pretty, trailing newline) untuk linked folder agar Git-friendly
- [x] Rekonsiliasi berbasis mtime + hash
- [x] `file_hash` memakai SHA-256 (64 hex) untuk hash baru; hash legacy FNV-1a 16-hex masih diverifikasi via `vault::stored_hash_matches` dan ter-upgrade saat save/sync berikutnya
- [x] Path jail strict: setiap komponen path dicek `symlink_metadata` dan symlink ditolak (`resolve_jailed_path`), semua linked-folder write memakai `atomic_write_jailed` (revalidasi sebelum create/write/rename, temp file `create_new`), folder creation via `create_jailed_dir_all`, read linked file via `read_file_nofollow` (`O_NOFOLLOW` di Unix)
- [ ] TOCTOU residual antar validasi dan operasi file (cap-std/dirfd belum dipakai; risiko lokal rendah, opsi 4b terdokumentasi di rencana)
- [ ] Belum ada signing/auto-updater penuh (keputusan: belum dipakai; signing manual bila diperlukan). Update check hanya notifikasi tanpa download/install otomatis

### A09 — Security Logging & Monitoring ✅

- [x] `last_used_at` per API key; error Local API ke stderr
- [x] Tabel `audit_log` persisten (idempotent migration di `db/schema.rs`) dengan modul `db/audit.rs`
- [x] Operasi mutasi agent/API dicatat di `agent_ops.rs` (`ok`/`denied`/`error`, actor key/local, space, object)
- [x] Event pairing (`pairing.request`, `pairing.approve`, `pairing.reject`, `pairing.exchange`), auth (`auth.fail`, `auth.rate_limited`), manajemen key (`apikey.create/revoke/delete`), dan Local API (`local_api.enable/disable`) tercatat
- [x] Pagination cursor `(ts, id)` yang aman untuk entri dengan detik sama; filter `action_prefix` dan `result` (`list_audit_log_cmd`)
- [x] Export audit log JSON/CSV (`export_audit_log_cmd`, escaping RFC 4180)
- [x] Retensi: 30 hari dan maksimum 5000 baris (prune otomatis saat insert)
- [x] Tidak ada token/secret yang disimpan di detail audit; auth failure hanya menyimpan alasan kegagalan
- [x] UI **Settings → Audit log** menampilkan audit log terbaru dengan filter, Load more, Export JSON/CSV, Refresh/Clear (`features/settings/tabs/AuditLogTab.svelte`)

### A10 — SSRF ✅

- [x] Tidak ada outbound HTTP dari input user dan tidak ada URL fetch dari input user. Satu-satunya request keluar adalah cek versi read-only ke endpoint tetap `https://api.github.com/repos/ghifarizuhir/karsabase/releases/latest` (`src-tauri/src/update_check.rs`): timeout 4s connect / 8s total, maksimal 1×/24 jam (cache di tabel `settings` key `update_check`), hanya mengirim header standar (`User-Agent: karsabase/<versi>`, `Accept`, `X-GitHub-Api-Version`), tanpa data workspace/identitas; gagal/offline = diam
- [x] URL yang dibuka untuk tombol update dibatasi allowlist prefix `https://github.com/ghifarizuhir/karsabase/releases/` dan karakter ASCII printable; URL dari response API yang tidak lolos diganti ke `https://github.com/ghifarizuhir/karsabase/releases/latest`; tidak ada download/eksekusi otomatis
- [x] Frontend tidak memuat resource remote (`index.html`, `app.css` bersih; CSP `connect-src 'self' ipc: http://ipc.localhost` tidak diubah, fetch update terjadi di Rust bukan webview)
- [x] Local API hanya loopback
- [ ] Jika nanti ada fitur import URL/preview bookmark: allowlist skema, blok IP private/link-local/metadata

## Verifikasi cepat

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
npm audit --omit=dev --audit-level=high
cargo install cargo-audit --locked && cargo audit --file src-tauri/Cargo.lock
```

Manual (dengan Local API aktif di port default):

```bash
# Host tidak valid -> 403
curl -i -H "Host: evil.example" http://127.0.0.1:31019/v1/health

# Tanpa Authorization -> 401
curl -i http://127.0.0.1:31019/v1/spaces

# Response memiliki X-Content-Type-Options: nosniff dan Cache-Control: no-store
# Setelah 30 kegagalan auth -> 429 dengan Retry-After
# Key read-only mencoba write -> 403, tercatat sebagai "denied" di audit log
curl -i -X POST -H "Authorization: Bearer krt_..." \
  -H "Content-Type: application/json" \
  -d '{"title":"x"}' http://127.0.0.1:31019/v1/spaces/<space_id>/documents
```

## Checklist rilis Tauri (sebelum distribusi)

- [x] `bundle.active: true`, ikon lengkap, dan target bundle (`"all"`) terpasang di `src-tauri/tauri.conf.json`
- [x] Build rilis `npm run tauri build -- --no-bundle` dan installer Windows (`--bundles nsis`) sukses (v0.2.0: `karsabase_0.2.0_x64-setup.exe` + `karsabase-cli.exe`)
- [x] Devtools tidak diaktifkan (fitur `devtools` tidak masuk dependency; release build default menonaktifkannya)
- [ ] Tentukan signing/updater penuh bila suatu saat auto-update (download + install otomatis) dipakai; saat ini hanya update check notifikasi dan signing rilis manual
- [x] Verifikasi ulang CSP (`script-src 'self'`, tanpa `unsafe-eval`) setelah perubahan frontend
- [x] Jalankan seluruh verifikasi cepat di atas pada commit rilis (npm check/test/build, cargo fmt/clippy/test, npm audit: 0 vulnerabilities; cargo audit dijalankan di CI)

## Keputusan signing/updater

- Auto-updater penuh (download + install otomatis) belum digunakan: tidak ada `tauri-plugin-updater`, `createUpdaterArtifacts`, atau public key updater di repo.
- Pengecekan update bersifat **notifikasi saja**: command Rust `check_for_update_cmd` (`src-tauri/src/update_check.rs`) memanggil `https://api.github.com/repos/ghifarizuhir/karsabase/releases/latest` maksimal sekali per 24 jam (cache di tabel `settings`, key `update_check`), membandingkan versi semver dengan versi aplikasi, lalu UI menampilkan tombol **Update available** di bawah sidebar hanya jika versi rilis lebih baru. Tombol memanggil `open_release_page_cmd` yang memvalidasi URL terhadap allowlist dan membuka halaman rilis GitHub di browser default. Tidak ada download atau eksekusi kode otomatis.
- Rilis saat ini berupa build/installer manual. Bila signing code (Windows Authenticode) atau auto-updater penuh ditambahkan nanti, lakukan sebagai perubahan terpisah dengan manajemen kunci yang aman.

## Prioritas perbaikan berikutnya

1. Monitor hasil `npm audit`/`cargo audit`/Dependabot di CI dan update dependency berkala (A06).
2. Pertimbangkan migrasi path jail ke `cap-std`/dirfd untuk menutup TOCTOU residual bila threat model mencakup penyerang lokal aktif (A08).
3. Saat menambahkan link markdown clickable atau fitur import URL, terapkan allowlist skema `http`/`https` dan guard SSRF (A03/A10).
