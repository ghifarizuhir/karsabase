---
title: "Demo Import Markdown karsabase"
type: "Page"
tags: ["demo", "markdown", "import"]
status: "Ready"
---

# Heading 1 — Ringkasan Dokumen

Ini adalah dokumen contoh untuk menguji fitur import `.md` di **karsabase**. Di dalamnya terdapat variasi *heading*, paragraf dengan `inline code`, daftar poin, daftar bernomor, checklist, kutipan, blok kode, garis pemisah, dan tabel Markdown.

## Heading 2 — Daftar Poin & Daftar Bernomor

Berikut contoh bullet list yang sudah dikenali sebagai block native:

- Local-first storage dengan SQLite (`rusqlite` bundled)
- Frontend ringan dengan Svelte 5 + TypeScript
- Pencarian instan menggunakan FTS5 (`Ctrl+K`)

Berikut contoh numbered list (untuk mengecek hasil import saat ini):

1. Klik tombol Import di rail kiri bawah atau di header sidebar.
2. Pilih file `karsabase-import-demo.md` dari folder `samples/`.
3. Periksa bagaimana setiap elemen dirender di editor block karsabase.

### Heading 3 — Checklist (Todo)

- [x] Membangun skema SQLite dan CRUD object
- [x] Menambahkan block editor dengan `/` slash command dan `@` mention
- [ ] Menambahkan dukungan native block untuk tabel Markdown
- [ ] Menambahkan dukungan native block untuk numbered list

---

## Heading 2 — Kutipan & Blok Kode

> "Knowledge workspace yang baik terasa cepat, tenang, dan tetap sepenuhnya milikmu secara lokal."

Contoh blok kode TypeScript:

```ts
interface WorkspaceObject {
  id: string;
  title: string;
  type_id: string;
  updated_at: string;
}

export function formatLabel(obj: WorkspaceObject): string {
  return `${obj.title} (${obj.type_id})`;
}
```

Contoh blok kode Rust:

```rust
pub fn greet_workspace(name: &str) -> String {
    format!("Selamat datang di {}", name)
}
```

Contoh perintah Bash / SQL / Diff:

```bash
$ npm.cmd run check && npm.cmd run build
cargo test --manifest-path src-tauri/Cargo.toml --quiet
```

```sql
SELECT id, title, updated_at
FROM objects
WHERE is_archived = 0
ORDER BY updated_at DESC
LIMIT 10;
```

```diff
@@ -1,3 +1,4 @@
-const highlight = false;
+const highlight = true;
+const theme = "tokyo-night";
```

---

## Heading 2 — Tabel Perbandingan Fitur

| Fitur | Status Saat Ini | Catatan |
| --- | --- | --- |
| Heading 1–3 (`#`, `##`, `###`) | Native Block | Otomatis dikonversi ke `heading_1`, `heading_2`, `heading_3` |
| Bullet List (`-`, `*`) | Native Block | Otomatis dikonversi ke `bullet_list` |
| Checklist (`- [ ]`, `- [x]`) | Native Block | Otomatis dikonversi ke `todo` dengan status `checked` |
| Quote (`>`) | Native Block | Otomatis dikonversi ke `quote` |
| Fenced Code Block (```` ``` ````) | Native Block | Menyimpan atribut bahasa (`language`) |
| Divider (`---`) | Native Block | Otomatis dikonversi ke `divider` |
| Markdown Table (`\| ... \|`) | Native Block | Otomatis dikonversi ke `table` interaktif (+ indeks FTS5) |
| Numbered List (`1. ...`) | Native Block | Otomatis dikonversi ke `numbered_list` berurutan |
| Inline Formatting (`**bold**`, `*italic*`, `` `code` ``, `~~strike~~`) | Native Preview | Di-render otomatis saat blok/sel tidak sedang diedit |

### Heading 3 — Catatan Akhir

Silakan edit hasil import langsung di karsabase, lalu coba juga tombol **Export .md** untuk membandingkan struktur Markdown keluarannya.
