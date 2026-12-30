# Arsip Eksperimen Render 3D Pixar Kitten (Full-Body Analytical SDF)

Folder ini menyimpan eksperimen render **Full-Body 3D Analytical SDF** untuk `Animal::Cat` bergaya figurin 3D Pixar (disimpan terpisah dari kode aktif APK agar bisa dipakai atau dikembangkan kembali kapan saja tanpa memengaruhi build produksi saat ini).

## Isi Arsip
- `cat_pixar_sdf.wgsl` — Shader WGSL lengkap berisi `mapKittenHead`, `mapKittenBody3D`, `mapKittenWhiskers`, `shadePixarVelvet`, `shadeKittenHead`, dan 3-sample 3D SDF Ambient Occlusion.
- `rig_pixar_sdf.rs` — Rig Rust dengan proporsi chibi kepala besar, kaki/paha bulat, dan 3 jari cakar 3D di setiap kaki.
- `verify_pixar_kitten.rs` — Contoh Rust offscreen renderer untuk menghasilkan pratinjau PNG cepat.
- `pixar_kitten_hero.png` — Pratinjau 3 potret hero (600×600).
- `pixar_kitten_preview.png` — Pratinjau 16 tampilan (360°, warna, aksi, dan aksesoris).

## Cara Mengaktifkan Kembali Nanti
1. Salin `cat_pixar_sdf.wgsl` ke `rust/crates/cat-render/src/cat.wgsl`.
2. Salin `rig_pixar_sdf.rs` ke `rust/crates/cat-core/src/rig.rs`.
3. Jalankan `cargo test -p cat-core -p pocket-paws-jni` dan build `.so` Android.
