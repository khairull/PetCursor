# My Pocket Paws — Google Play Console Submission Guide

Panduan lengkap langkah demi langkah untuk mengunggah **My Pocket Paws** (`id.my.elkhair.pocketpaws`, `v1.1.0`, `versionCode 2`) ke Google Play Console tanpa kendala review.

---

## 1. Artefak & Aset yang Sudah Siap

| Komponen | Lokasi File | Status |
|---|---|---|
| Signed Release AAB (upload ke Play Console) | `android/app/build/outputs/bundle/release/app-release.aab` | Siap |
| Signed Release APK (uji lokal perangkat) | `android/app/build/outputs/apk/release/app-release.apk` | Siap |
| Upload Keystore (**WAJIB BACKUP AMAN!**) | `keystore/pocketpaws-upload.jks` + `android/keystore.properties` | Gitignored (lokal saja) |
| App Icon (`512x512` PNG) | `docs/playstore/icon_512x512.png` | Siap |
| Feature Graphic (`1024x500` PNG) | `docs/playstore/feature_graphic_1024x500.png` | Siap |
| Screenshots HP | `docs/playstore/screenshots/` *(capture dari A33 / tambah manual jika perlu 2–8 gambar)* | Siap/Opsional |
| Store Listing (ID & EN) | `docs/playstore/STORE_LISTING.md` | Siap |
| Kebijakan Privasi (Live) | `https://elkhair.my.id/kebijakan-privasi/#pocketpaws` | Live |
| Website Aplikasi (Live) | `https://pocketpaws.elkhair.my.id` | Live |
| 16 KB ELF Page Alignment (`arm64-v8a` & `armeabi-v7a`) | `Align = 0x4000` (terverifikasi `llvm-readelf`) | Lolos Android 15+ |

> [!CAUTION]
> **BACKUP KEYSTORE SEGERA!** Simpan salinan `keystore/pocketpaws-upload.jks` dan `android/keystore.properties` di password manager / backup terenkripsi terpisah. Jangan pernah commit ke Git. Kehilangan upload keystore berarti harus mengajukan *Upload Key Reset* ke Google Play Support untuk merilis pembaruan di masa depan.

---

## 2. Jawaban Formulir *App Content* (Konten Aplikasi)

### A. Privacy Policy (Kebijakan Privasi)
- **URL:** `https://elkhair.my.id/kebijakan-privasi/#pocketpaws`

### B. Ads (Iklan)
- *Does your app contain ads?* → **No, my app does not contain ads**

### C. App Access (Akses Aplikasi)
- *Are parts of your app restricted based on login credentials, memberships, etc.?* → **All functionality is available without special access**

### D. Content Rating (Rating Konten — IARC)
- **Category:** Reference, News, or Educational / Utility, Productivity, Communication, or Other → pilih **Utility, Productivity, Communication, or Other** (atau **Entertainment / Other**).
- Seluruh pertanyaan kekerasan, seksual, bahasa kasar, zat terlarang, perjudian, berbagi lokasi/interaksi pengguna, pembelian digital → **No / Tidak**.
- Perkiraan rating: **Everyone / 3+ (PEGI 3 / USK 0)**.

### E. Target Audience & Content
- **Target Age Group:** Pilih **13–15, 16–17, dan 18 and over** *(hindari mencentang usia di bawah 13 tahun agar tidak terkena persyaratan verifikasi program Families Policy yang ketat, sekaligus konsisten dengan klausa Privasi Anak 13+ di `elkhair.my.id/kebijakan-privasi`)*.
- *Could your store listing unintentionally appeal to children?* → Pilih **No** (atau jawab jujur bila Google menanyakan tentang ikon/karakter lucu — karena aplikasi 100% offline, tanpa iklan, tanpa data pribadi, aman sekalipun ditinjau ramah keluarga).

### F. Data Safety (Keamanan Data)
- *Does your app collect or share any of the required user data types?* → **No**
- Verifikasi konsistensi:
  - Tidak ada izin `android.permission.INTERNET` di `AndroidManifest.xml`.
  - Tidak ada SDK analitik, crash reporter, maupun iklan pihak ketiga.
  - Seluruh preferensi disimpan 100% lokal di perangkat via Android DataStore.

### G. News Apps / COVID-19 / Financial / Health / Government Apps
- Jawab **No** / **Not applicable** untuk semuanya.

