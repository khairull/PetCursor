pub mod engine;

#[cfg(target_os = "android")]
mod surface;

#[cfg(target_os = "android")]
mod android_jni {
    use crate::engine::{KeyboardMode, MobilePetEngine};
    use crate::surface::AndroidWgpuSurface;
    use cat_core::Style;
    use jni::JNIEnv;
    use jni::objects::{JClass, JObject, JString};
    use jni::sys::{jboolean, jfloat, jfloatArray, jint, jintArray, jlong, jstring, JNI_FALSE, JNI_TRUE};
    use std::ptr::NonNull;

    struct EngineHandle {
        engine: MobilePetEngine,
        surface: Option<AndroidWgpuSurface>,
    }

    unsafe fn with_handle<F, R>(handle: jlong, f: F) -> Option<R>
    where
        F: FnOnce(&mut EngineHandle) -> R,
    {
        if handle == 0 {
            return None;
        }
        let ptr = handle as *mut EngineHandle;
        Some(f(unsafe { &mut *ptr }))
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeInitLogging(
        _env: JNIEnv,
        _class: JClass,
    ) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("PocketPawsRust"),
        );
        log::info!("Pocket Paws Rust engine logging initialized");
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeCreateEngine(
        _env: JNIEnv,
        _class: JClass,
        screen_w_dp: jfloat,
        screen_h_dp: jfloat,
        density: jfloat,
        preview_mode: jboolean,
    ) -> jlong {
        let mut engine = MobilePetEngine::new(screen_w_dp, screen_h_dp, density);
        engine.preview_mode = preview_mode != 0;
        let boxed = Box::new(EngineHandle {
            engine,
            surface: None,
        });
        Box::into_raw(boxed) as jlong
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeDestroyEngine(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        if handle != 0 {
            let ptr = handle as *mut EngineHandle;
            unsafe {
                drop(Box::from_raw(ptr));
            }
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeAttachSurface(
        env: JNIEnv,
        _class: JClass,
        handle: jlong,
        surface_obj: JObject,
        width: jint,
        height: jint,
    ) -> jboolean {
        let win_ptr = unsafe {
            ndk_sys::ANativeWindow_fromSurface(env.get_raw(), surface_obj.as_raw())
        };
        let Some(non_null) = NonNull::new(win_ptr) else {
            log::error!("ANativeWindow_fromSurface returned null");
            return JNI_FALSE;
        };

        let ok = unsafe {
            with_handle(handle, |h| {
                // Drop existing surface before attaching a new one
                h.surface = None;
                match AndroidWgpuSurface::new(non_null, width.max(1) as u32, height.max(1) as u32) {
                    Ok(surf) => {
                        h.surface = Some(surf);
                        true
                    }
                    Err(e) => {
                        log::error!("Failed to initialize wgpu surface: {e}");
                        false
                    }
                }
            })
            .unwrap_or(false)
        };
        if ok { JNI_TRUE } else { JNI_FALSE }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeResizeSurface(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        width: jint,
        height: jint,
    ) {
        unsafe {
            with_handle(handle, |h| {
                if let Some(surf) = h.surface.as_mut() {
                    surf.resize(width.max(1) as u32, height.max(1) as u32);
                }
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeDetachSurface(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.surface = None;
            });
        }
    }

    /// Advances simulation by `dt` seconds, renders into attached `wgpu` surface if visible,
    /// and returns a 9-float array:
    /// `[winX, winY, winW, winH, alpha, soundCueId, recommendedFps, rollDeg, isSleeping]`
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeStepAndRender(
        env: JNIEnv,
        _class: JClass,
        handle: jlong,
        dt: jfloat,
    ) -> jfloatArray {
        let result = unsafe {
            with_handle(handle, |h| {
                let frame = h.engine.step(dt);
                if frame.alpha > 0.01 {
                    let preview_zoom = if h.engine.preview_mode {
                        Some(h.engine.pet_size)
                    } else {
                        None
                    };
                    if let Some(surf) = h.surface.as_mut() {
                        surf.render(&frame.rig, &frame.sparks, frame.spark_view, preview_zoom);
                    }
                }
                [
                    frame.win_x_px,
                    frame.win_y_px,
                    frame.win_w_px as f32,
                    frame.win_h_px as f32,
                    frame.alpha,
                    frame.sound_cue as i32 as f32,
                    frame.recommended_fps,
                    frame.roll_deg,
                    if frame.is_sleeping { 1.0 } else { 0.0 },
                ]
            })
        }
        .unwrap_or([0.0; 9]);

        match env.new_float_array(9) {
            Ok(arr) => {
                let _ = env.set_float_array_region(&arr, 0, &result);
                arr.into_raw()
            }
            Err(_) => std::ptr::null_mut(),
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeUpdateScreen(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        screen_w_dp: jfloat,
        screen_h_dp: jfloat,
        density: jfloat,
        top_inset_dp: jfloat,
        bottom_inset_dp: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.update_screen(
                    screen_w_dp,
                    screen_h_dp,
                    density,
                    top_inset_dp,
                    bottom_inset_dp,
                );
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetKeyboard(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        visible: jboolean,
        keyboard_top_dp: jfloat,
        is_landscape: jboolean,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine
                    .set_keyboard(visible != 0, keyboard_top_dp, is_landscape != 0);
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetKeyboardMode(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        mode: jint,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.set_keyboard_mode(KeyboardMode::from_i32(mode));
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetUserHidden(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        hidden: jboolean,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.set_user_hidden(hidden != 0);
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetAutoRoaming(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        enabled: jboolean,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.set_auto_roaming(enabled != 0);
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnScreenOn(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.on_screen_on();
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnLaserTarget(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        x_dp: jfloat,
        y_dp: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.on_laser_target(x_dp, y_dp);
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetFullscreenHidden(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        hidden: jboolean,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.set_fullscreen_hidden(hidden != 0);
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetToy(
        mut env: JNIEnv,
        _class: JClass,
        handle: jlong,
        toy: JString,
    ) {
        if let Ok(s) = env.get_string(&toy) {
            let name: String = s.into();
            unsafe {
                with_handle(handle, |h| h.engine.set_toy(&name));
            }
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetPower(
        mut env: JNIEnv,
        _class: JClass,
        handle: jlong,
        power: JString,
    ) {
        if let Ok(s) = env.get_string(&power) {
            let name: String = s.into();
            unsafe {
                with_handle(handle, |h| h.engine.set_power(&name));
            }
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetPowerColor(
        mut env: JNIEnv,
        _class: JClass,
        handle: jlong,
        hex: JString,
    ) {
        if let Ok(s) = env.get_string(&hex) {
            let color: String = s.into();
            unsafe {
                with_handle(handle, |h| h.engine.set_power_color(&color));
            }
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnShake(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_shake());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnNotification(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_notification());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetBattery(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        percent: jint,
        charging: jboolean,
    ) {
        unsafe {
            with_handle(handle, |h| {
                h.engine.set_battery(percent, charging != 0);
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnTap(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_tap());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnDoubleTap(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_double_tap());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnPetStroke(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_pet_stroke());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnOutsideTouch(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_outside_touch());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnOutsideTouchAt(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        x_dp: jfloat,
        y_dp: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_outside_touch_at(x_dp, y_dp));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnDragStart(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        x_dp: jfloat,
        y_dp: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_drag_start(x_dp, y_dp));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnDragMove(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        x_dp: jfloat,
        y_dp: jfloat,
        dt: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_drag_move(x_dp, y_dp, dt));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOnDragEnd(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.on_drag_end());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetPetSize(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        size: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.set_pet_size(size));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeOrbitPreview(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
        delta_yaw: jfloat,
        delta_pitch: jfloat,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.orbit_preview(delta_yaw, delta_pitch));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeResetPreviewOrbit(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        unsafe {
            with_handle(handle, |h| h.engine.reset_preview_orbit());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeTriggerPreviewAction(
        mut env: JNIEnv,
        _class: JClass,
        handle: jlong,
        action: JString,
    ) {
        let Ok(act_str) = env.get_string(&action) else {
            return;
        };
        let act_rust: String = act_str.into();
        unsafe {
            with_handle(handle, |h| h.engine.trigger_preview_action(&act_rust));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetStyleId(
        mut env: JNIEnv,
        _class: JClass,
        handle: jlong,
        id: JString,
    ) -> jboolean {
        let Ok(id_str) = env.get_string(&id) else {
            return JNI_FALSE;
        };
        let id_rust: String = id_str.into();
        let ok = unsafe {
            with_handle(handle, |h| h.engine.set_style_by_id(&id_rust)).unwrap_or(false)
        };
        if ok { JNI_TRUE } else { JNI_FALSE }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeSetStyleJson(
        mut env: JNIEnv,
        _class: JClass,
        handle: jlong,
        json: JString,
    ) -> jboolean {
        let Ok(json_str) = env.get_string(&json) else {
            return JNI_FALSE;
        };
        let json_rust: String = json_str.into();
        let ok = unsafe {
            with_handle(handle, |h| h.engine.set_style_json(&json_rust)).unwrap_or(false)
        };
        if ok { JNI_TRUE } else { JNI_FALSE }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeGetBuiltinsJson(
        env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        let json = serde_json::to_string(&Style::builtins()).unwrap_or_else(|_| "[]".to_string());
        match env.new_string(json) {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_my_elkhair_pocketpaws_engine_NativePetBridge_nativeGetCanvasSize(
        env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) -> jintArray {
        let (w, h) = unsafe {
            with_handle(handle, |h| h.engine.canvas_size_px()).unwrap_or((192, 192))
        };
        match env.new_int_array(2) {
            Ok(arr) => {
                let _ = env.set_int_array_region(&arr, 0, &[w as i32, h as i32]);
                arr.into_raw()
            }
            Err(_) => std::ptr::null_mut(),
        }
    }
}
