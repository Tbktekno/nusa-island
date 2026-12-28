# Publikasi APT Nusa Island

Gunakan kunci GPG khusus untuk rilis yang memiliki kemampuan tanda tangan dan passphrase. Jangan gunakan kunci pribadi sehari-hari. Siapa pun yang bisa mengubah workflow dengan akses ke secrets berpotensi menggunakan kunci ini. Batasi akses tulis dan lindungi main.

## Persiapan satu kali oleh pemilik repo

Di Linux Mint jalankan perintah berikut dari root checkout main yang terbaru.

```bash
sudo apt install gh gnupg curl
gh auth login
gpg --list-secret-keys --fingerprint
bash apt/setup.sh FINGERPRINT_UTAMA
```

Ganti FINGERPRINT_UTAMA dengan 40 digit heksadesimal tanpa spasi. Skrip meminta passphrase tanpa menampilkannya. GPG juga dapat meminta passphrase untuk ekspor. Skrip mengaktifkan Pages dengan sumber GitHub Actions, menyimpan kunci privat ASCII dan passphrase sebagai repository secrets APT_PRIVATE_KEY dan APT_PASSPHRASE, mengatur variabel publik APT_FINGERPRINT, lalu menjalankan workflow di main. Kunci privat tidak ditulis ke checkout. Jika akses Pages ditolak, pilih Settings → Pages → Source → GitHub Actions dengan akun admin lalu ulangi skrip.

Pantau [Actions](https://github.com/Tbktekno/nusa-island/actions/workflows/apt.yml). Setelah deploy berhasil, bagikan fingerprint publik melalui kanal tepercaya. Jangan membagikan kunci privat atau passphrase.

## Instalasi Linux Mint amd64 setelah deploy berhasil

```bash
curl -fsSL https://tbktekno.github.io/nusa-island/install.sh -o ./nusa-install.sh && less ./nusa-install.sh
```

Cocokkan nilai expected dengan fingerprint publik pengelola sebelum menjalankan skrip. Instalasi membutuhkan curl, gnupg dan gpgv. Skrip memakai keyring khusus dan memeriksa InRelease sebelum menulis konfigurasi APT.

```bash
bash ./nusa-install.sh
apt-cache policy nusa-island
```

Jika sudah memasang .deb versi sama, APT akan memakai repo saat versi lebih baru tersedia.

```bash
sudo apt update && sudo apt install --only-upgrade nusa-island
```

## Rilis selanjutnya

Naikkan versi di Cargo.toml dan package/DEBIAN/control lalu jalankan cargo build untuk memperbarui Cargo.lock. Sertakan ketiganya dalam push ke main. Workflow membangun ulang paket amd64 dan memublikasikan versi terbaru saja. File unduhan manual di downloads/ dan checksum di README dikelola terpisah. Untuk publikasi ulang gunakan Run workflow pada main. Perbarui kunci sebelum kedaluwarsa dan distribusikan kembali keyring jika kunci berubah.

## Uji lokal

Dengan dependensi build di README utama, dpkg-dev, gnupg dan apt terpasang, jalankan bash apt/build.sh lalu bash apt/test.sh. Tes menggunakan kunci sementara, daftar sumber APT terisolasi dan membandingkan hasil unduhan dengan paket asli.
