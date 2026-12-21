# karsabase Local HTTP API

Local API untuk agent/AI mengakses workspace karsabase lewat HTTP loopback.
Default: `http://127.0.0.1:31019` (harus diaktifkan dulu di **Settings → AI & Integrations**).

> **Indeks mesin:** `GET /v1` (tanpa auth) mengembalikan manifest lengkap JSON.
> Untuk discovery hemat token, gunakan `GET /v1?format=compact` (atau header `Accept: text/plain`).

## Aturan klien

- **Bukan untuk browser.** Semua request yang membawa header `Origin` ditolak
  `403 origin_not_allowed` (termasuk `Origin: null` atau `tauri://localhost`).
  Panggil dari terminal, CLI, atau agent non-browser tanpa header `Origin`.
- **Host header** harus `127.0.0.1:<port>`, `localhost:<port>`, atau `[::1]:<port>`.
- **Local loopback saja**, HTTP tanpa TLS.
- **Timestamp** (`created_at`, `updated_at`, `expires_at`) adalah Unix epoch **detik**.
- **ID** adalah UUID; input dinormalisasi ke lowercase. UUID invalid → `400 invalid_uuid`.
- **`folder_path: ""`** berarti root space; **`file_rel_path: null`** berarti object
  tidak ter-link ke file disk.
- **Title** bisa kosong untuk object untitled (misal bookmark); cek
  `property_values`/`blocks` di detail object.

## Authentication & pairing

Endpoint publik: `GET /v1`, `GET /v1/health`, `POST /v1/pair/request`,
`POST /v1/pair/exchange`. Endpoint lain butuh header:

```
Authorization: Bearer krt_<...>
```

### Alur pairing

```bash
# 1. Agent meminta pairing
curl -s -X POST http://127.0.0.1:31019/v1/pair/request \
  -H "Content-Type: application/json" \
  -d '{"app_name":"My Agent"}'
# -> 201 {"request_id":"...","expires_at":...,"message":"..."}

# 2. User approve request di karsabase Settings -> AI & Integrations dan kirim 6-digit code

# 3. Agent menukar request_id + code menjadi API key
curl -s -X POST http://127.0.0.1:31019/v1/pair/exchange \
  -H "Content-Type: application/json" \
  -d '{"request_id":"<id>","code":"123456"}'
# -> 200 {"api_key":"krt_...","key":{...}}
# -> 202 {"status":"pending"} bila belum di-approve
```

Contoh JS (`fetch`):

```js
const res = await fetch("http://127.0.0.1:31019/v1/spaces", {
  headers: { Authorization: `Bearer ${key}` },
});
const { spaces } = await res.json();
```

Key memiliki scope `read` atau `read_write` dan daftar `allowed_space_ids`
(`["*"]` = semua space). Key read-only yang mencoba mutasi mendapat `403`.

## Endpoints

| Method | Path | Auth | Ringkasan |
|---|---|---|---|
| GET | `/v1` | none | Manifest/indeks API |
| GET | `/v1/health` | none | Health + versi + `auth`/`docs` |
| POST | `/v1/pair/request` | none | Mulai pairing |
| POST | `/v1/pair/exchange` | none | Tukar code dengan API key |
| GET | `/v1/spaces` | bearer | Daftar space yang bisa diakses |
| GET | `/v1/spaces/{space_id}/types` | bearer | Daftar object type (`id,key,name,icon,layout`) |
| GET | `/v1/spaces/{space_id}/schema` | bearer | Skema lengkap space (`object_types` + `properties` + opsi) |
| GET | `/v1/spaces/{space_id}/objects` | bearer | List object + filter + pagination |
| GET | `/v1/spaces/{space_id}/search` | bearer | Full-text search |
| POST | `/v1/spaces/{space_id}/documents` | bearer + write | Buat dokumen |
| POST | `/v1/spaces/{space_id}/boards` | bearer + write | Buat board |
| GET | `/v1/objects/{object_id}` | bearer | Detail object + markdown/blocks/properties |
| PATCH | `/v1/objects/{object_id}` | bearer + write | Update title/folder/markdown |
| DELETE | `/v1/objects/{object_id}` | bearer + write | Hapus/recycle object |
| GET | `/v1/boards/{object_id}` | bearer | Ringkasan board (harus object layout board) |
| POST | `/v1/boards/{object_id}/mutate` | bearer + write | Terapkan `ops` ke board |

`HEAD` didukung untuk endpoint `GET` (tanpa body). Method salah pada path yang
dikenal → `405 method_not_allowed` + header `Allow`. Path tidak dikenal → `404 route_not_found`.

### `GET /v1/spaces/{space_id}/objects`

Query parameter (semua opsional):

- `kind`: `all` (default), `board`, `doc` — nilai lain → `400 invalid_query`.
- `folder_path`: exact match (`""` = root).
- `type_key`: exact match (contoh `page`, `board`, `bookmark`).
- `type_id`: UUID object type.
- `limit`: integer `1..500` (default `100`).
- `offset`: integer `>= 0` (default `0`).

Respons:

```json
{
  "objects": [
    {
      "id": "uuid",
      "object_id": "uuid",
      "space_id": "uuid",
      "type_id": "uuid",
      "type_key": "page",
      "type_name": "Page",
      "title": "Welcome",
      "icon": "page",
      "layout": "document",
      "folder_path": "",
      "file_rel_path": null,
      "is_archived": false,
      "created_at": 1797690936,
      "updated_at": 1797690936
    }
  ],
  "total": 1,
  "limit": 100,
  "offset": 0,
  "has_more": false
}
```

Space yang tidak ada → `404 space_not_found` (bukan `200 []`).

