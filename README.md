# AISemut Agentic

Aplikasi desktop Linux berisi browser dan agent AI. Agent bisa membuka web, membaca halaman, mengisi form, mengelola file, dan menjalankan tugas atas perintah pengguna.

[English](README.en.md)

## Fitur utama

- **Browser dengan tab** dan panel agent di sampingnya.
- **Tiga tata letak panel**: Side (panel di kanan), Split (50/50 agent dan browser), dan Full Tab (agent memenuhi layar).
- **Kartu Ringkasan Hasil** untuk jawaban akhir, lengkap dengan sumber dan pilihan tampilan Luas atau Ringkas.
- **Panel token dan strip live** yang menampilkan pemakaian token selama agent bekerja.
- **Agent CLI lokal** seperti Claude Code atau Codex, bisa dipilih sebagai model dari halaman CLI Agents.
- **Izin sebelum aksi penting**, sandbox, dan penyimpanan kunci API terpisah dari pengaturan.

## Instalasi

Unduh installer dari halaman [Releases](https://github.com/AISemut-DigitalProd/Agentic/releases/latest), lalu pilih sesuai distro:

| Distro | Berkas | Cara pasang |
|---|---|---|
| Ubuntu, Debian, Mint | `.deb` | `sudo apt install ./AISemut.Agentic_*.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./AISemut.Agentic-*.rpm` |
| Distro lain | `.AppImage` | `chmod +x AISemut*.AppImage` lalu jalankan |

Setelah terpasang, buka **AISemut Agentic** dari menu aplikasi atau jalankan `aisemut-agentic`. Cocokkan berkas unduhan dengan `SHA256SUMS` di halaman rilis.

Perintah terminal `agentic` tersedia terpisah sebagai `agentic-cli-*-linux-x86_64.tar.gz`.

## Membangun dari kode sumber

### Kebutuhan

- Linux. Sudah diuji di Ubuntu.
- Rust versi stable. Pasang lewat [rustup](https://rustup.rs).
- Library sistem untuk Tauri dan WebKitGTK. Di Ubuntu:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libssl-dev librsvg2-dev
```

### Menjalankan

Semua perintah dijalankan dari folder proyek ini.

#### Mode dev, untuk mencoba

```bash
cargo run -p app
```

Build-nya cepat, tapi aplikasinya lebih lambat. Cocok untuk tes sendiri.

#### Membuat installer

```bash
cargo install tauri-cli --version "^2" --locked
cd app && cargo tauri build
```

Build pertama bisa makan belasan menit. Installer `.deb`, `.rpm`, dan `.AppImage` ada di `target/release/bundle/`, dan binarinya di `target/release/aisemut-agentic`.

## Pemakaian pertama

1. Buka aplikasinya.
2. Buka sidebar lewat tombol ☰ di kiri header (di layout Full sidebar sudah tampil), lalu pilih **Pengaturan**.
3. Pilih layanan di **Penyedia** (OpenRouter, OpenAI, Groq, Ollama, dan lainnya) agar URL model terisi otomatis, atau pilih Custom dan isi sendiri. Isi ID model dan kunci API, klik **Tes koneksi** sampai berhasil, lalu simpan.
4. Ketik tugas di kotak chat agent.

Halaman **CLI Agents** di sidebar menyediakan 21 entri yang sama dengan Browser Slancar. Cari agent, klik **Check command** untuk memeriksa apakah executable tersedia, lalu centang agent dan klik **Save**. Pilih agent tersebut di pemilih model untuk memakainya di chat.

ChatGPT, Inception, DeepSeek, dan OpenRouter memerlukan executable pembungkus yang ditentukan di kolom **Command**. Executable tersebut menerima prompt sebagai argumen terakhir dan mengirim jawaban ke stdout. Ollama memakai model `llama3.2` secara default. Untuk menggantinya atau memilih model LM Studio, masukkan ID model sebagai nilai pertama dalam **Extra arguments**. Gunakan `lms ls` untuk melihat ID model yang tersedia di LM Studio.

## Tempat data disimpan

| Isi | Lokasi |
|---|---|
| Pengaturan (`settings.json`) dan kunci API (`secrets.json`) | `~/.config/aisemut-agentic/` |
| Riwayat chat, workspace, artefak, dan log | `~/.local/share/aisemut-agentic/` |

Jangan bagikan `secrets.json` ke siapa pun.

## Privasi

AISemut Agentic tidak mengirim telemetri atau data analitik. Isi percakapan dan halaman yang dibaca agent hanya dikirim ke penyedia model yang Anda pilih sendiri di Pengaturan. Beberapa fitur menghubungi layanan luar hanya saat fitur itu dipakai:

| Fitur | Layanan |
|---|---|
| Pencarian web oleh agent | DuckDuckGo |
| Katalog model | models.dev |
| Cek pembaruan dan pasang skill | GitHub |
| Cek keamanan server MCP | OSV (api.osv.dev) |
| Gateway Telegram, pembuatan gambar | Layanan yang Anda isi kuncinya sendiri |

## CLI tanpa tampilan

Selain aplikasi desktop, ada perintah `agentic` untuk dipakai dari terminal:

```bash
cargo run -p agentic-cli -- run "tugas yang ingin dikerjakan"
```

| Perintah | Kegunaan |
|---|---|
| `agentic run [--yes] <tugas>` | Menjalankan satu tugas |
| `agentic serve [--port N] [--host ADDR] [--token-file PATH] [--yes]` | Menjalankan agent sebagai server HTTP |
| `agentic mcp [--yes]` | Menjalankan agent sebagai server MCP |
| `agentic export-trajectory (--session <id> \| --all) --out <path> [--force] [--screenshots] [--message-images]` | Mengekspor jejak sesi |
| `agentic doctor` | Memeriksa pengaturan dan koneksi. Pemeriksaan koneksi browser dilewati karena browser hanya ada di aplikasi desktop |
| `agentic --version` | Menampilkan versi |

Opsi yang tersedia:

| Opsi | Berlaku di | Kegunaan |
|---|---|---|
| `--yes` | `run`, `serve`, `mcp` | Menyetujui otomatis semua permintaan izin dari agent. Tanpa opsi ini, aksi yang butuh izin ditolak |
| `--token-file PATH` | `serve` | Membaca token API dari berkas, sebagai ganti variabel lingkungan `AGENTIC_API_TOKEN`. Berkas dipakai lebih dulu bila keduanya ada |
| `--all` | `export-trajectory` | Mengekspor semua sesi. Pilih salah satu: `--all` atau `--session <id>` |
| `--force` | `export-trajectory` | Menimpa berkas keluaran bila sudah ada. Tanpa opsi ini, ekspor ditolak |
| `--screenshots` | `export-trajectory` | Menyertakan tangkapan layar dari rekaman langkah di ekspor |
| `--message-images` | `export-trajectory` | Menyertakan gambar yang ada di pesan percakapan |

Server `agentic serve` memakai HTTP biasa tanpa enkripsi. Biarkan di `127.0.0.1` (bawaan). Bila `--host` bukan loopback, token API terkirim sebagai teks biasa dan peringatan tampil di stderr, juga saat memakai `--yes`. Aksesnya lewat terowongan SSH, atau pasang reverse proxy dengan TLS di depannya.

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

## Kontribusi dan keamanan

- Panduan kontribusi: [CONTRIBUTING.md](CONTRIBUTING.md)
- Melaporkan celah keamanan: [SECURITY.md](SECURITY.md)
- Riwayat perubahan: [CHANGELOG.md](CHANGELOG.md)

## Lisensi

Apache License 2.0. Lihat [LICENSE](LICENSE).
