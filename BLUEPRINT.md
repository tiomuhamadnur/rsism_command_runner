# RIM Command Runner --- BLUEPRINT

**Dokumen:** BLUEPRINT.md\
**Produk:** RIM Command Runner\
**Jenis:** Windows Desktop Application --- Portable EXE\
**Status:** Implementation Blueprint\
**Versi:** 1.0

------------------------------------------------------------------------

## 1. Ringkasan Produk

RIM Command Runner adalah aplikasi desktop Windows untuk mengelola dan
mengeksekusi command pada beberapa server Red Hat Enterprise Linux
(RHEL) melalui SSH.

Aplikasi ditujukan untuk operasional internal. Pengguna dapat menyimpan
konfigurasi koneksi server, mendefinisikan command khusus untuk setiap
server, memilih command melalui checkbox, menjalankan command secara
berurutan, memantau hasilnya melalui console UI, dan menyimpan hasil
eksekusi sebagai file TXT untuk evidence.

Aplikasi **bukan terminal interaktif atau remote shell umum**. Pengguna
hanya menjalankan command yang telah didaftarkan pada konfigurasi server
melalui UI.

### Tujuan utama

1.  Mempermudah restart dan pemeriksaan service pada banyak server RHEL.
2.  Menghilangkan kebutuhan membuka terminal Windows dan mengetik SSH
    command secara manual.
3.  Menyediakan output eksekusi yang terbaca dan terpisah per command.
4.  Menyediakan evidence TXT yang dapat disimpan untuk dokumentasi
    operasional.
5.  Menyediakan aplikasi portable yang tidak membutuhkan instalasi
    runtime atau database server.

### Prinsip desain

-   Portable: aplikasi dapat dijalankan dari folder tanpa installer.
-   Local-first: seluruh konfigurasi dan riwayat disimpan di komputer
    pengguna.
-   Server-centric: setiap server memiliki daftar command sendiri.
-   Explicit execution: hanya command yang dicentang yang dijalankan.
-   Observable: output, error, exit code, dan durasi ditampilkan.
-   Safe by default: host key diverifikasi, password dilindungi, dan
    eksekusi memerlukan konfirmasi.
-   Predictable: command dijalankan berurutan, bukan paralel.

------------------------------------------------------------------------

## 2. Ruang Lingkup

### 2.1 Fitur masuk ruang lingkup

-   CRUD konfigurasi server.
-   Field koneksi: nama server, IP/hostname, port, username, password.
-   Penyimpanan password terenkripsi.
-   SSH connection test.
-   CRUD command per server.
-   Checkbox pemilihan command.
-   Tombol Run Selected.
-   Tombol Run disabled jika tidak ada command dipilih.
-   Dialog konfirmasi sebelum eksekusi.
-   Eksekusi command secara berurutan.
-   Console output real-time.
-   Pemisah antar-command.
-   Penangkapan stdout, stderr, exit code, dan durasi.
-   Ringkasan hasil eksekusi.
-   Clear Console.
-   Export console ke file TXT.
-   Riwayat eksekusi lokal.
-   Validasi SSH host key.
-   Pembatalan antrean command yang belum dijalankan.
-   Timeout koneksi dan command.
-   Pengelolaan data lokal dan backup.

### 2.2 Tidak masuk ruang lingkup versi awal

-   Web dashboard.
-   Multi-user atau sinkronisasi antar-komputer.
-   Eksekusi command paralel.
-   Terminal interaktif dengan shell input dua arah.
-   Scheduler atau eksekusi otomatis terjadwal.
-   Agent yang harus dipasang di server RHEL.
-   Remote file manager.
-   Upload/download file umum.
-   Arbitrary command dari input bebas saat eksekusi.
-   Integrasi Active Directory/LDAP.
-   Approval workflow multi-level.

Fitur di luar ruang lingkup dapat dipertimbangkan setelah versi awal
stabil dan digunakan dalam operasional.

------------------------------------------------------------------------

## 3. Target Pengguna dan Skenario

### Pengguna

Petugas teknis/administrator yang memiliki otorisasi untuk mengakses
server RHEL melalui SSH dan menjalankan command operasional yang telah
ditentukan.

### Skenario utama

1.  Pengguna membuka `RIM-Command-Runner.exe`.
2.  Pengguna memilih salah satu server dari daftar.
3.  Aplikasi menampilkan detail koneksi dan command milik server
    tersebut.
4.  Pengguna melakukan Test Connection bila diperlukan.
5.  Pengguna mencentang satu atau beberapa command.
6.  Tombol Run Selected aktif jika minimal satu command dipilih.
7.  Pengguna menekan Run Selected.
8.  Aplikasi menampilkan ringkasan target dan jumlah command untuk
    dikonfirmasi.
9.  Aplikasi menjalankan command satu per satu melalui SSH.
10. Console menampilkan output dan pemisah untuk setiap command.
11. Aplikasi melakukan pencatatan hasil dan menampilkan summary.
12. Pengguna menyimpan hasil console sebagai TXT evidence.

------------------------------------------------------------------------

## 4. Teknologi yang Direkomendasikan

  -----------------------------------------------------------------------
  Area                    Teknologi               Fungsi
  ----------------------- ----------------------- -----------------------
  Bahasa                  Rust stable             Bahasa utama

  GUI                     egui + eframe           Desktop UI

  SSH client              russh                   Koneksi dan eksekusi
                                                  SSH

  Async runtime           Tokio                   Operasi SSH
                                                  non-blocking

  Database                SQLite                  Konfigurasi dan riwayat

  SQLite access           rusqlite atau sqlx      Akses database

  Serialization           serde + serde_json      Serialisasi konfigurasi

  Encryption              Argon2 + AES-GCM atau   Proteksi credential
                          ChaCha20-Poly1305       

  Time                    time atau chrono        Timestamp

  UUID                    uuid                    ID record dan execution

  Logging internal        tracing                 Diagnostic log aplikasi

  Packaging               cargo build + resource  Build EXE portable
                          bundling bila           
                          diperlukan              
  -----------------------------------------------------------------------

### Catatan pemilihan library

-   Gunakan satu pendekatan akses SQLite; jangan menambahkan `rusqlite`
    dan `sqlx` sekaligus tanpa kebutuhan.
-   Pastikan versi `russh` yang dipilih mendukung autentikasi password,
    validasi host key, dan pengambilan exit status.
-   Gunakan API `russh` yang stabil pada versi dependency yang dikunci
    di `Cargo.lock`.
-   Evaluasi kompatibilitas seluruh dependency dengan target Windows
    yang ditentukan.
-   Ukuran EXE adalah sasaran optimasi, bukan syarat yang boleh
    mengorbankan keamanan atau stabilitas.

### Target build

-   Target awal: Windows 10/11 x86_64.
-   Build release: `x86_64-pc-windows-msvc`.
-   Tidak membutuhkan Python, Node.js, Java, .NET runtime, browser, atau
    database server.
-   Rust toolchain hanya dibutuhkan pada komputer developer untuk proses
    build.
-   Uji hasil build pada Windows bersih yang tidak memiliki Rust
    toolchain.

------------------------------------------------------------------------

## 5. Arsitektur Aplikasi

Aplikasi menggunakan arsitektur desktop single-process dengan pemisahan
modul UI, domain, service, dan persistence.

