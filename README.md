# Nusa Island

Panel desktop berbasis Rust untuk mengontrol musik, volume, dan notifikasi dari tepi atas layar Linux Mint.

**[Unduh installer Nusa Island v1.9.1 (.deb)](downloads/nusa-island_1.9.1_amd64.deb)**

SHA-256 `07c3fdc7708fee0ba68d9fbc3a77254595eb21aa986b635297d778a7c049a101`

Untuk pembaruan melalui terminal, lihat [panduan APT](apt/README.md). Instalasi lewat APT memerlukan publikasi pertama yang berhasil di GitHub Actions.

Ditujukan untuk Linux Mint Cinnamon 22.x dengan sesi X11 dan prosesor Intel atau AMD 64-bit.

![Mode ringkas](mini.png)

![Saat pengisi daya terhubung](charging.png)

Saat pengisi daya terhubung, ikon baterai menampilkan petir. Panjang cincin hijau mengikuti persentase baterai.

![Kontrol Spotify](panel.png)

![Halaman notifikasi](notifikasi.png)

## Instalasi dan pembaruan

Tutup Nusa Island jika sedang berjalan. Buka terminal di folder tempat installer diunduh dan jalankan perintah berikut. APT akan memasang dependensi yang diperlukan.

```bash
sudo apt install ./nusa-island_1.9.1_amd64.deb
```

Buka **Nusa Island** dari menu aplikasi atau jalankan `nusa-island`. Untuk menjalankannya saat login, tambahkan perintah tersebut ke **Startup Applications**. Gunakan `sudo apt remove nusa-island` untuk menghapus aplikasi.

## Cara menggunakan

Saat musik berhenti atau dijeda, panel membuka notifikasi. Mode ringkas menampilkan baterai dan jam, atau jumlah notifikasi dan jam jika baterai tidak tersedia. Geser ke kanan ke halaman musik lalu klik kartu lagu untuk membuka Spotify.

Panel mulai bersembunyi 1.000 ms setelah kursor keluar dari mode ringkas atau diperluas. Kembali sebelum jeda berakhir untuk membatalkannya. Arahkan kursor ke tepi paling atas di tengah monitor utama untuk menampilkan kembali mode ringkas. Notifikasi baru yang diterima akan menampilkan panel selama empat detik.

Klik di luar panel untuk langsung meringkasnya. Ikon gelombang di kiri judul bergerak saat pemutar berstatus aktif dan berhenti saat dijeda. Klik kapsul untuk membuka, jam untuk meringkas, × untuk keluar. Panel menggantung di tepi atas monitor utama. Ukurannya saat terbuka 530 × 168 piksel logis. Seret ke kiri atau kanan untuk berpindah satu halaman. Bisa juga klik titik di bawah atau gunakan gulir touchpad. Klik kapsul saat judul pemberitahuan tampil untuk langsung membuka notifikasi. Gunakan satu instans saja.

- Pemutar MPRIS yang sedang bermain mendapat prioritas. Tombol tengah mengubah status putar. Tombol di sampingnya berpindah lagu jika pemutar mendukung. Warna mengikuti nama aplikasi melalui palet bawaan. Gelombang dekoratif mengikuti status putar.
- Klik persentase untuk membisukan atau mengaktifkan suara. Tombol plus dan minus mengubah volume perangkat keluaran utama sebesar 5 poin persentase. PulseAudio dapat mengizinkan volume di atas 100%.
- Klik baris notifikasi untuk melihat item berikutnya. Hapus membuang item terpilih dan Kosongkan mengosongkan daftar. Jeda menghentikan penambahan item di Nusa. Notifikasi sistem tetap berjalan. Judul dapat terlihat di layar selama empat detik. Nusa membaca panggilan Notify lewat dbus-monitor dan hanya menyimpan hingga 20 pasangan aplikasi dan judul di RAM. Kebijakan D-Bus dapat membatasi akses.
- Periksa pemutar dengan playerctl -l dan perangkat suara dengan pactl info. Spotify web biasanya terdeteksi sebagai browser.

