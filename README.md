# PetCursor (`cat-cursor-rs`)

Native Windows interactive desktop pet rebuilt in **Rust** (`wgpu`, `eframe`/`egui`, `rodio`, and Win32 APIs). Your chosen pet follows the mouse cursor across the screen, reacts to clicks, scrolls, shakes, music beats, and system volume, and steps aside to play in a safe corner while you type.

## Features

- **Multiple Animals & Heroes**: Cats, Dogs, Wild animals, and Heroes with customizable fur colors, patterns, and accessories (collar, bow, Santri kopiah, cape).
- **Cursor-Triggered & Autonomous Animations**:
  - Reacts to movement (`Walk`, `Run`), left/right/middle clicks, dragging, scrolling (`Roll`), shaking (`Purr` / `Fall`), and loading cursors.
  - Autonomous idle animations (`Sit`, `Stretch`, `Knead`, `Sneeze`, `ChaseTail`, `Backflip`, `Sleep`), plus **Play** mode with interactive toys (Yarn, Mouse, Feather, Fish, Random).
  - **Window Perching** (sits on top of the active window title bar) and **Music Vibe** (dances to system audio peaks).
  - **Smart Typing Step-Aside**: When *Show everywhere* is off and you start typing, the pet **runs and jumps (`Act::Jump`)** to a safe monitor corner to play by itself, restoring your normal Windows cursor, and leaps back when you click outside the text editor.
- **Superpowers & Speech Bubbles**: Lightning, Fire, Ice, Quake, Shadow, and Star particle effects plus cute speech bubbles.
- **Animal Sounds**: Interactive cue sounds and periodic ambient animal sounds with adjustable volume and interval.
- **Dark Blue / Orange / Green Studio Panel**: Clean settings UI with 5 top tabs (**Choose animal**, **All poses**, **Cursor**, **Actions**, **General**) in **English** and **Indonesian**.
- **Single-File x64 Installer & Microsoft Store MSIX**: Includes `cat-installer` (`CatCursor-Setup-x64.exe`) and `msix/build-msix.ps1` (`CatCursor-Store-x64.msix`).

## Workspace Structure

```text
cat-cursor-rs/
├── assets/                 # Embedded logo & icon assets
├── crates/
│   ├── cat-core/           # Rig, poses, animations, follower AI, toys, powers, styles, i18n
│   ├── cat-render/         # wgpu 3D-shaded capsule/mesh renderer & offscreen PNG/ICO generator
│   ├── cat-platform/       # Win32 layered overlay, DPI awareness, raw input, cursor, audio meter
│   ├── cat-app/            # Main overlay loop, system tray, hotkey, sound player, Studio UI
│   ├── cat-installer/      # Single-executable x64 Windows installer & uninstaller
│   └── pocket-paws-jni/    # Android JNI bridge (wgpu surface + cat-core engine)
├── android/                # Native Android app (Kotlin, Jetpack Compose, Overlay Service)
├── scripts/                # Cross-compile scripts (cargo-ndk for Android .so)
├── docs/                   # Android roadmap & Play Store privacy policy draft
└── msix/                   # Microsoft Store MSIX manifest, assets, and packaging script
```

## Build & Run (Windows x64)

### Prerequisites
- Rust toolchain (Edition 2024)
- Visual Studio 2022 C++ Build Tools (`vcvars64.bat`, `rc.exe`, `link.exe`)
- Windows 10/11 SDK (optional `makeappx.exe` for MSIX packaging)

### Test
```powershell
cargo test
```

### Release Build & Installers
```powershell
# 1. Build main application
cargo build --release -p cat-app --target-dir target-out

# 2. Build single-file x64 installer (embeds target-out/release/cat-app.exe)
cargo build --release -p cat-installer --target-dir target-out
copy target-out\release\cat-installer.exe CatCursor-Setup-x64.exe

# 3. Package Microsoft Store MSIX (optional)
powershell -ExecutionPolicy Bypass -File msix\build-msix.ps1
```

## Build & Run (Android)

```powershell
# 1. Build Rust JNI libraries (arm64-v8a, armeabi-v7a, x86_64) with 16 KB page alignment
.\scripts\build-rust.ps1

# 2. Build Android debug APK
cd android
.\gradlew.bat assembleDebug
```