``` text
+--------------------------------------------------+
|                 egui / eframe UI                 |
|                                                  |
| Server List | Server Form | Command List         |
| Execution Console | History | Settings           |
+--------------------------+-----------------------+
                           |
+--------------------------v-----------------------+
|                  Application Layer               |
|                                                  |
| Server Use Cases | Command Use Cases              |
| Execution Orchestrator | Evidence Export          |
+---------------+-------------------+--------------+
                |                   |
+---------------v------+  +---------v--------------+
|   Persistence Layer  |  |      SSH Layer         |
|                      |  |                        |
| SQLite Repository    |  | Connection Manager     |
| Credential Store     |  | Host Key Verification |
| History Repository   |  | Command Executor       |
+----------------------+  +------------------------+
                |                   |
                v                   v
           Local Disk          RHEL Servers
```

### Alur eksekusi

``` text
User selects server
        |
        v
Load server commands
        |
        v
User checks commands
        |
        v
Validate selection
        |
        +---- no selection ----> Run button disabled
        |
        v
Show confirmation
        |
        v
Connect SSH
        |
        v
Verify server host key
        |
        v
Authenticate
        |
        v
Execute selected commands sequentially
        |
        +---- capture stdout
        +---- capture stderr
        +---- capture exit status
        +---- measure duration
        |
        v
Write execution history
        |
        v
Show execution summary
        |
        v
Export console to TXT (optional)
```

------------------------------------------------------------------------

## 6. Rancangan UI/UX

### 6.1 Main Window

Jendela utama menggunakan layout sederhana dan fokus pada satu server
dalam satu waktu.

Bagian utama:

1.  Header aplikasi.
2.  Panel pemilihan server.
3.  Panel detail koneksi.
4.  Panel command list.
5.  Panel execution console.
6.  Panel action dan export.
7.  Status bar.

### 6.2 Header

Menampilkan:

-   Nama aplikasi: RIM Command Runner.
-   Versi aplikasi.
-   Status aplikasi: Ready, Connecting, Running, Completed, atau Error.

### 6.3 Server Selection

Menampilkan daftar server tersimpan.

Setiap server menampilkan:

-   Nama server.
-   IP/hostname.
-   Port.
-   Status konfigurasi aktif/nonaktif.

Aksi:

-   Add Server.
-   Edit Server.
-   Delete Server.
-   Select Server.
-   Test Connection.

Status koneksi harus memiliki arti yang jelas. Status `Unknown`
digunakan sebelum koneksi diuji; status tidak boleh diasumsikan `Online`
hanya karena server tersimpan.

### 6.4 Server Connection Form

Field:

  Field         Wajib           Keterangan
  ------------- --------------- ---------------------------------
  Server Name   Ya              Nama identifikasi server
  Host/IP       Ya              IP address atau hostname
  Port          Ya              Default 22
  Username      Ya              User SSH
  Password      Sesuai metode   Credential SSH
  Enabled       Ya              Menentukan server dapat dipilih

Password ditampilkan sebagai masked input. Sediakan tombol Show/Hide
yang hanya mengubah tampilan input.

Versi awal dapat menggunakan autentikasi password. Desain modul SSH
sebaiknya memungkinkan penambahan SSH private key pada fase berikutnya.

### 6.5 Command List

Command disimpan per server.

Setiap item command memiliki:

-   Checkbox selection.
-   Nama command.
-   Deskripsi opsional.
-   Command string.
-   Timeout.
-   Urutan eksekusi.
-   Status aktif/nonaktif.

Aksi:

-   Add Command.
-   Edit Command.
-   Delete Command.
-   Move Up / Move Down.
-   Select All.
-   Deselect All.

Command tidak perlu memiliki tipe khusus seperti restart atau status.
Pengguna dapat menentukan command sesuai kebutuhan, misalnya:

``` bash
sudo systemctl restart zabbix-agent
```

atau:

``` bash
systemctl is-active zabbix-agent
```

Command disimpan sebagai konfigurasi dan tidak boleh diubah diam-diam
oleh aplikasi.

### 6.5.1 Category dan Tag untuk Command

Setiap command dapat memiliki **satu category opsional** dan **nol atau lebih tag**. Category digunakan sebagai pengelompokan utama, sedangkan tag digunakan sebagai label fleksibel untuk pencarian dan filter.

Contoh category:
- Service Management
- Monitoring
- Network
- Database
- System
- Custom

Contoh tag:
- restart
- status-check
- production
- zabbix
- postgresql
- daily-check

Aturan:
- Category dan tag dikelola melalui UI; pengguna dapat menambah, mengubah nama, dan menghapusnya.
- Category dan tag bersifat lokal dan dapat digunakan ulang pada command dalam server yang berbeda.
- Command boleh tidak memiliki category atau tag.
- Satu command hanya memiliki satu category pada versi 1.0, tetapi dapat memiliki banyak tag.
- Filter category dan tag berlaku pada command milik server yang sedang dipilih.
- Sediakan filter `All`, filter berdasarkan category, dan filter tag.
- Sediakan pencarian berdasarkan nama, deskripsi, dan isi command.
- Filter tidak mengubah pilihan checkbox yang masih ada secara diam-diam. Command terpilih yang tersembunyi oleh filter tetap terpilih dan jumlah pilihan harus terlihat.
- Sediakan `Clear Filters`.
- Select All hanya memilih command yang sedang terlihat setelah filter diterapkan; tampilkan perilaku ini secara jelas.
- Jangan menghapus category/tag yang masih digunakan tanpa konfirmasi. Jika dihapus, minta pengguna memilih pengganti atau kosongkan relasinya secara eksplisit.

Contoh tampilan:

```text
Category: [All Categories v]   Tag: [All Tags v]
Search:   [restart / zabbix                 ]

[ ] Restart Zabbix Agent    Category: Service Management
                            Tags: restart, zabbix

[ ] Check Zabbix Status     Category: Monitoring
                            Tags: status-check, zabbix

[ ] Check Disk Usage        Category: System
                            Tags: daily-check, storage
```

### 6.6 Checkbox dan tombol Run

Aturan wajib:

-   Tidak ada command terpilih: tombol Run Selected disabled.
-   Minimal satu command terpilih: tombol Run Selected enabled.
-   Command nonaktif tidak dapat dipilih.
-   Saat eksekusi berlangsung, tombol Run Selected disabled.
-   Checkbox dan daftar command tidak boleh berubah di tengah eksekusi.
-   Setelah eksekusi selesai, pengguna dapat mengubah pilihan lagi.

Tombol Run hanya menjalankan command yang dicentang pada server yang
sedang dipilih.

### 6.7 Confirmation Dialog

Sebelum eksekusi, tampilkan:

-   Nama server.
-   Host dan port.
-   Username.
-   Jumlah command terpilih.
-   Daftar nama command terpilih.
-   Peringatan bahwa command akan dijalankan pada server tujuan.

Aksi:

-   Cancel.
-   Confirm and Run.

Jangan tampilkan password di dialog.

### 6.8 Execution Console

Console merupakan panel output di dalam aplikasi, bukan terminal OS.

Kebutuhan:

-   Monospace font.
-   Auto-scroll ke output terbaru.
-   Timestamp untuk event.
-   Warna berbeda untuk kategori log.
-   Clear Console.
-   Copy All.
-   Save as TXT.
-   Pemisah antar-command.
-   Status proses berjalan.