---

## 3. Deklarasi *Foreground Service Permissions* (WAJIB untuk Android 14/15+)

Play Console akan mendeteksi izin `FOREGROUND_SERVICE_SPECIAL_USE` dari `AndroidManifest.xml` dan meminta deklarasi penggunaan serta **tautan video demonstrasi singkat (YouTube Unlisted, 15–30 detik)**.

### Tipe yang Dideklarasikan
- Centang **`specialUse`** (`FOREGROUND_SERVICE_SPECIAL_USE`).

### Teks Penjelasan (Copy-Paste ke kolom *Explain your use case*)
```
My Pocket Paws renders an interactive virtual pet companion floating over the user's home screen and other apps using SYSTEM_ALERT_WINDOW. Because the user continuously sees and interacts with the pet (tapping, double-tapping to launch Laser Play Mode, perching above the keyboard while typing, shaking the device for a tumble roll, and toggling visibility via Quick Settings Tile) across app switches, an active Foreground Service with type specialUse is strictly required to keep the overlay window and GPU animation loop alive. No other foreground service category (media, location, camera, dataSync, etc.) fits a user-visible interactive screen pet overlay. The service only runs after the user explicitly enables it inside the app, displays a transparent persistent status notification ("My Pocket Paws aktif"), and can be stopped or hidden anytime with one tap.
```

### Naskah Rekam Layar Video Demo (20–25 detik untuk YouTube Unlisted)
Rekam layar Galaxy A33 tanpa suara (atau teks singkat):
1. **(0–5 dtk):** Buka **My Pocket Paws** → tekan tombol **Aktifkan Peliharaan** → tampilkan izin overlay sudah aktif dan peliharaan muncul di layar.
2. **(5–10 dtk):** Kembali ke **Home Screen** & tarik panel notifikasi sebentar untuk menunjukkan notifikasi persisten `"My Pocket Paws aktif"`.
3. **(10–16 dtk):** Ketuk dua kali pada peliharaan untuk demo **Laser Play Mode** (seret titik merah 2 detik, peliharaan mengejar).
4. **(16–22 dtk):** Buka aplikasi lain (mis. Chrome/Catatan) dan buka **keyboard** untuk menunjukkan peliharaan bertengger rapi di atas keyboard, lalu tarik Quick Settings Tile atau kembali ke aplikasi dan tekan **Matikan** untuk menunjukkan kontrol penuh pengguna.

Unggah ke YouTube sebagai **Unlisted (Tidak Publik)** lalu tempel tautannya di formulir *Foreground Service Permissions* Play Console.

---

## 4. Catatan Izin `BIND_NOTIFICATION_LISTENER_SERVICE` (Opsional)

- `PetNotificationListener` bersifat **100% opt-in (nonaktif secara bawaan)** dan hanya mendeteksi event `onNotificationPosted` untuk memicu animasi melompat lokal tanpa membaca `title`, `text`, `extras`, atau `packageName`.
- Jika Play Console menanyakan tentang *Notification Access* saat tinjauan, gunakan penjelasan:
  > *Notification access is strictly optional and disabled by default. If a user explicitly enables "Notification Reaction" in Settings and grants Android Notification Access, the app only listens for the arrival event of a new notification to trigger a brief local animation on the virtual pet. The app never reads, logs, stores, or transmits notification content, titles, senders, or package names, and has zero INTERNET permission.*

---

## 5. Checklist Rilis (Closed Testing → Production)

Untuk akun Google Play Developer **personal baru** (dibuat setelah Nov 2023):
1. Buat aplikasi baru di Play Console → pilih **App**, **Free**, bahasa default **Indonesian (`id-ID`)**, tambahkan terjemahan **English (`en-US`)**.
2. Unggah `app-release.aab` ke trek **Closed Testing (Pengujian Tertutup)** terlebih dahulu.
3. Daftarkan minimal **12 penguji (testers)** melalui email/Google Group dan pastikan aktif opt-in selama **14 hari berturut-turut** sebelum tombol *Apply for Production* terbuka.
4. Untuk akun organisasi / akun lama yang sudah terverifikasi, `app-release.aab` bisa langsung diajukan ke **Production** (atau **Internal Testing** dulu untuk cek Pre-launch Report dari Google Play).
