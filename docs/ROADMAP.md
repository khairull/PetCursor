# My Pocket Paws — Roadmap

**App Name:** My Pocket Paws  
**Package ID:** `id.my.elkhair.pocketpaws`  
**Target:** Google Play Store (`minSdk 26`, `targetSdk 35`, 64-bit + 16 KB page alignment)

---

## v1.0 — Core Release (Play Store Launch)

- [x] Project scaffold, Rust workspace (`cat-core`, `cat-render`, `pocket-paws-jni`), and Android Compose project
- [x] Rust Android engine (`MobilePetEngine`) + `wgpu` `TextureView` surface bridge (`ANativeWindow`)
- [x] Floating overlay Foreground Service (`specialUse`) with VSync `Choreographer`, `PetRenderThread`, and GPU `translationX/Y`
- [x] **Keyboard Awareness (`fitInsetsTypes` IME + probe view):**
  - Mode 1: **Sit above keyboard toolbar** (clears Samsung Paste/Settings bar, stays calm during typing)
  - Mode 2: **Auto-hide** while keyboard is visible
  - Smart auto-hide fallback in tight landscape mode
- [x] Tap & Nap timeline (0–2s sit → 2–5s play → ≥5s sleep → stays asleep on screen-on) + optional **Auto Roaming Mode** + **Laser Play Mode** (double-tap pet)
- [x] Zero-permission device reactions: low battery (<20% sleepy), charging (energetic), full battery (happy)
- [x] Smart audio manager (auto-mute on silent/vibrate, phone call, or active media playback)
- [x] Cozy Pet-themed Studio UI (Compose Material 3): live `wgpu` preview, animals (Cat, Dog, Fox, Bear, Bunny), colors/patterns, accessories, pet size, language (ID/EN), Tuxedo Cat adaptive icon
- [x] Quick Settings Tile (1-tap Show/Hide) + minimal notification (`My Pocket Paws aktif`)
- [x] Play Store release bundle (`.aab`), keystore, store graphics, Play Console guides, landing page (`pocketpaws.elkhair.my.id`), and Privacy Policy (`elkhair.my.id/kebijakan-privasi/#pocketpaws`)

---

## v1.1 — Extended Interactions & Effects

- [x] Toys (`Yarn`, `Mouse`, `Feather`, `Fish`, `Random`, `None`) & Powers (`spark.wgsl`: `Stars`, `Lightning`, `Fire`, `Ice`, `Quake`, `Shadow`) rendered directly on the pet's `wgpu` surface
- [x] Opt-in Notification reaction (`NotificationListenerService`, local-only trigger without reading message contents)
- [x] Shake reaction (Accelerometer → `Act::Roll` tumble + `roll.wav`, screen-aware zero-permission)
- [x] Fullscreen video & game auto-hide (zero-permission `WindowInsets.Type.statusBars()` visibility detection)