Kategori output:

-   INFO: aktivitas aplikasi.
-   COMMAND: command yang sedang dijalankan.
-   STDOUT: output standar server.
-   STDERR: error output server.
-   SUCCESS: command selesai dengan exit code sukses.
-   WARNING: timeout, pembatalan, atau kondisi non-fatal.
-   ERROR: kegagalan koneksi, autentikasi, atau command.

Jangan menggunakan warna sebagai satu-satunya pembeda; setiap event
harus memiliki label teks.

### 6.9 Separator antar-command

Setiap command wajib memiliki pembatas yang konsisten:

``` text
============================================================
SERVER: RHEL-01 | 10.10.10.101:22
EXECUTION ID: <execution-id>
============================================================

[COMMAND 01/02] Restart Zabbix Agent
------------------------------------------------------------
$ sudo systemctl restart zabbix-agent

[STDOUT]
...

[STDERR]
...

[RESULT]
Exit Code : 0
Duration  : 1.25 seconds
Status    : SUCCESS

============================================================

[COMMAND 02/02] Check Zabbix Agent
------------------------------------------------------------
$ systemctl is-active zabbix-agent

[STDOUT]
active

[RESULT]
Exit Code : 0
Duration  : 0.20 seconds
Status    : SUCCESS

============================================================
EXECUTION SUMMARY
Total   : 2
Success : 2
Failed  : 0
Skipped : 0
============================================================
```

Output aktual harus dipertahankan. Jangan mengubah atau menghilangkan
stderr hanya karena exit code adalah 0.

------------------------------------------------------------------------

## 7. Data Model SQLite

Database utama: `data/rim-runner.db`.

Gunakan migration versioning agar perubahan skema dapat dikelola dengan
aman.

### 7.1 Table: servers

  Column             Type               Keterangan
  ------------------ ------------------ ------------------------
  id                 TEXT PRIMARY KEY   UUID
  name               TEXT NOT NULL      Nama server
  host               TEXT NOT NULL      IP/hostname
  port               INTEGER NOT NULL   Port SSH
  username           TEXT NOT NULL      SSH username
  credential_blob    BLOB               Credential terenkripsi
  credential_nonce   BLOB               Nonce encryption
  enabled            INTEGER            0/1
  created_at         TEXT               Timestamp
  updated_at         TEXT               Timestamp

### 7.2 Table: commands

  Column            Type               Keterangan
  ----------------- ------------------ -------------------------
  id                TEXT PRIMARY KEY   UUID
  server_id         TEXT               FK ke servers
  name              TEXT NOT NULL      Nama command
  description       TEXT               Deskripsi opsional
  command_text      TEXT NOT NULL      Command yang dijalankan
  timeout_seconds   INTEGER            Timeout
  sort_order        INTEGER            Urutan
  enabled           INTEGER            0/1
  created_at        TEXT               Timestamp
  updated_at        TEXT               Timestamp

### 7.3 Table: categories

| Column | Type | Keterangan |
|---|---|---|
| id | TEXT PRIMARY KEY | UUID |
| name | TEXT NOT NULL UNIQUE | Nama category |
| description | TEXT | Deskripsi opsional |
| sort_order | INTEGER | Urutan tampilan |
| created_at | TEXT | Timestamp |
| updated_at | TEXT | Timestamp |

### 7.4 Table: tags

| Column | Type | Keterangan |
|---|---|---|
| id | TEXT PRIMARY KEY | UUID |
| name | TEXT NOT NULL UNIQUE | Nama tag |
| created_at | TEXT | Timestamp |

### 7.5 Table: command_tags

| Column | Type | Keterangan |
|---|---|---|
| command_id | TEXT NOT NULL | FK ke commands |
| tag_id | TEXT NOT NULL | FK ke tags |

Primary key gabungan: `(command_id, tag_id)`. Tambahkan index untuk pencarian berdasarkan `tag_id`.

Tambahkan kolom `category_id TEXT NULL` pada tabel `commands`, sebagai foreign key ke `categories`. Saat category dihapus, gunakan kebijakan yang aman dan eksplisit; jangan menghapus command terkait.

### 7.3 Table: ssh_host_keys

  Column             Type               Keterangan
  ------------------ ------------------ ------------------------
  id                 TEXT PRIMARY KEY   UUID
  host               TEXT NOT NULL      Host
  port               INTEGER NOT NULL   Port
  algorithm          TEXT               Algoritma host key
  fingerprint        TEXT NOT NULL      Fingerprint
  first_seen_at      TEXT               Waktu pertama diterima
  last_verified_at   TEXT               Waktu verifikasi

Host key harus diverifikasi terhadap nilai yang telah dipercaya. Jangan
otomatis mempercayai fingerprint baru tanpa persetujuan pengguna yang
jelas.

### 7.6 Table: executions

  Column                 Type               Keterangan
  ---------------------- ------------------ ------------------------------------------
  id                     TEXT PRIMARY KEY   Execution UUID
  server_id              TEXT               Server target
  server_name_snapshot   TEXT               Nama saat eksekusi
  host_snapshot          TEXT               Host saat eksekusi
  port_snapshot          INTEGER            Port saat eksekusi
  username_snapshot      TEXT               Username saat eksekusi
  started_at             TEXT               Waktu mulai
  finished_at            TEXT               Waktu selesai
  status                 TEXT               running/success/partial/failed/cancelled
  total_commands         INTEGER            Jumlah command
  success_count          INTEGER            Jumlah sukses
  failed_count           INTEGER            Jumlah gagal
  skipped_count          INTEGER            Jumlah dilewati

### 7.7 Table: execution_items

  Column                  Type               Keterangan
  ----------------------- ------------------ ----------------------------------
  id                      TEXT PRIMARY KEY   UUID
  execution_id            TEXT               FK ke executions
  command_id              TEXT               Referensi command bila tersedia
  command_name_snapshot   TEXT               Nama saat eksekusi
  command_snapshot        TEXT               Command saat eksekusi
  started_at              TEXT               Waktu mulai
  finished_at             TEXT               Waktu selesai
  duration_ms             INTEGER            Durasi
  exit_code               INTEGER            Exit status
  stdout                  TEXT               Output standar
  stderr                  TEXT               Error output
  status                  TEXT               success/failed/timeout/cancelled

Simpan snapshot nama dan command agar riwayat tetap dapat dipahami
meskipun konfigurasi command diubah atau dihapus.

### 7.6 Database rules

-   Gunakan foreign key.
-   Aktifkan SQLite foreign key enforcement.
-   Gunakan transaction untuk operasi yang saling terkait.
-   Jangan menyimpan password plaintext.
-   Jangan menyimpan password dalam execution history.
-   Jangan mencatat credential ke tracing log.
-   Tambahkan backup database sebelum migrasi yang berisiko.

------------------------------------------------------------------------

## 8. Penyimpanan Credential dan Keamanan

Credential SSH adalah data sensitif. Implementasi harus menghindari
penyimpanan password dalam plaintext.

### 8.1 Rekomendasi proteksi

Gunakan master password aplikasi untuk membuka credential store.

Alur:

1.  Pengguna membuat master password pada penggunaan pertama.
2.  Aplikasi menghasilkan salt acak.
3.  Derive encryption key dari master password menggunakan Argon2id.
4.  Enkripsi credential menggunakan AEAD, misalnya AES-256-GCM atau
    ChaCha20-Poly1305.
