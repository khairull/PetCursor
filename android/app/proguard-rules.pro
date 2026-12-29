# Keep JNI bridge methods intact under R8/ProGuard
-keep class id.my.elkhair.pocketpaws.engine.NativePetBridge {
    native <methods>;
    public <methods>;
}

# Keep Android service / tile / listener components referenced by AndroidManifest
-keep class id.my.elkhair.pocketpaws.overlay.PetOverlayService { *; }
-keep class id.my.elkhair.pocketpaws.tile.PetQuickSettingsTile { *; }
-keep class id.my.elkhair.pocketpaws.notif.PetNotificationListener { *; }
