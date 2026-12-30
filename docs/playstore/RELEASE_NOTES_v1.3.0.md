# Pet Screen v1.3.0 (`versionCode = 5`) — Catatan Rilis Google Play Store

## Bahasa Indonesia (`id-ID` — siap tempel ke Play Console, < 500 karakter)
```text
Pembaruan besar Pet Screen 1.3.0:
• Studio baru layar penuh: putar pet 360° & atas-bawah, cubit untuk zoom, dan bebas pilih warna latar.
• 17 aksesoris 3D (Kopiah, Topi, Koboi, Mahkota, Kupluk, Headphone, 4 Kacamata, Dasi, Kalung, Syal, Jubah Tipis, Sayap, Ransel) — gabung beda slot & warnai terpisah, tetap terpasang saat ganti pet.
• Pratinjau 15 aksi (Tidur, Lompat, Salto, Kaget, Bersin, dll.).
• Opsi pet solid 100% atau transparan, plus proporsi anak kucing lebih imut.
```

## English (`en-US` — ready for Play Console, < 500 chars)
```text
Pet Screen 1.3.0 major update:
• Fullscreen interactive Studio: rotate pet 360° & up/down, pinch-to-zoom, and custom background themes.
• 17 3D accessories (Kopiah, Cap, Cowboy, Crown, Beanie, Headphones, 4 Glasses, Ties, Collar, Scarf, Thin Cape, Wings, Backpack) — combine slots with separate colors, preserved when switching pets.
• Live preview of 15 actions (Sleep, Jump, Flip, Startle, Sneeze & more).
• 100% solid or transparency toggle, plus cuter kitten proportions.
```

## Ringkasan Teknis (Internal / GitHub Release)
- **Package:** `id.my.elkhair.petscreen` (`versionCode = 5`, `versionName = "1.3.0"`, `minSdk = 26`, `targetSdk = 36`)
- **Signed AAB:** `android/app/build/outputs/bundle/release/app-release.aab`
- **Native ABIs:** `arm64-v8a`, `armeabi-v7a` (16 KB page-aligned)
- **Perubahan utama:**
  1. Redesign Studio layar penuh dengan dock floating 6 tombol (`Warna`, `Akses.`, `Aksi`, `Kuasa`, `Latar`, `Setel`), kontrol zoom GPU SDF (`− 100% +` + cubit 2 jari), warna kekuatan kustom, dan warna latar bebas (`custom:<HEX>`).
  2. Kamera orbit 3D interaktif (`360°` yaw + pitch atas-bawah) & tombol reset sudut `↻ 360°`.
  3. 17 aksesoris 3D analitik SDF raymarched di `cat.wgsl` dengan oklusi kedalaman Z per piksel, kombinasi 4 slot (`Kepala`, `Wajah`, `Leher`, `Punggung`), pewarnaan independen tiap item, serta dipertahankan otomatis saat berpindah pet.
  4. Panel `Pratinjau Aksi` berisi 15 aksi termasuk 3 animasi baru (`Lompat`, `Kaget`, `Bersin`).
  5. Toggle `Transparansi Pet` (mati = solid 100% di overlay tanpa clamp 80% Android 12+; aktif = slider 50%–80% dengan tips klik aplikasi lain).
  6. Penyempurnaan proporsi anak kucing (`Cat`) dengan kepala bulat pipi tembem, mata berkilau berbulu mata, hidung segitiga mungil, senyum `:3`, kumis halus, telinga lebar, dan lengkungan ekor duduk alami.
  7. Arsip eksperimen full-body Pixar 3D SDF tersimpan terpisah di `experiments/pixar-kitten-3d-sdf/`.