5.  Simpan ciphertext dan nonce di SQLite.
6.  Jangan menyimpan master password atau encryption key ke database.
7.  Minta master password kembali setelah aplikasi ditutup dan dibuka
    ulang.

Gunakan parameter Argon2id yang dikalibrasi dan diuji pada komputer
target. Gunakan nonce unik untuk setiap operasi enkripsi. Jangan membuat
algoritma kriptografi sendiri.

### 8.2 SSH host key verification

-   Jangan menggunakan mode accept-all atau auto-trust tanpa verifikasi.
-   Pada koneksi pertama, tampilkan fingerprint dan minta pengguna
    memverifikasi melalui jalur tepercaya.
-   Simpan host key yang telah disetujui.
-   Jika host key berubah, hentikan koneksi dan tampilkan peringatan.
-   Sediakan mekanisme penggantian host key melalui UI setelah
    verifikasi manual.

### 8.3 Hak akses server

Gunakan akun SSH khusus jika kebijakan infrastruktur memungkinkan.

Untuk command yang memerlukan privilege:

-   Konfigurasikan sudoers di server sesuai kebijakan administrator.
-   Batasi command yang boleh dijalankan akun tersebut.
-   Hindari pemberian akses root penuh hanya demi kemudahan.
-   Jangan mengasumsikan semua server memiliki konfigurasi sudo yang
    sama.
-   Uji command secara manual dan pastikan perilakunya dipahami sebelum
    didaftarkan.

Password SSH dan password sudo adalah dua hal berbeda. Jangan
mengasumsikan password SSH otomatis dapat digunakan oleh sudo.

### 8.4 Perlindungan evidence

Evidence TXT dapat berisi informasi operasional internal.

-   Jangan memasukkan password, private key, atau secret.
-   Jangan memasukkan isi credential store.
-   Beri peringatan bahwa output command mungkin berisi data sensitif.
-   Simpan evidence di folder yang aksesnya dibatasi.
-   Jangan mengirim evidence ke layanan eksternal secara otomatis.

------------------------------------------------------------------------

## 9. SSH Execution Engine

### 9.1 Koneksi

Input koneksi:

-   Host/IP.
-   Port.
-   Username.
-   Password hasil dekripsi sementara di memori.
-   Host key fingerprint yang sudah dipercaya.

Tahapan:

1.  Validasi input.
2.  Connect dengan connection timeout.
3.  Verifikasi host key.
4.  Authenticate.
5.  Buka SSH session/channel.
6.  Jalankan command.
7.  Baca stdout dan stderr.
8.  Ambil exit status jika tersedia.
9.  Tutup channel dan koneksi.

### 9.2 Eksekusi command

-   Jalankan satu command pada satu waktu.
-   Jangan menjalankan command berikutnya sebelum command saat ini
    selesai atau dinyatakan timeout/cancelled.
-   Stream output ke UI selama eksekusi.
-   Batasi ukuran buffer/output untuk mencegah penggunaan memori
    berlebihan.
-   Jika output terlalu besar, tampilkan pemberitahuan dan pertimbangkan
    pembatasan atau penyimpanan output ke file.
-   Catat exit status dari remote process bila tersedia.
-   Jika koneksi terputus sebelum exit status diterima, tandai hasil
    sebagai `unknown` atau `connection_lost`, bukan sukses.

### 9.3 Timeout

Pisahkan:

-   Connection timeout.
-   Authentication timeout bila didukung.
-   Per-command execution timeout.
-   Overall execution timeout opsional.

Saat command timeout:

-   Hentikan penantian command.
-   Coba tutup channel.
-   Tandai command `timeout`.
-   Jangan menganggap proses remote pasti berhenti hanya karena client
    berhenti menunggu.
-   Secara default, hentikan antrean command berikutnya dan minta
    keputusan pengguna.

### 9.4 Cancellation

Tombol Stop/Cancel menghentikan antrean command yang belum dijalankan.

-   Command yang sedang berjalan dicoba dihentikan dengan menutup
    channel.
-   Jangan mengklaim proses di server pasti berhenti.
-   Catat command yang belum dijalankan sebagai `skipped`.
-   Tandai eksekusi sebagai `cancelled` atau `partial`, sesuai hasil
    aktual.

### 9.5 Exit code dan status

-   Exit code 0 umumnya menunjukkan command berhasil menurut program
    remote.
-   Exit code non-zero ditandai failed.
-   Tidak adanya exit status tidak boleh otomatis dianggap sukses.
-   `stderr` tidak selalu berarti command gagal; tampilkan terpisah dan
    gunakan exit status sebagai salah satu indikator.
-   Untuk command restart service, bila perlu, tambahkan command
    verifikasi terpisah seperti `systemctl is-active nama-service`.
-   Aplikasi tidak boleh menyimpulkan service aktif hanya dari
    keberhasilan perintah restart.

------------------------------------------------------------------------

## 10. Execution Flow dan State Management

Gunakan state eksplisit agar UI tidak menjalankan operasi yang saling
bertabrakan.

### Application states

-   `Ready`
-   `Connecting`
-   `Authenticating`
-   `Running`
-   `Cancelling`
-   `Completed`
-   `Partial`
-   `Failed`

### Command states

-   `Pending`
-   `Running`
-   `Success`
-   `Failed`
-   `Timeout`
-   `Cancelled`
-   `Skipped`
-   `Unknown`

### Aturan UI

  ----------------------------------------------------------------------------
  State            Run            Edit command   Test           Save Evidence
                                                 Connection     
  ---------------- -------------- -------------- -------------- --------------
  Ready, no        Disabled       Enabled        Enabled        Jika ada
  selection                                                     output

  Ready, selection Enabled        Enabled        Enabled        Jika ada
  exists                                                        output

  Connecting       Disabled       Disabled       Disabled       Disabled

  Running          Disabled       Disabled       Disabled       Boleh setelah
                                                                snapshot
                                                                konsisten atau
                                                                setelah
                                                                selesai

  Completed        Enabled sesuai Enabled        Enabled        Enabled
                   selection                                    

  Failed/Partial   Enabled sesuai Enabled        Enabled        Enabled
                   selection                                    
  ----------------------------------------------------------------------------

Jangan memblokir UI thread selama koneksi atau eksekusi SSH. Gunakan
async task/channel untuk mengirim event dari execution engine ke UI.

### Event model

Contoh event internal:

-   `ConnectionStarted`
-   `HostKeyVerificationRequired`
-   `AuthenticationSucceeded`
-   `CommandStarted`
-   `StdoutReceived`
-   `StderrReceived`
-   `CommandFinished`
-   `CommandTimedOut`
-   `ExecutionCancelled`
-   `ExecutionFinished`
-   `ConnectionFailed`

UI menerima event dan memperbarui console serta status.

------------------------------------------------------------------------

## 11. Evidence TXT

### 11.1 Fungsi

Evidence adalah salinan hasil eksekusi yang dapat disimpan pengguna
untuk dokumentasi operasional.

### 11.2 Nama file

Format yang disarankan:

`RIM_EVIDENCE_<SERVER>_<YYYYMMDD_HHMMSS>.txt`

Contoh:

