# Nusa Island

Panel desktop berbasis Rust untuk mengontrol musik, volume, dan notifikasi dari tepi atas layar Linux Mint.

**[Unduh installer Nusa Island v1.4.0 (.deb)](https://raw.githubusercontent.com/Tbktekno/nusa-island/main/downloads/nusa-island_1.4.0_amd64.deb)**

SHA-256 `98cf046d8169b871036d5b961749c618e3b7f393e14d799008306c6bc4115e4a`

Ditujukan untuk Linux Mint Cinnamon 22.x dengan sesi X11 dan prosesor Intel atau AMD 64-bit.

![Mode ringkas](mini.png)

![Kontrol Spotify](panel.png)

![Halaman notifikasi](notifikasi.png)

## Instalasi dan pembaruan

Tutup Nusa Island jika sedang berjalan. Buka terminal di folder tempat installer diunduh dan jalankan perintah berikut. APT akan memasang dependensi yang diperlukan.

```bash
sudo apt install ./nusa-island_1.4.0_amd64.deb
```

Buka **Nusa Island** dari menu aplikasi atau jalankan `nusa-island`. Untuk menjalankannya saat login, tambahkan perintah tersebut ke **Startup Applications**. Gunakan `sudo apt remove nusa-island` untuk menghapus aplikasi.

## Cara menggunakan

Saat tidak ada musik yang diputar atau lagu dijeda, klik judul di mode ringkas atau kartu lagu di halaman musik untuk membuka Spotify yang sudah terpasang. Klik jam untuk memperluas panel. Pintasan ini tidak memulai pemutaran otomatis.

Panel mulai bersembunyi 1.000 ms setelah kursor keluar dari mode ringkas atau diperluas. Kembali sebelum jeda berakhir untuk membatalkannya. Arahkan kursor ke tepi paling atas di tengah monitor utama untuk menampilkan kembali mode ringkas. Notifikasi baru yang diterima akan menampilkan panel selama empat detik.

Klik di luar panel untuk langsung meringkasnya. Ikon gelombang di kiri judul bergerak saat pemutar berstatus aktif dan berhenti saat dijeda. Klik kapsul untuk membuka, jam untuk meringkas, × untuk keluar. Panel menggantung di tepi atas monitor utama. Ukurannya saat terbuka 600 × 192 piksel logis. Seret ke kiri untuk notifikasi dan ke kanan untuk musik. Bisa juga klik titik di bawah atau gunakan gulir touchpad. Klik kapsul saat judul pemberitahuan tampil untuk langsung membuka notifikasi. Gunakan satu instans saja.

- Pemutar MPRIS yang sedang bermain mendapat prioritas. Tombol tengah mengubah status putar. Tombol di sampingnya berpindah lagu jika pemutar mendukung. Warna mengikuti nama aplikasi melalui palet bawaan. Gelombang dekoratif mengikuti status putar.
- Klik persentase untuk membisukan atau mengaktifkan suara. Tombol plus dan minus mengubah volume perangkat keluaran utama sebesar 5 poin persentase. PulseAudio dapat mengizinkan volume di atas 100%.
- Klik baris notifikasi untuk melihat item berikutnya. Hapus membuang item terpilih dan Semua mengosongkan daftar. Jeda menghentikan penambahan item di Nusa. Notifikasi sistem tetap berjalan. Judul dapat terlihat di layar selama empat detik. Nusa membaca panggilan Notify lewat dbus-monitor dan hanya menyimpan hingga 20 pasangan aplikasi dan judul di RAM. Kebijakan D-Bus dapat membatasi akses.
- Periksa pemutar dengan playerctl -l dan perangkat suara dengan pactl info. Spotify web biasanya terdeteksi sebagai browser.

## Kompilasi

Kode aplikasi Rust 2021 dengan FFI GTK 3, Cairo dan Pango. Gunakan Rust 1.85 atau lebih baru dan Cargo. Di Mint 22 pasang dependensi dengan

    sudo apt install build-essential libgtk-3-dev libxi-dev playerctl pulseaudio-utils dbus-bin
    cargo test
    cargo build --release
    ./target/release/nusa-island

Opsi --preview menulis ulang mini.png, panel.png dan notifikasi.png di direktori aktif dengan data contoh. Untuk membuat paket dari direktori sumber, jalankan setelah build

    install -Dm755 target/release/nusa-island package/usr/bin/nusa-island
    install -Dm644 nusa-island.desktop package/usr/share/applications/nusa-island.desktop
    install -Dm644 nusa-island.svg package/usr/share/icons/hicolor/scalable/apps/nusa-island.svg
    dpkg-deb --root-owner-group --build package nusa-island_1.4.0_amd64.deb
