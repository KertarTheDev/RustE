# RustE

[English](../../README.md) · [Bahasa lain](../../README.md#languages)

RustE adalah runtime yang ditulis dengan Rust untuk agen AI yang dapat memakai tool. Agen bisa dijalankan secara lokal lewat terminal. Kalau ingin memakai runtime ini di aplikasi Rust sendiri, gunakan SDK dan tentukan tool serta penyimpanan yang sesuai dengan aplikasi Anda.

## Yang bisa dilakukan

- Atur direktori kerja, prompt sistem, endpoint model, dan tool yang boleh dipakai dalam satu profil. Periksa dan setujui izin yang berlaku lewat terminal. Setelah itu, profil tersebut bisa dipakai secara interaktif atau untuk otomatisasi tanpa terminal.
- Beri agen akses untuk menampilkan daftar, membaca, dan mencari berkas proyek. Aktifkan izin tulis bila perlu. Jurnal ruang kerja membantu membatalkan perubahan yang didukung.
- Tambahkan tool MCP lokal dengan akses sistem berkas yang terisolasi. Koneksi langsung ke jaringan perlu persetujuan khusus. Metadata koneksi dicatat dalam laporan privat. Memulai RustE, memeriksa profil, dan menyetujuinya bisa dilakukan secara offline.

## Mulai di Linux

Unduh arsip Linux x86-64 dan `SHA256SUMS` dari [rilis GitHub](https://github.com/KertarTheDev/RustE/releases). Biner v0.1.0 memerlukan glibc 2.39 atau yang lebih baru serta kernel yang mendukung `openat2` dan procfs. Tool bawaan dapat digunakan tanpa Bubblewrap atau slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

Di `ruste.toml`, isi `model.base_url` dengan alamat server inferensi yang kompatibel dengan OpenAI dan `model.model` dengan nama modelnya. Untuk server yang berjalan di komputer sendiri, contoh alamatnya adalah `http://127.0.0.1:8080/v1`. Jika server meminta kunci API, atur variabel lingkungan `RUSTE_API_KEY`. Tulis instruksi untuk agen di `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Saat diminta, tinjau dan setujui profil, lalu ketik tugas pertama. [Panduan pengguna berbahasa Inggris](../user.md) menjelaskan cara menjalankan profil tanpa terminal, membatalkan perubahan, dan menyiapkan ekstensi MCP.

## Gunakan RustE di aplikasi Anda

SDK offline berisi pustaka RustE, dependensi yang versinya sudah dikunci, dan aplikasi contoh yang berdiri sendiri. Ekstrak SDK lalu jalankan contoh echo ini dengan Rust 1.89 atau yang lebih baru. Contoh ini bisa berjalan tanpa server model.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Panduan integrasi](../embedding.md) · [Konfigurasi](../configuration.md) · [Proses rilis](../release.md)

## Proyek dan dukungan

RustE memakai lisensi MIT. Komponen yang berasal dari Pi tetap menyertakan pemberitahuan hak cipta dan rujukan sumbernya. Dependensi pihak ketiga mengikuti lisensi masing-masing.

[Catatan perubahan](../../CHANGELOG.md) · [Cara berkontribusi](../../CONTRIBUTING.md) · [Pedoman perilaku](../../CODE_OF_CONDUCT.md) · [Laporkan masalah keamanan](../../SECURITY.md) · [Lisensi](../../LICENSE) · [Atribusi](../attribution.md)
