SOCIAL HUB V3 — OPTIMIZED PWA

Isi paket:
- index.html: aplikasi launcher
- manifest.webmanifest: identitas dan konfigurasi PWA
- sw.js: cache aset inti, fallback offline, dan pembaruan service worker
- icons/: ikon 192px, 512px, dan maskable
- README-ID.txt: panduan instalasi

CARA INSTAL DI ANDROID
1. Ekstrak ZIP di komputer atau perangkat yang mendukung unggah folder.
2. Upload folder social-hub-v3 ke hosting HTTPS (misalnya Netlify Drop atau GitHub Pages).
   Pastikan index.html, manifest.webmanifest, sw.js, dan folder icons berada di root situs.
3. Buka URL HTTPS situs itu di Chrome Android.
4. Pilih menu ⋮ > Instal aplikasi / Tambahkan ke layar utama.
   Jika tombol Install tampil di halaman, tekan tombol tersebut.

PENTING
- PWA tidak dapat dipasang langsung dari file:// atau file ZIP.
- Hosting HTTPS wajib agar service worker dan instalasi PWA berfungsi.
- Tampilan launcher dan aset inti dapat di-cache untuk akses offline setelah kunjungan pertama.
- Membuka situs media sosial tetap membutuhkan koneksi internet.
- Data pintasan kustom tersimpan di localStorage browser. Gunakan Ekspor Backup secara berkala.
- Pengujian Lighthouse belum dilakukan; performa nyata bergantung pada perangkat dan hosting.
