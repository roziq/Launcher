SOCIAL HUB V3.2 — PWA UNTUK GITHUB PAGES

Paket ini disiapkan khusus untuk alamat:
https://roziq.github.io/Launcher/

PENTING: unggah ISI folder social-hub-v3 ke ROOT repository GitHub bernama Launcher.
Jangan mengunggah folder social-hub-v3 sebagai satu folder di dalam repository.

Struktur repository yang benar:
Launcher/
  index.html
  manifest.webmanifest
  sw.js
  icons/
    icon-192.png
    icon-512.png
    icon-512-maskable.png

LANGKAH PEMASANGAN
1. Buka repository GitHub yang menerbitkan roziq.github.io/Launcher/.
2. Pastikan index.html, manifest.webmanifest, dan sw.js berada langsung di root repository.
3. Pastikan folder icons berada di root repository dan berisi tiga ikon PNG.
4. Commit perubahan dan tunggu GitHub Pages selesai menerbitkan situs.
5. Di Android, buka Chrome lalu buka https://roziq.github.io/Launcher/.
6. Muat ulang halaman. Jika sebelumnya pernah membuka versi lama, tutup tab lama dan buka kembali.
7. Buka menu Chrome (⋮). Pilih Instal aplikasi jika tersedia.

PEMERIKSAAN JIKA MASIH TIDAK BISA DIINSTAL
- Pastikan semua file di atas bisa dibuka dari URL situs tanpa halaman 404.
- URL manifest: https://roziq.github.io/Launcher/manifest.webmanifest
- URL service worker: https://roziq.github.io/Launcher/sw.js
- URL ikon: https://roziq.github.io/Launcher/icons/icon-192.png
- Jangan gunakan file:// atau membuka index.html langsung dari penyimpanan HP.
- Setelah perubahan terbit, hapus data situs lama untuk alamat roziq.github.io jika Chrome masih memakai cache lama, lalu buka ulang.
- Di Chrome desktop, DevTools > Application dapat memeriksa Manifest dan Service Workers.

FITUR
- Launcher responsif bertema gelap.
- Pencarian dan filter kategori.
- Tambah, atur urutan, dan hapus pintasan kustom.
- Ekspor/impor backup JSON.
- Cache aset inti dan fallback halaman saat offline.

CATATAN
Social Hub hanya menyimpan aset launcher untuk akses offline. Membuka layanan sosial tetap memerlukan internet.
Data pintasan kustom disimpan lokal pada browser/perangkat. Gunakan backup secara berkala.

VERSI RUST (3.4)
Logika aplikasi ada di src/lib.rs. Folder pkg/ berisi hasil kompilasi; unggah juga ke root repository.
Build ulang setelah mengubah kode Rust:
  rustup target add wasm32-unknown-unknown
  cargo install wasm-bindgen-cli --version 0.2.100 --locked
  cargo build --release --target wasm32-unknown-unknown
  wasm-bindgen --target web --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/social_hub.wasm
Setelah build, naikkan nama CACHE di sw.js. Folder target/ tidak perlu di-commit.
