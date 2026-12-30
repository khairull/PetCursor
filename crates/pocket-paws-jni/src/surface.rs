use cat_core::RigFrame;
use cat_render::CatRenderer;
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, DisplayHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
};
use std::ffi::c_void;
use std::ptr::NonNull;

struct NativeWindowWrapper {
    ptr: NonNull<ndk_sys::ANativeWindow>,
}

unsafe impl Send for NativeWindowWrapper {}
unsafe impl Sync for NativeWindowWrapper {}

impl Drop for NativeWindowWrapper {
    fn drop(&mut self) {
        unsafe {
            ndk_sys::ANativeWindow_release(self.ptr.as_ptr());
        }
    }
}

impl HasWindowHandle for NativeWindowWrapper {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = AndroidNdkWindowHandle::new(self.ptr.cast::<c_void>());
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::AndroidNdk(raw)) })
    }
}

impl HasDisplayHandle for NativeWindowWrapper {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe {
            DisplayHandle::borrow_raw(RawDisplayHandle::Android(AndroidDisplayHandle::new()))
        })
    }
}

pub struct AndroidWgpuSurface {
    _window: NativeWindowWrapper,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: CatRenderer,
}

impl AndroidWgpuSurface {
    /// Safety: `window` must be an acquired `ANativeWindow*` owned by this wrapper.
    pub unsafe fn new(
        window: NonNull<ndk_sys::ANativeWindow>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let wrapper = NativeWindowWrapper { ptr: window };

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });

        let surface = unsafe {
            instance
                .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::from_window(&wrapper).map_err(
                    |e| format!("Failed to extract raw window handle: {e}"),
                )?)
                .map_err(|e| format!("Failed to create wgpu surface: {e}"))?
        };

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .ok_or_else(|| "No compatible Android wgpu adapter found".to_string())?;

        let adapter_limits = adapter.limits();
        let mut limits =
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter_limits.clone());
        // Preserve storage buffer support on Vulkan / GLES 3.1+ so spark.wgsl powers render!
        limits.max_storage_buffers_per_shader_stage =
            adapter_limits.max_storage_buffers_per_shader_stage.min(4);
        limits.max_storage_buffer_binding_size =
            adapter_limits.max_storage_buffer_binding_size.min(134_217_728);
        log::info!(
            "wgpu backend={:?} adapter={} storage_buffers={}",
            adapter.get_info().backend,
            adapter.get_info().name,
            limits.max_storage_buffers_per_shader_stage
        );
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("pocket_paws_device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        ))
        .map_err(|e| format!("Failed to create wgpu device: {e}"))?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm))
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| "Surface reported no texture formats".to_string())?;

        // Prefer transparent alpha compositing for Android overlay TextureView
        let alpha_mode = if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PreMultiplied)
        {
            wgpu::CompositeAlphaMode::PreMultiplied
        } else if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PostMultiplied)
        {
            wgpu::CompositeAlphaMode::PostMultiplied
        } else {
            caps.alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto)
        };

        let w = width.max(1);
        let h = height.max(1);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: w,
            height: h,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
        };
        surface.configure(&device, &config);

        let renderer = CatRenderer::from_device(device, queue, format);

        Ok(Self {
            _window: wrapper,
            surface,
            config,
            renderer,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.config.width == w && self.config.height == h {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(self.renderer.device(), &self.config);
    }

    pub fn render(
        &mut self,
        frame: &RigFrame,
        sparks: &[cat_core::Spark],
        spark_view: glam::Vec4,
        preview_zoom: Option<f32>,
    ) {
        let output = match self.surface.get_current_texture() {
            Ok(tex) => tex,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(self.renderer.device(), &self.config);
                return;
            }
            Err(e) => {
                log::warn!("wgpu surface error: {e:?}");
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let fit_scale = (self.config.width as f32 / cat_core::Rig::CANVAS_W)
            .min(self.config.height as f32 / cat_core::Rig::CANVAS_H)
            .max(0.25);

        let (scale, ox, oy, eff_spark_view) = if let Some(z) = preview_zoom {
            let zoom = z.clamp(0.65, 2.8);
            let s = (fit_scale * zoom).max(0.25);
            let view_w = self.config.width as f32 / s;
            let view_h = self.config.height as f32 / s;
            // Center on pet's visual body heart so zooming keeps head, paws, ears & sparks framed
            let cx = cat_core::Rig::ORIGIN_X;
            let cy = 90.0_f32;
            let origin_x = cx - view_w * 0.5;
            let origin_y = cy - view_h * 0.5;
            (s, origin_x, origin_y, glam::Vec4::new(origin_x, origin_y, view_w, view_h))
        } else {
            (fit_scale, 0.0, 0.0, spark_view)
        };

        self.renderer.render_to_view_with_sparks(
            frame,
            sparks,
            eff_spark_view,
            &view,
            self.config.width,
            self.config.height,
            scale,
            ox,
            oy,
        );
        output.present();
    }
}