## Kompilasi

Kode aplikasi Rust 2021 dengan FFI GTK 3, Cairo dan Pango. Gunakan Rust 1.85 atau lebih baru dan Cargo. Di Mint 22 pasang dependensi dengan

    sudo apt install build-essential libgtk-3-dev libxi-dev playerctl pulseaudio-utils dbus-bin
    cargo test
    cargo build --release
    ./target/release/nusa-island

Opsi --preview menulis ulang enam PNG pratinjau di direktori aktif dengan data contoh. Untuk membuat paket dari direktori sumber, jalankan setelah build

    install -Dm755 target/release/nusa-island package/usr/bin/nusa-island
    install -Dm644 nusa-island.desktop package/usr/share/applications/nusa-island.desktop
    install -Dm644 nusa-island.svg package/usr/share/icons/hicolor/scalable/apps/nusa-island.svg
    dpkg-deb --root-owner-group --build package nusa-island_1.9.1_amd64.deb

## Halaman tambahan

Pilih titik di bawah panel atau geser antarhalaman Musik, Notifikasi, Koneksi, Sistem, dan Kontrol cepat.

![Koneksi](koneksi.png)

Klik Wi-Fi atau Bluetooth untuk menyalakan atau mematikan radio. Mematikan radio memutus koneksi aktif. Tombol bawah membuka pengaturan jaringan Cinnamon dan Blueman.

![Sistem](sistem.png)

Suhu adalah nilai tertinggi dari sensor CPU atau SoC yang dikenali di sysfs. CPU menampilkan rata-rata pemakaian antarsampel, RAM dihitung dari MemAvailable. Tanda — berarti data belum tersedia. Tombol Monitor sistem membuka GNOME System Monitor.

![Kontrol cepat](kontrol.png)

Klik Wi-Fi, Bluetooth, atau Mikrofon untuk mengubah status. Pesawat memakai rfkill untuk memblokir semua radio. Mematikannya membuka semua blokir perangkat lunak, termasuk yang sudah ada sebelumnya. Audio membuka pengaturan suara. Tetap tampil menonaktifkan auto-hide selama sesi ini. Klik atau seret slider kiri untuk kecerahan (10–100%) dan kanan untuk volume (0–100%). Lepaskan untuk menerapkan nilai. Mengatur volume di atas nol juga membuka senyap.

Fitur tambahan menggunakan network-manager, bluez, blueman, rfkill, brightnessctl dan gnome-system-monitor. APT biasanya memasang paket rekomendasi ini. Ketersediaan bergantung pada perangkat, izin pengguna dan sesi Cinnamon. Pratinjau memakai data contoh.

## Desain dan ikon

Panel memakai garis pemisah tipis dan sakelar langsung untuk mengurangi jumlah kotak. Desain mengikuti panduan [Unslop](https://github.com/heydamir/unslop). Delapan ikon dibuat dengan [Generate Icons](https://github.com/sergiobanhos/generate-icons) dan digambar lewat Cairo di Rust. Buka [katalog ikon](icons/catalog.html) di peramban untuk melihat bentuknya.

## Pemutar dan kecerahan v1.9.1

Piringan hitam di kanan pemutar berputar saat lagu diputar dan berhenti di posisi terakhir saat dijeda.

Di Kontrol cepat, geser slider matahari lalu lepaskan. Untuk layar internal, aplikasi membaca /sys/class/backlight dan menggunakan brightnessctl atau systemd-logind. Jika tidak ada lampu latar yang terdeteksi, aplikasi memakai xrandr dari paket x11-xserver-utils untuk meredupkan gambar monitor utama X11. Cara ini mengubah gamma, dapat memengaruhi profil warna dan tidak mengurangi daya lampu latar. Kembalikan ke 100% untuk menonaktifkan peredupan.
