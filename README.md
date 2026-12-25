# RIM Command Runner

Aplikasi desktop Windows portabel untuk menjalankan command terdaftar pada server RHEL via SSH, dengan penyimpanan lokal SQLite dan evidence TXT.

## Menjalankan

- Jalankan `rim-command-runner.exe` langsung dari folder aplikasi; tidak memerlukan installer atau database server.
- Folder `data/`, `evidence/`, dan `logs/` dibuat otomatis di lokasi executable.
- Database: `data/rim-runner.db`. Backup otomatis dibuat sebelum migrasi skema.

## Master Password & Credential

- Saat pertama kali dijalankan, aplikasi meminta pembuatan **master password** (minimal 8 karakter).
- Master password digunakan untuk menurunkan kunci enkripsi dengan **Argon2id** (19 MiB, t=2, p=1) dan mengenkripsi password SSH dengan **AES-256-GCM** (nonce unik per operasi).
- Salt verifier, nonce, dan ciphertext disimpan di tabel `credential_meta`; **master password dan kunci enkripsi tidak pernah disimpan**.
- Password SSH tidak pernah ditulis ke database sebagai plaintext, console log, atau evidence.
- Aplikasi selalu mulai dalam kondisi **terkunci**; masukkan master password untuk membuka credential store, atau tekan **Lock** untuk menguncinya kembali.
- Dekripsi credential dilakukan hanya saat diperlukan (tombol **Lihat Password** / **Isi dari Vault**, dan saat eksekusi SSH pada fase berikutnya).

### Keterbatasan Pemulihan

**Master password tidak dapat direset atau dipulihkan.** Karena kunci enkripsi diturunkan langsung dari master password dan tidak ada backup kunci atau mekanisme DPAPI, jika master password hilang maka seluruh credential SSH yang tersimpan **tidak dapat didekripsi lagi**. Satu-satunya pemulihan adalah menghapus `data/rim-runner.db` dan mengulang first-run setup lalu memasukkan ulang server dan credential. Konfigurasi server/command memang dapat dicadangkan, tetapi credential tetap terikat pada master password yang sama.

## Build & Test

```powershell
$env:PATH = "C:\msys64\mingw64\bin;C:\Users\mtio\.cargo\bin;" + $env:PATH
cargo check --all-targets
cargo clippy --all-targets
cargo test
cargo build --release
```

Toolchain yang teruji pada mesin pengembangan: `1.100.1-x86_64-pc-windows-gnu`.

Build GNU memerlukan `dlltool.exe`, `as.exe`, dan `gcc.exe` dari
`mingw-w64-x86_64-binutils` + `mingw-w64-x86_64-gcc` (MSYS2) karena
`dlltool.exe` bawaan rustup tidak menyertakan assembler `as.exe`.
`build.rs` menanamkan `assets/app-icon.ico` ke resource EXE bila
`windres.exe` (GNU) atau `rc.exe` (MSVC) tersedia.

Release portable: `dist/RIM-Command-Runner/` dan
`dist/RIM-Command-Runner-v1.0.0.zip`, dengan checksum di
`dist/RIM-Command-Runner-SHA256.txt`.