`RIM_EVIDENCE_RHEL-01_20261224_140530.txt`

Jika nama server mengandung karakter yang tidak valid untuk nama file,
sanitasi nama tersebut.

### 11.3 Isi file

``` text
============================================================
RIM COMMAND RUNNER - EXECUTION EVIDENCE
============================================================
Application Version : 1.0.0
Execution ID        : <UUID>
Server Name         : RHEL-01
Host                : 10.10.10.101
Port                : 22
Username            : admin
Started At          : 2026-12-24 14:05:30
Finished At         : 2026-12-24 14:05:32
Overall Status      : SUCCESS

============================================================
[COMMAND 01/02] Restart Zabbix Agent
============================================================
Command:
sudo systemctl restart zabbix-agent

[STDOUT]
<captured output>

[STDERR]
<captured error output>

Exit Code : 0
Duration  : 1.25 seconds
Status    : SUCCESS

============================================================
[COMMAND 02/02] Check Zabbix Agent
============================================================
Command:
systemctl is-active zabbix-agent

[STDOUT]
active

[STDERR]
<empty>

Exit Code : 0
Duration  : 0.20 seconds
Status    : SUCCESS

============================================================
EXECUTION SUMMARY
============================================================
Total Commands   : 2
Successful       : 2
Failed           : 0
Timed Out        : 0
Skipped          : 0
Unknown          : 0
============================================================
END OF EVIDENCE
============================================================
```

### 11.4 Export behavior

-   Tombol Save as TXT membuka native Windows Save File dialog.
-   Pengguna dapat memilih folder dan nama file.
-   Default folder: `<application-folder>/evidence/`.
-   Jika folder tidak tersedia, aplikasi dapat membuatnya.
-   Jangan menimpa file tanpa konfirmasi.
-   Export mengambil snapshot execution yang sudah selesai atau snapshot
    console yang konsisten.
-   Simpan waktu dalam format yang jelas dan konsisten; cantumkan
    timezone lokal atau offset.
-   Evidence harus menyertakan status aktual, bukan status yang
    diperkirakan.

------------------------------------------------------------------------

## 12. Portable Folder Structure

Target distribusi:

``` text
RIM-Command-Runner/
|
+-- RIM-Command-Runner.exe
|
+-- data/
|   +-- rim-runner.db
|
+-- evidence/
|   +-- (exported TXT files)
|
+-- logs/
|   +-- application.log
|
+-- README.txt
```

### Portable rules

-   Database dibuat otomatis pada first run.
-   Folder `data`, `evidence`, dan `logs` dibuat otomatis bila belum
    ada.
-   Path aplikasi harus ditentukan dari lokasi executable, bukan current
    working directory.
-   Aplikasi harus tetap bekerja ketika dijalankan dari drive selain C:.
-   Aplikasi harus menangani folder read-only atau permission denied
    dengan pesan yang jelas.
-   Jangan menyimpan database di folder sementara.
-   Jangan menyimpan credential di file JSON plaintext.
-   Jangan memerlukan installer.
-   Jangan memerlukan database server.
-   Backup dilakukan dengan menutup aplikasi atau menggunakan mekanisme
    SQLite backup yang aman.

### Portabilitas credential

Karena aplikasi dapat dipindahkan antar-komputer, credential store
menggunakan master password yang dimasukkan pengguna. Jangan mengikat
satu-satunya metode dekripsi ke Windows DPAPI jika file database
diharapkan dapat dipindahkan ke komputer lain.

------------------------------------------------------------------------

## 13. Struktur Project Rust

Struktur yang disarankan:

``` text
rim-command-runner/
|
+-- Cargo.toml
+-- Cargo.lock
+-- BLUEPRINT.md
+-- README.md
+-- migrations/
|   +-- 0001_initial.sql
|
+-- assets/
|   +-- app-icon.ico
|
+-- src/
    +-- main.rs
    +-- app.rs
    +-- state.rs
    |
    +-- ui/
    |   +-- mod.rs
    |   +-- layout.rs
    |   +-- server_list.rs
    |   +-- server_form.rs
    |   +-- command_list.rs
    |   +-- command_form.rs
    |   +-- confirmation.rs
    |   +-- console.rs
    |   +-- history.rs
    |   +-- settings.rs
    |
    +-- domain/
    |   +-- mod.rs
    |   +-- server.rs
    |   +-- command.rs
    |   +-- execution.rs
    |   +-- errors.rs
    |
    +-- application/
    |   +-- mod.rs
    |   +-- server_service.rs
    |   +-- command_service.rs
    |   +-- execution_service.rs
    |   +-- evidence_service.rs
    |
    +-- ssh/
    |   +-- mod.rs
    |   +-- client.rs
    |   +-- host_key.rs
    |   +-- authentication.rs
    |   +-- executor.rs
    |
    +-- storage/
    |   +-- mod.rs
    |   +-- database.rs
    |   +-- migrations.rs
    |   +-- server_repository.rs
    |   +-- command_repository.rs
    |   +-- execution_repository.rs
    |
    +-- security/
    |   +-- mod.rs
    |   +-- credential_store.rs
    |   +-- encryption.rs
    |
    +-- export/
        +-- mod.rs
        +-- txt_exporter.rs
```

Jangan membuat semua modul sekaligus. Buat skeleton minimum, lalu
implementasikan per fase.

------------------------------------------------------------------------

## 14. Development Phases dan To-Do List

## Phase 0 --- Project Foundation

**Tujuan:** Menyiapkan project Rust yang dapat dibangun dan dijalankan.

-   [x] Buat repository project.
-   [x] Inisialisasi Cargo project.
-   [x] Tentukan minimum supported Windows version.
-   [x] Tambahkan eframe/egui.
-   [x] Tambahkan Tokio.
-   [x] Tambahkan dependency SSH.
-   [x] Tambahkan dependency SQLite.
-   [x] Tambahkan Serde.
-   [x] Tambahkan tracing.
-   [x] Tetapkan format error aplikasi.
-   [x] Tetapkan struktur folder.
-   [x] Pastikan `cargo check` berhasil.
-   [x] Pastikan aplikasi GUI kosong dapat dijalankan.
-   [x] Commit `Cargo.lock`.

**Acceptance criteria:** - Aplikasi GUI minimum dapat dibuka di
Windows. - Tidak ada terminal console yang muncul. - Project dapat
dibangun ulang dari repository.

## Phase 1 --- UI Skeleton

**Tujuan:** Membuat seluruh kerangka UI tanpa koneksi SSH.

-   [ ] Buat main window.
-   [ ] Buat header dan status bar.
-   [ ] Buat panel server list.
-   [ ] Buat server connection form.
-   [ ] Buat command list.
-   [ ] Buat Add/Edit/Delete command dialog.
-   [ ] Buat checkbox command selection.
-   [ ] Buat Select All dan Deselect All.
-   [ ] Buat Run Selected button.
-   [ ] Terapkan aturan Run disabled ketika tidak ada command dipilih.
-   [ ] Buat confirmation dialog.
-   [ ] Buat execution console.
-   [ ] Buat separator antar-command.
-   [ ] Buat Clear Console.
-   [ ] Buat Save as TXT button dalam keadaan disabled jika belum ada
    output.
-   [ ] Buat layout responsif terhadap ukuran jendela.
-   [ ] Uji navigasi dan state UI.