### `GET /v1/spaces/{space_id}/search`

Query:

- `q` **wajib** dan tidak boleh kosong → `400 missing_query` bila kosong/hilang.
  Untuk daftar terbaru gunakan `/v1/spaces/{space_id}/objects`.
- `limit`: integer `1..50` (default `20`); invalid → `400 invalid_limit`.

Respons:

```json
{
  "results": [
    {
      "id": "uuid",
      "object_id": "uuid",
      "space_id": "uuid",
      "title": "Canvas Boards & Linked Folders",
      "type_id": "uuid",
      "type_key": "page",
      "type_name": "Page",
      "layout": "document",
      "icon": "board",
      "folder_path": "Getting Started",
      "snippet": "…[Board]…",
      "updated_at": 1797690939
    }
  ],
  "limit": 20,
  "has_more": false,
  "query": "board"
}
```

Snippet memakai penanda `[kata]` untuk highlight dan `…` untuk elipsis.

### `GET /v1/objects/{object_id}`

Secara default mengembalikan respons **compact** agar hemat token:
`object` (termasuk `type_key`, `type_name`, `layout`, dan `file_path` absolut bila
berada di Sync Folder space), `markdown`, `properties` (`key → value`), dan `file_hash`.

Opsi query:
- `?view=full` — sertakan semua field tambahan (`body_markdown`, `frontmatter_raw`, `has_frontmatter`, `blocks`, `property_values`, `backlinks`, `file_mtime_ms`).
- `?include=blocks,property_values,backlinks` — pilih field tambahan tertentu saja.
- `?format=markdown` (atau `Accept: text/markdown`) — kembalikan body `text/markdown; charset=utf-8` murni tanpa JSON wrapper, disertai header `X-Karsabase-Object-Id`, `X-Karsabase-Title`, `X-Karsabase-Hash`, dan `X-Karsabase-File-Path`.

### `POST /v1/spaces/{space_id}/documents`

Body: `{"title":"Wajib","folder_path":"opsional","markdown":"opsional","type_key":"opsional (default page)","properties":{"status":"Todo"}}` → `201`
dengan `{"object": {... + type metadata + file_path + properties}}`.

### `PATCH /v1/objects/{object_id}`

Mendukung dua mode:
1. **JSON** (`title`, `folder_path`, `type_key`, `properties` dengan `null` untuk hapus, `expected_hash`), plus salah satu dari:
   - `markdown` — ganti seluruh isi dokumen.
   - `edits` — array `[{"old_text":"...","new_text":"...","replace_all":false}]` untuk patch lokal hemat token (`409 edit_not_found` / `409 edit_ambiguous`).
   - `append_markdown` — tempel konten di akhir dokumen tanpa kirim ulang seluruh isi.
2. **Raw Markdown** (`Content-Type: text/markdown`) — body request langsung berupa Markdown murni (tanpa JSON escaping). Header opsional `If-Match: <file_hash>` berlaku sebagai `expected_hash`.

`expected_hash` / `If-Match` yang tidak cocok → `409 hash_conflict`.
Menggabungkan `markdown` dengan `edits` atau `append_markdown` → `400 conflicting_edit_fields`.

### `GET /v1/boards/{object_id}`

Hanya untuk object dengan `layout: "board"`. Object non-board →
`400 not_a_board` dengan pesan layout aktual.

Respons memuat `id`, `object_id`, `layout: "board"`, `title`, dan `summary`
(`schema_version`, `cards`, `groups`, `object_refs`, `edges`, `stroke_count`,
`other_count`). Ringkasan tidak menyertakan titik-titik mentah freehand stroke.

### `POST /v1/boards/{object_id}/mutate`

Body: `{"ops":[...]}`. `ops` adalah array `BoardMutationOp`
(`add_card`, `add_group`, `add_ref`, `connect`, `update_el`, `remove_el`) — lihat
`src-tauri/src/board_ops.rs` untuk field lengkap. `ops` hilang →
`400 missing_ops`; bentuk salah → `400 invalid_ops`.

Contoh: `{"ops":[{"op":"add_card","text":"Hello"}]}`.

## Format error

Semua error berisi minimal string `error`, ditambah `code` (stabil) dan `hint`
opsional:

```json
{
  "error": "object '...' is not a board (layout: document)",
  "code": "not_a_board",
  "hint": "use GET /v1/objects/:id to read document objects"
}
```

Kode umum: `invalid_uuid`, `space_not_found`, `object_not_found`, `not_a_board`,
`unknown_type`, `invalid_type`, `unknown_property`, `invalid_property_value`,
`recycle_bin_unavailable`,
`invalid_query`, `invalid_limit`, `missing_query`, `missing_title`,
`invalid_json`, `missing_ops`, `invalid_ops`, `missing_auth`,
`unsupported_auth_scheme`, `empty_auth_token`, `invalid_api_key`,
`rate_limited`, `route_not_found`, `method_not_allowed`, `origin_not_allowed`,
`invalid_host`, `internal_error`.

Error internal (500) tidak membocorkan detail database; detail hanya ditulis ke
stderr server.

## Rate limit & keamanan

- Pairing request: 20 request/menit, maksimal 10 pending, code kedaluwarsa 5 menit,
  maksimal 5 percobaan per request.
- Auth gagal: 30 kegagalan per token per 60 detik → lockout 30 detik untuk token
  tersebut dengan header `Retry-After` (token lain tidak ikut terkunci).
- Respons memiliki `Content-Type: application/json; charset=utf-8`,
  `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`.
- Respons `401` menyertakan `WWW-Authenticate: Bearer`.
- Request ber-`Origin` → `403 origin_not_allowed`; `Host` tidak valid → `403 invalid_host`.
