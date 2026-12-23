# AISemut Agentic

Aplikasi desktop Linux berisi browser dan agent AI. Agent bisa membuka web, membaca halaman, mengisi form, mengelola file, dan menjalankan tugas atas perintah pengguna.

## Fitur utama

- **Browser dengan tab** dan panel agent di sampingnya.
- **Tiga tata letak panel**: Side (panel di kanan), Split (50/50 agent dan browser), dan Full Tab (agent memenuhi layar).
- **Kartu Ringkasan Hasil** untuk jawaban akhir, lengkap dengan sumber dan pilihan tampilan Luas atau Ringkas.
- **Panel token dan strip live** yang menampilkan pemakaian token selama agent bekerja.
- **Agent CLI lokal** seperti Claude Code atau Codex, bisa dipilih sebagai model dari halaman CLI Agents.
- **Izin sebelum aksi penting**, sandbox, dan penyimpanan kunci API terpisah dari pengaturan.

## Kebutuhan

- Linux. Sudah diuji di Ubuntu.
- Rust versi stable. Pasang lewat [rustup](https://rustup.rs).
- Library sistem untuk Tauri dan WebKitGTK. Di Ubuntu:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libssl-dev librsvg2-dev
```

## Menjalankan

Semua perintah dijalankan dari folder proyek ini.

### Mode dev, untuk mencoba

```bash
cargo run -p app
```

Build-nya cepat, tapi aplikasinya lebih lambat. Cocok untuk tes sendiri.

### Mode release, untuk dikirim

```bash
cargo build --release -p app
```

Build pertama bisa makan belasan menit. Hasilnya ada di `target/release/app` dan dijalankan dengan:

```bash
./target/release/app
```

Fiturnya sama dengan mode dev, hanya lebih cepat dan lebih kecil.

## Pemakaian pertama

1. Buka aplikasinya.
2. Buka sidebar lewat tombol ☰ di kiri header (di layout Full sidebar sudah tampil), lalu pilih **Pengaturan**.
3. Isi URL model, nama model, dan kunci API. Klik **Tes koneksi** sampai berhasil, lalu simpan.
4. Ketik tugas di kotak chat agent.

Untuk memakai agent CLI, pilih **CLI Agents** di sidebar. Centang agent yang terpasang, klik **Test**, lalu pilih modelnya di pemilih model.

## Tempat data disimpan

| Isi | Lokasi |
|---|---|
| Pengaturan (`settings.json`) dan kunci API (`secrets.json`) | `~/.config/aisemut-agentic/` |
| Riwayat chat, workspace, artefak, dan log | `~/.local/share/aisemut-agentic/` |

Jangan bagikan `secrets.json` ke siapa pun.

## CLI tanpa tampilan

Selain aplikasi desktop, ada perintah `agentic` untuk dipakai dari terminal:

```bash
cargo run -p agentic-cli -- run "tugas yang ingin dikerjakan"
```

| Perintah | Kegunaan |
|---|---|
| `agentic run [--yes] <tugas>` | Menjalankan satu tugas |
| `agentic serve [--port N] [--host ADDR]` | Menjalankan agent sebagai server HTTP |
| `agentic mcp` | Menjalankan agent sebagai server MCP |
| `agentic export-trajectory --session <id> --out <path>` | Mengekspor jejak sesi |
| `agentic doctor` | Memeriksa pengaturan dan koneksi |

## Untuk pengembang

| Perintah | Kegunaan |
|---|---|
| `cargo test` | Menjalankan semua tes |
| `./scripts/check.sh` | Mengecek aturan kode: batas 200 baris dan tanpa komentar |
| `./scripts/selftest.sh` | Menjalankan uji mandiri aplikasi |

Struktur folder:

| Folder | Isi |
|---|---|
| `app/` | Aplikasi desktop Tauri, dengan UI di `app/ui/` |
| `crates/agentic-core/` | Inti agent: model, tool, izin, dan pengaturan |
| `crates/agentic-linux/` | Integrasi khusus Linux |
| `crates/agentic-cli/` | Perintah `agentic` untuk terminal |
| `docs/` | Rencana dan catatan pengembangan |