**Acceptance criteria:** - Semua halaman utama dapat diakses. - Checkbox
mengendalikan enabled/disabled state tombol Run. - UI tidak membutuhkan
SSH atau database untuk ditampilkan. - Tidak ada aksi tombol yang hanya
menjadi dekorasi tanpa perilaku.

## Phase 2 --- SQLite Persistence

**Tujuan:** Menyimpan server dan command secara lokal.

-   [ ] Buat database saat first run.
-   [ ] Buat migration awal.
-   [ ] Implementasikan tabel servers.
-   [ ] Implementasikan tabel commands.
-   [ ] Implementasikan tabel ssh_host_keys.
-   [ ] Implementasikan tabel executions.
-   [ ] Implementasikan tabel execution_items.
-   [ ] Implementasikan repository server.
-   [ ] Implementasikan repository command.
-   [ ] Implementasikan repository execution.
-   [ ] Hubungkan Add Server ke SQLite.
-   [ ] Hubungkan Edit Server ke SQLite.
-   [ ] Hubungkan Delete Server ke SQLite.
-   [ ] Hubungkan Add/Edit/Delete Command ke SQLite.
-   [ ] Implementasikan urutan command.
-   [ ] Implementasikan validasi field.
-   [ ] Pastikan penghapusan server tidak meninggalkan data orphan.
-   [ ] Buat database backup sebelum operasi migrasi.
-   [ ] Uji restart aplikasi dan persistensi data.

**Acceptance criteria:** - Server dan command tetap tersimpan setelah
aplikasi ditutup. - Setiap server memiliki command list masing-masing. -
Perubahan konfigurasi tidak merusak execution history. - Database dibuat
pada folder portable aplikasi.

## Phase 3 --- Credential Security

**Tujuan:** Mengamankan password SSH.

-   [ ] Buat first-run setup master password.
-   [ ] Implementasikan derivasi key menggunakan Argon2id.
-   [ ] Implementasikan enkripsi AEAD.
-   [ ] Implementasikan dekripsi credential hanya saat diperlukan.
-   [ ] Simpan salt, nonce, dan ciphertext.
-   [ ] Jangan menyimpan master password.
-   [ ] Jangan menulis password ke application log.
-   [ ] Tambahkan lock state saat aplikasi baru dibuka.
-   [ ] Tambahkan unlock dialog.
-   [ ] Tambahkan lock aplikasi.
-   [ ] Tangani master password salah.
-   [ ] Uji database yang dipindahkan ke komputer Windows lain.
-   [ ] Uji credential ciphertext yang rusak.
-   [ ] Dokumentasikan keterbatasan pemulihan jika master password
    hilang.

**Acceptance criteria:** - Password tidak terlihat dalam SQLite sebagai
plaintext. - Password tidak muncul di console atau evidence. - Database
dapat dibuka di komputer lain dengan master password yang benar. -
Master password yang salah tidak dapat membuka credential.

## Phase 4 --- SSH Connection

**Tujuan:** Membangun koneksi SSH yang aman dan dapat diuji.

-   [ ] Implementasikan SSH connection manager.
-   [ ] Implementasikan password authentication.
-   [ ] Implementasikan connection timeout.
-   [ ] Implementasikan authentication error handling.
-   [ ] Implementasikan host key fingerprint extraction.
-   [ ] Implementasikan first connection verification dialog.
-   [ ] Simpan host key yang telah diverifikasi.
-   [ ] Tolak host key yang berubah.
-   [ ] Implementasikan Test Connection.
-   [ ] Tampilkan hasil koneksi di UI.
-   [ ] Implementasikan disconnect/cleanup.
-   [ ] Uji koneksi dengan port SSH non-default.
-   [ ] Uji IP dan hostname.
-   [ ] Uji server unreachable.
-   [ ] Uji password salah.
-   [ ] Uji host key mismatch.
-   [ ] Uji koneksi terputus di tengah proses.

**Acceptance criteria:** - Test Connection menampilkan hasil aktual. -
Aplikasi tidak menerima host key tanpa verifikasi. - Kegagalan koneksi
tidak membuat UI hang. - Koneksi ditutup dengan benar setelah selesai.

## Phase 5 --- Command Execution Engine

**Tujuan:** Menjalankan command yang dipilih secara berurutan dan
menangkap hasilnya.

-   [ ] Implementasikan execution orchestrator.
-   [ ] Ambil snapshot command terpilih sebelum eksekusi.
-   [ ] Validasi server dan command sebelum Run.
-   [ ] Implementasikan confirmation dialog.
-   [ ] Implementasikan SSH session/channel.
-   [ ] Implementasikan remote command execution.
-   [ ] Stream stdout ke UI.
-   [ ] Stream stderr ke UI.
-   [ ] Ambil exit status.
-   [ ] Hitung durasi setiap command.
-   [ ] Jalankan command secara sequential.
-   [ ] Tambahkan separator sebelum dan sesudah command.
-   [ ] Tambahkan command index.
-   [ ] Implementasikan per-command timeout.
-   [ ] Implementasikan Cancel Queue.
-   [ ] Tangani koneksi terputus saat eksekusi.
-   [ ] Tangani output besar.
-   [ ] Implementasikan status Success/Failed/Timeout/Unknown/Skipped.
-   [ ] Buat execution summary.
-   [ ] Simpan execution dan execution items ke SQLite.
-   [ ] Pastikan UI tidak freeze.
-   [ ] Uji command yang berhasil.
-   [ ] Uji command dengan exit code non-zero.
-   [ ] Uji command yang menghasilkan stdout dan stderr.
-   [ ] Uji command yang tidak menghasilkan output.
-   [ ] Uji command yang berjalan lama.
-   [ ] Uji command timeout.
-   [ ] Uji pembatalan antrean.

**Acceptance criteria:** - Hanya command yang dicentang yang
dijalankan. - Command dijalankan berurutan. - Output muncul secara
real-time. - Exit code dan durasi ditampilkan. - Command berikutnya
tidak dijalankan setelah kegagalan fatal atau pembatalan jika kebijakan
stop-on-failure aktif. - Kegagalan tidak dilaporkan sebagai sukses. - UI
tetap responsif.

### Kebijakan kegagalan

Default versi awal: **Stop queue on failure**.

Jika satu command gagal atau timeout: - Tandai command tersebut sesuai
hasil aktual. - Hentikan antrean command berikutnya. - Tandai command
yang belum berjalan sebagai skipped. - Tampilkan ringkasan. - Pengguna
dapat menjalankan ulang command yang diperlukan.

Kebijakan ini mengurangi risiko command lanjutan berjalan ketika kondisi
server belum sesuai harapan.

## Phase 6 --- Console dan Evidence Export

**Tujuan:** Menyediakan output yang dapat dibaca dan disimpan sebagai
evidence.

-   [ ] Implementasikan console event renderer.
-   [ ] Implementasikan label INFO.
-   [ ] Implementasikan label COMMAND.
-   [ ] Implementasikan label STDOUT.
-   [ ] Implementasikan label STDERR.
-   [ ] Implementasikan label SUCCESS.
-   [ ] Implementasikan label WARNING.
-   [ ] Implementasikan label ERROR.
-   [ ] Implementasikan timestamp.
-   [ ] Implementasikan monospace font.
-   [ ] Implementasikan auto-scroll.
-   [ ] Implementasikan Copy All.
-   [ ] Implementasikan Clear Console.
-   [ ] Implementasikan TXT exporter.
-   [ ] Buat format evidence konsisten.
-   [ ] Sertakan server, port, username, waktu, command, stdout, stderr,
    exit code, durasi, dan status.
