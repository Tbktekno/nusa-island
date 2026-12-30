# Nusa Island

Panel untuk **Linux Mint Cinnamon 22.x · X11 · amd64**. Kontrol musik, baca notifikasi, dan atur perangkat dari tepi atas layar.

**[Unduh installer v1.16.0 (.deb)](https://github.com/Tbktekno/nusa-island/releases/download/v1.16.0/nusa-island_1.16.0_amd64.deb)** · [Catatan rilis](https://github.com/Tbktekno/nusa-island/releases/tag/v1.16.0) · [Instal lewat APT](#instal-lewat-apt)

![Pemutar musik dengan tema Liquid Glass](glass.png)

## Instal lewat APT

Pilih cara ini untuk menerima pembaruan melalui Update Manager atau terminal. Jika sebelumnya memasang berkas .deb, jalankan langkah ini sekali untuk mendaftarkan sumber APT tanpa menghapus aplikasi.

```bash
sudo apt install curl gnupg gpgv
curl -fsSL https://tbktekno.github.io/nusa-island/install.sh -o nusa-install.sh && less nusa-install.sh
```

Periksa isi skrip dan cocokkan nilai `expected` dengan fingerprint publik `ED3D94AB540E8282E04BB0F692D22023B5020D38`. Tekan **Q** untuk keluar dari pembaca, lalu jalankan

```bash
bash nusa-install.sh
apt-cache policy nusa-island
```

Pastikan daftar versi memuat `tbktekno.github.io/nusa-island`. Jika hanya muncul `/var/lib/dpkg/status`, periksa kembali hasil instalasi dan pesan dari `sudo apt update`.

Untuk memperbarui Nusa Island saja, jalankan

```bash
sudo apt update && sudo apt install --only-upgrade nusa-island
```

Tutup dan buka kembali Nusa Island setelah pembaruan.

## Instal manual dari GitHub Releases

Buka terminal di folder unduhan. Perintah pertama memeriksa checksum installer rilis manual.

```bash
echo '3c0516ac55646b8ac5eaa6708c07fe2756bdb3cc825ddff0001fc9b33539f00d  nusa-island_1.16.0_amd64.deb' | sha256sum -c - &&
sudo apt install ./nusa-island_1.16.0_amd64.deb
```

Buka **Nusa Island** dari menu aplikasi atau jalankan `nusa-island`. Untuk menjalankannya saat login, tambahkan perintah tersebut ke **Startup Applications**. Gunakan `sudo apt remove nusa-island` untuk menghapus aplikasi.

## Pengaturan dan personalisasi

Klik roda gigi di samping ×. Gunakan ↑ dan ↓ untuk berpindah baris, lalu ← dan → untuk memilih tab atau mengubah nilai. Enter atau Spasi mengaktifkan pilihan. Esc menutup Pengaturan.

- **Tampilan** mengatur Default atau Liquid Glass, opasitas, serta ukuran Compact (85%), Normal (100%), atau Large (115%).
- **Perilaku** mengatur jeda sembunyi 500, 1.000, 2.000 ms atau Nonaktif dan durasi notifikasi 2, 4, atau 6 detik.
- **Posisi** mengatur perataan kiri, tengah, atau kanan pada monitor utama. Atur jarak atas 0–120 px agar panel berada di bawah bilah Cinnamon. Saat tersembunyi, arahkan kursor ke garis pemicu di posisi baru.
- **Halaman** mengatur enam halaman. Setidaknya satu harus aktif. Jika halaman tujuan disembunyikan, Nusa membuka halaman aktif pertama. Menyembunyikan halaman Notifikasi tidak menghentikan penerimaan pesan.

Perubahan tersimpan secara atomik di `$XDG_CONFIG_HOME/nusa-island/config.json` atau `~/.config/nusa-island/config.json`. Nusa membaca file lama `theme` dan `opacity` saat konfigurasi baru belum tersedia. **Reset ke Default** mengembalikan tema Default, opasitas 60%, ukuran Normal, posisi tengah tanpa jarak, semua halaman aktif, jeda 1 detik dan notifikasi 4 detik.

![Pengaturan tema](settings.png)

Liquid Glass memburamkan area di belakang panel memakai XComposite. Opasitas lapisan kaca mulai dari 60%. Seret slider untuk memilih 10–100% atau gunakan panah kiri dan kanan pada baris opasitas. Pada latar terang, Nusa memperkuat lapisan gelap agar tulisan terbaca. Di bawah 40%, teks dan ikon mendapat bayangan halus. Jika compositor X11 atau gambar XComposite tidak tersedia, panel memakai latar solid sampai kaca bisa ditampilkan kembali. Nilai opasitas tersimpan tetap sama.

![Uji blur pada latar berpola](blur.png)

## Mode ringkas

![Mode ringkas](mini.png)

![Saat pengisi daya terhubung](charging.png)

Saat pengisi daya terhubung, ikon baterai menampilkan petir. Panjang cincin hijau mengikuti persentase baterai.

![Kontrol Spotify](panel.png)

![Halaman notifikasi](notifikasi.png)

## Cara menggunakan

Setelah panel terbuka, gunakan **Tab** atau **Shift+Tab** untuk memindahkan bingkai fokus. Tekan **Enter** atau **Spasi** untuk mengaktifkan tombol. Gunakan **← / →** untuk berpindah halaman dan **↑ / ↓** untuk mengatur slider yang sedang dipilih. **Esc** menutup Pengaturan terlebih dahulu, lalu meringkas panel.

Garis tipis di bawah panel menunjukkan sisa waktu sebelum panel bersembunyi. Saat lagu dijeda, putaran piringan melambat hingga berhenti.

Saat musik berhenti atau dijeda, panel membuka notifikasi. Mode ringkas menampilkan baterai dan jam, atau jumlah notifikasi dan jam jika baterai tidak tersedia. Geser ke kanan ke halaman musik lalu klik judul lagu untuk membuka Spotify.

Secara bawaan, panel mulai bersembunyi 1.000 ms setelah kursor keluar dari mode ringkas atau diperluas. Kembali sebelum jeda berakhir untuk membatalkannya. Arahkan kursor ke tepi paling atas di tengah monitor utama untuk menampilkan kembali mode ringkas. Notifikasi baru yang diterima akan menampilkan panel selama empat detik.

Klik di luar panel untuk langsung meringkasnya. Ikon gelombang di kiri judul bergerak saat pemutar berstatus aktif dan berhenti saat dijeda. Klik kapsul untuk membuka, jam untuk meringkas, × untuk keluar. Panel menggantung di tepi atas monitor utama. Ukuran Normal saat terbuka 530 × 168 piksel logis. Seret ke kiri atau kanan untuk berpindah satu halaman. Bisa juga klik titik di bawah atau gunakan gulir touchpad. Klik kapsul saat judul pemberitahuan tampil untuk langsung membuka notifikasi. Gunakan satu instans saja.

- Jika beberapa pemutar MPRIS tersedia, klik nama pemutar di atas untuk berpindah. Pilihan berlaku hingga pemutar keluar atau Nusa dimulai ulang. Klik atau seret garis waktu untuk mencari posisi jika durasi dan posisi tersedia. Saat garis waktu mendapat fokus, ↑ dan ↓ menggeser lima detik. Dukungan seek bergantung pada pemutar.
- Sampul di tengah piringan memakai berkas lokal `file:///` hingga 8 MiB. Nusa menyimpan satu gambar mini di RAM. Tautan web dan gambar yang gagal dibuka memakai warna pemutar.
- Secara bawaan pemutar MPRIS yang sedang bermain mendapat prioritas. Tombol tengah mengubah status putar. Tombol di sampingnya berpindah lagu jika pemutar mendukung. Warna mengikuti nama aplikasi melalui palet bawaan. Gelombang dekoratif mengikuti status putar.
- Volume diatur melalui slider kanan di Kontrol Cepat. Piringan hitam tetap terlihat dan diam saat tidak ada lagu.
- Klik teks notifikasi untuk membuka detail. Klik lagi untuk membaca halaman berikutnya sampai selesai. Tombol › menandai pesan sebagai dibaca dan berpindah ke pesan berikutnya. Klik **Semua** untuk memfilter pesan yang belum dibaca. **Hapus** membuang pesan terpilih dan **Kosongkan** menghapus seluruh riwayat termasuk pesan yang tersembunyi oleh filter.
- **Jeda** menghentikan penerimaan di Nusa saja. Nusa membaca panggilan Notify melalui dbus-monitor dan menyimpan hingga 20 notifikasi di RAM, termasuk judul, isi (masing-masing hingga 1.024 karakter), nama aplikasi, nama ikon, waktu, dan status baca. Judul dapat tampil sesuai durasi pilihan. Kebijakan D-Bus dapat membatasi akses.
- Periksa pemutar dengan playerctl -l dan perangkat suara dengan pactl info. Spotify web biasanya terdeteksi sebagai browser.

## Halaman tambahan

Pilih titik di bawah panel atau geser antarhalaman Musik, Notifikasi, Koneksi, Sistem, Kontrol cepat, dan Cuaca.

![Koneksi](koneksi.png)

Persentase Wi-Fi menunjukkan kekuatan sinyal. Bluetooth menampilkan perangkat pertama yang terhubung dan sisa baterai jika dilaporkan oleh BlueZ atau UPower. Klik Wi-Fi atau Bluetooth untuk menyalakan atau mematikan radio. Mematikan radio memutus koneksi aktif. Tombol bawah membuka pengaturan jaringan Cinnamon dan Blueman.

![Sistem](sistem.png)

Grafik CPU dan RAM menyimpan hingga 60 sampel terakhir selama satu menit. Sorotan menandai core dengan frekuensi tertinggi, termasuk jika beberapa core sama cepat. Ikon chip bernomor di bawah indikator Sistem menampilkan frekuensi setiap core. Klik panah kiri atau kanan untuk melihat empat core berikutnya atau sebelumnya. Nusa membaca frekuensi sekitar sekali per detik dari `cpuinfo_cur_freq`, lalu `scaling_cur_freq` atau `/proc/cpuinfo` jika diperlukan. Nilai bisa berupa estimasi driver. Thread pada satu core fisik dikelompokkan berdasarkan soket dan ID core, dengan frekuensi tertinggi yang dilaporkan. Jika topologi tidak tersedia, setiap CPU logis ditampilkan terpisah.

![Contoh frekuensi per core](cores.png)

Cincin suhu mencapai satu putaran pada 100 °C. CPU dan RAM mencapai satu putaran pada 100%. Seluruh busur dan ikon berubah serempak dari hijau ke kuning pada 60 lalu merah mulai 90. Skala warna ini hanya panduan visual. Angka suhu tetap menunjukkan nilai sensor meski melebihi 100 °C.

Suhu adalah nilai tertinggi dari sensor CPU atau SoC yang dikenali di sysfs. CPU menampilkan rata-rata pemakaian antarsampel, RAM dihitung dari MemAvailable. Tanda — berarti data belum tersedia.

![Kontrol cepat](kontrol.png)

Persentase diperbarui saat slider digeser. Ikon pin di sudut kapsul menunjukkan **Tetap tampil** aktif.

Klik Wi-Fi, Bluetooth, atau Mikrofon untuk mengubah status. Pesawat memakai rfkill untuk memblokir semua radio. Mematikannya membuka semua blokir perangkat lunak, termasuk yang sudah ada sebelumnya. Audio membuka pengaturan suara. Tetap tampil menonaktifkan auto-hide selama sesi ini. Klik atau seret slider kiri untuk kecerahan (10–100%) dan kanan untuk volume (0–100%). Lepaskan untuk menerapkan nilai. Mengatur volume di atas nol juga membuka senyap.

Fitur tambahan menggunakan network-manager, bluez, blueman, rfkill, brightnessctl. APT biasanya memasang paket rekomendasi ini. Ketersediaan bergantung pada perangkat, izin pengguna dan sesi Cinnamon. Pratinjau memakai data contoh.

## Desain dan ikon

Panel memakai garis pemisah tipis dan sakelar langsung untuk mengurangi jumlah kotak. Desain mengikuti panduan [Unslop](https://github.com/heydamir/unslop). Delapan ikon dibuat dengan [Generate Icons](https://github.com/sergiobanhos/generate-icons) dan digambar lewat Cairo di Rust. Buka [katalog ikon](icons/catalog.html) di peramban untuk melihat bentuknya.

## Pemutar dan kecerahan

Piringan hitam di kanan pemutar berputar saat lagu diputar dan berhenti di posisi terakhir saat dijeda.

Di Kontrol cepat, geser slider matahari lalu lepaskan. Untuk layar internal, aplikasi membaca /sys/class/backlight dan menggunakan brightnessctl atau systemd-logind. Jika tidak ada lampu latar yang terdeteksi, aplikasi memakai xrandr dari paket x11-xserver-utils untuk meredupkan gambar monitor utama X11. Cara ini mengubah gamma, dapat memengaruhi profil warna dan tidak mengurangi daya lampu latar. Kembalikan ke 100% untuk menonaktifkan peredupan.

## Kompilasi

Kode aplikasi Rust 2021 dengan FFI GTK 3, Cairo dan Pango. Gunakan Rust 1.85 atau lebih baru dan Cargo. Di Mint 22 pasang dependensi dengan

    sudo apt install build-essential libgtk-3-dev libxi-dev libxcomposite1 playerctl pulseaudio-utils dbus-bin
    cargo test
    cargo build --release
    ./target/release/nusa-island

Untuk menguji dan membuat paket di folder `dist/`, jalankan `bash apt/build.sh`. Opsi `--preview` menulis ulang PNG pratinjau dengan data contoh. Lihat [panduan publikasi APT](apt/README.md) untuk pemelihara repo.

## Cuaca

![Contoh cuaca Bandung](cuaca.png)

Pilih titik keenam dan klik **Aktifkan cuaca** untuk sesi ini. Ikon besar menunjukkan kondisi saat ini dan lima ikon kecil menunjukkan prakiraan tiap jam dalam waktu lokal kota. Klik area kota di kiri untuk menonaktifkan cuaca. Data diperbarui setiap 15 menit saat halaman terbuka.

[IPinfo](https://ipinfo.io/) memperkirakan kota dari alamat IP publik. VPN atau jaringan seluler bisa menyebabkan lokasi meleset. Nusa mengirim koordinat perkiraan yang dibulatkan ke dua desimal ke [Open-Meteo](https://open-meteo.com/) untuk mengambil cuaca. Kedua layanan menerima IP koneksi. Data hanya disimpan dalam memori. Sumber cuaca [Open-Meteo, CC BY 4.0](https://open-meteo.com/en/license).