-   [ ] Jangan sertakan password atau secret.
-   [ ] Implementasikan native Save File dialog.
-   [ ] Buat default folder evidence.
-   [ ] Cegah overwrite tanpa konfirmasi.
-   [ ] Tangani permission error.
-   [ ] Uji encoding UTF-8.
-   [ ] Uji output multiline.
-   [ ] Uji evidence dari eksekusi partial/failed/cancelled.

**Acceptance criteria:** - Console mudah dibaca. - Setiap command
memiliki separator. - TXT berisi data yang sama dengan hasil eksekusi
yang ditampilkan. - Password dan secret tidak masuk evidence. - Pengguna
dapat menentukan lokasi file.

## Phase 7 --- Execution History

**Tujuan:** Memungkinkan pengguna melihat hasil eksekusi sebelumnya.

-   [ ] Buat halaman history.
-   [ ] Tampilkan waktu eksekusi.
-   [ ] Tampilkan server target.
-   [ ] Tampilkan jumlah command.
-   [ ] Tampilkan overall status.
-   [ ] Buat detail execution.
-   [ ] Tampilkan output per command.
-   [ ] Implementasikan filter server.
-   [ ] Implementasikan filter tanggal.
-   [ ] Implementasikan export ulang evidence.
-   [ ] Implementasikan retention policy sederhana.
-   [ ] Pastikan snapshot command tetap tersedia meski command asli
    diubah/dihapus.

**Acceptance criteria:** - Riwayat tetap tersedia setelah aplikasi
ditutup. - Detail execution dapat dibuka kembali. - Evidence dapat
dibuat ulang dari data history.

## Phase 8 --- Hardening dan Quality Assurance

**Tujuan:** Memastikan aplikasi aman, stabil, dan layak digunakan.

-   [ ] Review semua penggunaan credential.
-   [ ] Review host key verification.
-   [ ] Review error handling SSH.
-   [ ] Review timeout dan cancellation.
-   [ ] Review database transaction.
-   [ ] Review backup dan recovery.
-   [ ] Review path portable.
-   [ ] Review log agar tidak mengandung secret.
-   [ ] Uji 14 konfigurasi server.
-   [ ] Uji server dengan port berbeda.
-   [ ] Uji command yang berbeda per server.
-   [ ] Uji server offline.
-   [ ] Uji koneksi lambat.
-   [ ] Uji aplikasi ditutup saat idle.
-   [ ] Uji aplikasi ditutup saat eksekusi.
-   [ ] Uji folder aplikasi read-only.
-   [ ] Uji path dengan spasi.
-   [ ] Uji Windows 10.
-   [ ] Uji Windows 11.
-   [ ] Uji penggunaan database yang rusak.
-   [ ] Uji backup dan restore database.
-   [ ] Uji master password salah.
-   [ ] Uji host key berubah.
-   [ ] Uji evidence dengan output besar.
-   [ ] Uji tidak ada command dipilih.
-   [ ] Uji hanya satu command dipilih.
-   [ ] Uji semua command dipilih.
-   [ ] Uji stop-on-failure.

**Acceptance criteria:** - Tidak ada credential plaintext. - Tidak ada
auto-accept host key. - Tidak ada UI freeze selama SSH. - Tidak ada
false success. - Data lokal tidak hilang pada penggunaan normal. -
Aplikasi dapat dijalankan tanpa runtime tambahan.

## Phase 9 --- Release dan Packaging

**Tujuan:** Menghasilkan portable EXE yang siap digunakan.

-   [ ] Set version aplikasi.
-   [ ] Set application icon.
-   [ ] Atur release profile.
-   [ ] Aktifkan LTO.
-   [ ] Atur strip symbols.
-   [ ] Evaluasi ukuran binary.
-   [ ] Build target Windows x86_64 MSVC.
-   [ ] Pastikan tidak muncul console window.
-   [ ] Uji EXE di Windows bersih.
-   [ ] Buat folder distribusi.
-   [ ] Buat README penggunaan.
-   [ ] Buat panduan backup.
-   [ ] Buat panduan restore.
-   [ ] Buat panduan master password.
-   [ ] Buat checksum SHA-256.
-   [ ] Uji copy folder ke drive lain.
-   [ ] Uji menjalankan dari USB atau network location jika kebijakan
    mengizinkan.
-   [ ] Buat release package.

**Acceptance criteria:** - Distribusi tidak memerlukan installer. - EXE
berjalan di Windows target. - Folder data dibuat otomatis. - Database
dan evidence dapat ditulis. - Aplikasi dapat dipindahkan bersama
foldernya sesuai mekanisme credential. - Tidak ada dependency runtime
eksternal yang harus diinstal pengguna.

------------------------------------------------------------------------

## 15. Test Plan

### Functional tests

  -----------------------------------------------------------------------
  ID                      Test                    Expected result
  ----------------------- ----------------------- -----------------------
  F-001                   Buka aplikasi pertama   Database dan folder
                          kali                    dibuat

  F-002                   Tambah server           Server tersimpan

  F-003                   Edit server             Perubahan tersimpan

  F-004                   Hapus server            Server dihapus sesuai
                                                  aturan relasi

  F-005                   Tambah command          Command tersimpan pada
                                                  server yang benar

  F-006                   Pilih server lain       Command list berubah
                                                  sesuai server

  F-007                   Tidak pilih command     Run disabled

  F-008                   Pilih satu command      Run enabled

  F-009                   Pilih beberapa command  Semua command terpilih
                                                  masuk konfirmasi

  F-010                   Cancel confirmation     Tidak ada command
                                                  dieksekusi

  F-011                   Confirm execution       Command dijalankan
                                                  berurutan

  F-012                   Command sukses          Exit code dan status
                                                  tampil

  F-013                   Command gagal           Status failed tampil

  F-014                   Command timeout         Status timeout tampil

  F-015                   Export evidence         TXT dibuat

  F-016                   Clear console           Console kosong

  F-017                   Buka history            Eksekusi lama tampil

  F-018                   Restart aplikasi        Konfigurasi tetap
                                                  tersedia
  -----------------------------------------------------------------------

### Security tests

  -----------------------------------------------------------------------
  ID                      Test                    Expected result
  ----------------------- ----------------------- -----------------------
  S-001                   Periksa SQLite          Password tidak
                                                  plaintext

  S-002                   Master password salah   Credential tidak
                                                  terbuka

  S-003                   Host key berubah        Koneksi ditolak

  S-004                   Server baru             Fingerprint harus
                                                  diverifikasi

  S-005                   Export evidence         Tidak ada password

  S-006                   Application log         Tidak ada secret

  S-007                   Koneksi gagal           Error ditampilkan tanpa
                                                  membocorkan credential

  S-008                   Database dipindahkan    Dapat dibuka dengan
                                                  master password yang
                                                  benar
  -----------------------------------------------------------------------

### Operational tests

  -----------------------------------------------------------------------
  ID                      Test                    Expected result
  ----------------------- ----------------------- -----------------------
  O-001                   Server dengan port 22   Koneksi sesuai
                                                  konfigurasi

  O-002                   Server dengan port      Koneksi sesuai
                          non-default             konfigurasi

  O-003                   14 server tersimpan     Semua dapat dikelola

  O-004                   Server offline          Timeout/error jelas

  O-005                   Command output          Format tetap terbaca
                          multiline               

  O-006                   Command gagal di tengah Antrean berhenti sesuai
                          antrean                 kebijakan

  O-007                   Cancel queue            Command berikutnya
                                                  skipped

  O-008                   Windows tanpa Rust      EXE tetap berjalan
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 16. Release Acceptance Checklist

Versi 1.0 dapat dinyatakan siap setelah seluruh poin kritis berikut
terpenuhi:

-   [ ] Aplikasi berjalan sebagai Windows GUI tanpa terminal.
-   [ ] Aplikasi dapat menyimpan minimal 14 server.
-   [ ] Setiap server memiliki konfigurasi command sendiri.
-   [ ] Field IP, port, username, dan password berfungsi.
-   [ ] Password tersimpan terenkripsi.
-   [ ] SSH host key diverifikasi.
-   [ ] Test Connection berfungsi.
-   [ ] Command dapat ditambah, diedit, dan dihapus.
-   [ ] Checkbox mengontrol command yang dieksekusi.
-   [ ] Run disabled ketika tidak ada command terpilih.
-   [ ] Confirmation dialog berfungsi.
-   [ ] Command berjalan sequential.
-   [ ] Console menerima output secara real-time.
-   [ ] Separator antar-command konsisten.
-   [ ] stdout, stderr, exit code, dan durasi tersedia.
-   [ ] Status service tidak disimpulkan hanya dari restart command.
-   [ ] Timeout dan cancellation ditangani.
-   [ ] History tersimpan.
-   [ ] Evidence TXT dapat diekspor.
-   [ ] Evidence tidak mengandung credential.
-   [ ] Aplikasi berjalan tanpa installer.
-   [ ] Database berada di folder portable.
-   [ ] Backup dan restore diuji.
-   [ ] Pengujian dilakukan pada Windows target.

------------------------------------------------------------------------

## 17. Prioritas Implementasi

Urutan implementasi yang disarankan:

1.  Phase 0 --- Project Foundation.
2.  Phase 1 --- UI Skeleton.
3.  Phase 2 --- SQLite Persistence.
4.  Phase 3 --- Credential Security.
5.  Phase 4 --- SSH Connection.
6.  Phase 5 --- Command Execution Engine.
7.  Phase 6 --- Console dan Evidence Export.
8.  Phase 7 --- Execution History.
9.  Phase 8 --- Hardening dan QA.
10. Phase 9 --- Release dan Packaging.

Jangan mulai dengan seluruh fitur sekaligus. Pastikan setiap fase
memiliki acceptance criteria yang lulus sebelum fase berikutnya dimulai.

### Milestone

  Milestone   Hasil
  ----------- ----------------------------------------
  M1          GUI skeleton berjalan
  M2          Server dan command tersimpan di SQLite
  M3          Credential store aman
  M4          SSH Test Connection berhasil
  M5          Sequential command execution berhasil
  M6          Console dan TXT evidence berhasil
  M7          History dan hardening selesai
  M8          Portable EXE release

------------------------------------------------------------------------

## 18. Catatan untuk AI Coding Agent

Dokumen ini menjadi sumber acuan utama implementasi.

### Aturan kerja

1.  Baca `BLUEPRINT.md` sebelum mengubah kode.
2.  Implementasikan satu fase dalam satu waktu.
3.  Jangan melewati acceptance criteria.
4.  Jangan membuat fitur di luar scope tanpa persetujuan.
5.  Jangan mengganti stack teknologi tanpa alasan teknis yang
    dijelaskan.
6.  Jangan mengimplementasikan SSH host key auto-accept.
7.  Jangan menyimpan password plaintext.
8.  Jangan mencatat password ke log, console, atau evidence.
9.  Jangan memblokir UI thread dengan operasi SSH atau database yang
    lama.
10. Gunakan error handling eksplisit.
11. Tambahkan unit test untuk domain logic dan repository.
12. Tambahkan integration test untuk execution flow dengan SSH test
    server atau mock yang sesuai.
13. Update checklist fase di dokumen ini setelah pekerjaan benar-benar
    selesai.
14. Jangan menandai task selesai hanya karena kode telah ditulis;
    jalankan build dan test yang relevan.
15. Jangan melakukan destructive operation pada server nyata selama
    development test tanpa persetujuan eksplisit.

### Cara memulai

Mulai dari Phase 0 dan Phase 1 saja:

-   Periksa toolchain Rust dan target Windows.
-   Buat struktur project minimum.
-   Buat main window egui.
-   Buat server list, form koneksi, command list, checkbox, Run button,
    dan console mock.
-   Pastikan Run button mengikuti state checkbox.
-   Pastikan tidak ada console window yang muncul.
-   Jalankan `cargo check` dan build aplikasi.
-   Laporkan file yang dibuat, hasil build, hasil test, dan kendala.

Setelah Phase 0 dan Phase 1 lulus, lanjutkan ke Phase 2. Jangan
mengimplementasikan SSH sebelum UI dan model data dasar disepakati.

------------------------------------------------------------------------

## 19. Keputusan Desain yang Dikunci untuk Versi 1.0

  Area                Keputusan
  ------------------- ---------------------------------------------
  Product             RIM Command Runner
  Platform            Windows 10/11 x86_64
  Distribution        Portable folder + EXE
  UI                  egui/eframe
  Language            Rust
  SSH                 russh
  Async               Tokio
  Local database      SQLite
  Server count        Minimal 14, tidak dibatasi secara hardcoded
  Connection fields   IP/hostname, port, username, password
  Command ownership   Command list per server
  Selection           Checkbox per command
  Run behavior        Disabled jika tidak ada pilihan
  Execution           Sequential
  Output              Embedded GUI console
  Output capture      stdout, stderr, exit status, duration
  Failure policy      Stop queue on failure
  Evidence            Export TXT
  Credential          Encrypted with user master password
  SSH trust           Verified host key
  Installer           Tidak diperlukan
  Remote agent        Tidak diperlukan

**End of Blueprint.**


---

## 20. Addendum v1.1 — Category dan Tag

Penambahan ini menjadi bagian dari scope versi 1.0 sebelum implementasi dimulai:

- Setiap command memiliki satu category opsional.
- Setiap command dapat memiliki banyak tag.
- Category dan tag dapat digunakan ulang pada command di server mana pun.
- Command list mendukung filter category, filter tag, dan pencarian teks.
- Filter berlaku hanya pada server yang sedang dipilih.
- Checkbox selection harus tetap konsisten ketika filter berubah.
- UI harus menampilkan jumlah command terpilih, termasuk item yang sedang tersembunyi oleh filter.
- `Select All` memilih item yang sedang terlihat saja; `Deselect All` juga berlaku pada item terlihat. Jika diperlukan, sediakan aksi terpisah untuk memilih semua command tanpa memedulikan filter.
- Database menggunakan tabel `categories`, `tags`, dan `command_tags`, serta `category_id` pada `commands`.
- Tambahkan migration dan test untuk CRUD, relasi, filter, serta persistensi category/tag.

