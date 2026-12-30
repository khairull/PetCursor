use bytemuck::bytes_of;
use cat_core::{Prim, RigFrame, Spark, Uniforms};
use glam::Vec4;
use std::borrow::Cow;

const MAX_SPARKS: usize = 512;
const MAX_PRIMS: usize = 160;

struct SparkResources {
    pipeline: wgpu::RenderPipeline,
    buf: wgpu::Buffer,
    view_buf: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

pub struct CatRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    uniform_buf: wgpu::Buffer,
    prim_buf: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    sparks: Option<SparkResources>,
    format: wgpu::TextureFormat,
}

impl CatRenderer {
    pub fn new_offscreen() -> Result<Self, String> {
        Self::new_offscreen_format(wgpu::TextureFormat::Rgba8Unorm)
    }

    pub fn new_offscreen_bgra() -> Result<Self, String> {
        Self::new_offscreen_format(wgpu::TextureFormat::Bgra8Unorm)
    }

    fn new_offscreen_format(format: wgpu::TextureFormat) -> Result<Self, String> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok_or_else(|| "No wgpu adapter found".to_string())?;

        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None))
                .map_err(|e| format!("Failed to create wgpu device: {e}"))?;

        Ok(Self::from_device(device, queue, format))
    }

    pub fn from_device(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cat.wgsl"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("cat.wgsl"))),
        });

        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cat_uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let prim_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cat_prims"),
            size: (std::mem::size_of::<Prim>() * MAX_PRIMS) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cat_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cat_bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: prim_buf.as_entire_binding(),
                },
            ],
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cat_pipeline_layout"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cat_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let sparks = if device.limits().max_storage_buffers_per_shader_stage > 0 {
            let spark_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("spark.wgsl"),
                source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("spark.wgsl"))),
            });

            let spark_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("spark_buf"),
                size: (std::mem::size_of::<Spark>() * MAX_SPARKS) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            let spark_view_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("spark_view"),
                size: std::mem::size_of::<Vec4>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            let spark_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("spark_bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            });

            let spark_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("spark_bg"),
                layout: &spark_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: spark_buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: spark_view_buf.as_entire_binding(),
                    },
                ],
            });

            let spark_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("spark_pipeline_layout"),
                bind_group_layouts: &[&spark_bgl],
                push_constant_ranges: &[],
            });

            let spark_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("spark_pipeline"),
                layout: Some(&spark_layout),
                vertex: wgpu::VertexState {
                    module: &spark_shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &spark_shader,
                    entry_point: Some("fs"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

            Some(SparkResources {
                pipeline: spark_pipeline,
                buf: spark_buf,
                view_buf: spark_view_buf,
                bind_group: spark_bind_group,
            })
        } else {
            None
        };

        Self {
            device,
            queue,
            pipeline,
            uniform_buf,
            prim_buf,
            bind_group,
            sparks,
            format,
        }
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    pub fn render_to_view(
        &self,
        frame: &RigFrame,
        view: &wgpu::TextureView,
        _width: u32,
        height: u32,
        scale: f32,
        ox: f32,
        oy: f32,
    ) {
        self.render_to_view_with_sparks(
            frame,
            &[],
            Vec4::ZERO,
            view,
            _width,
            height,
            scale,
            ox,
            oy,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_to_view_with_sparks(
        &self,
        frame: &RigFrame,
        sparks: &[Spark],
        spark_view: Vec4,
        view: &wgpu::TextureView,
        _width: u32,
        height: u32,
        scale: f32,
        ox: f32,
        oy: f32,
    ) {
        let mut u = frame.u;
        let n = frame.prims.len().min(MAX_PRIMS);
        u.view.x = scale;
        u.view.y = height as f32;
        u.view.z = n as f32;
        u.head_c.x -= ox;
        u.head_c.y -= oy;
        u.neck_c.x -= ox;
        u.neck_c.y -= oy;
        u.back_c.x -= ox;
        u.back_c.y -= oy;

        let mut prims = [Prim::default(); MAX_PRIMS];
        for (i, q) in frame.prims.iter().take(n).enumerate() {
            let mut p = *q;
            p.a.x -= ox;
            p.a.y -= oy;
            p.b.x -= ox;
            p.b.y -= oy;
            p.sh.x -= ox;
            p.sh.y -= oy;
            p.sh.z -= ox;
            p.sh.w -= oy;
            prims[i] = p;
        }

        self.queue.write_buffer(&self.uniform_buf, 0, bytes_of(&u));
        self.queue
            .write_buffer(&self.prim_buf, 0, bytemuck::cast_slice(&prims));

        let spark_count = if self.sparks.is_some() {
            sparks.len().min(MAX_SPARKS)
        } else {
            0
        };
        if let Some(sr) = &self.sparks {
            if spark_count > 0 {
                self.queue.write_buffer(
                    &sr.buf,
                    0,
                    bytemuck::cast_slice(&sparks[..spark_count]),
                );
                self.queue
                    .write_buffer(&sr.view_buf, 0, bytes_of(&spark_view));
            }
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cat_encoder"),
            });
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cat_rpass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if let Some(sr) = &self.sparks {
                if spark_count > 0 {
                    rpass.set_pipeline(&sr.pipeline);
                    rpass.set_bind_group(0, &sr.bind_group, &[]);
                    rpass.draw(0..4, 0..spark_count as u32);
                }
            }
            rpass.set_pipeline(&self.pipeline);
            rpass.set_bind_group(0, &self.bind_group, &[]);
            rpass.draw(0..3, 0..1);
        }
        self.queue.submit(Some(encoder.finish()));
    }

    pub fn render_rgba(
        &self,
        frame: &RigFrame,
        width: u32,
        height: u32,
        scale: f32,
        ox: f32,
        oy: f32,
    ) -> Vec<u8> {
        let mut out = vec![0u8; (width * height * 4) as usize];
        self.render_pixels_into(frame, width, height, scale, ox, oy, &mut out);
        out
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_pixels_with_sparks(
        &self,
        frame: &RigFrame,
        sparks: &[Spark],
        spark_view: Vec4,
        width: u32,
        height: u32,
        scale: f32,
        ox: f32,
        oy: f32,
        out: &mut [u8],
    ) {
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cat_offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());

        let mut u = frame.u;
        let n = frame.prims.len().min(MAX_PRIMS);
        u.view.x = scale;
        u.view.y = height as f32;
        u.view.z = n as f32;
        u.head_c.x -= ox;
        u.head_c.y -= oy;
        u.neck_c.x -= ox;
        u.neck_c.y -= oy;
        u.back_c.x -= ox;
        u.back_c.y -= oy;

        let mut prims = [Prim::default(); MAX_PRIMS];
        for (i, q) in frame.prims.iter().take(n).enumerate() {
            let mut p = *q;
            p.a.x -= ox;
            p.a.y -= oy;
            p.b.x -= ox;
            p.b.y -= oy;
            p.sh.x -= ox;
            p.sh.y -= oy;
            p.sh.z -= ox;
            p.sh.w -= oy;
            prims[i] = p;
        }

        self.queue.write_buffer(&self.uniform_buf, 0, bytes_of(&u));
        self.queue
            .write_buffer(&self.prim_buf, 0, bytemuck::cast_slice(&prims));

        let spark_count = if self.sparks.is_some() {
            sparks.len().min(MAX_SPARKS)
        } else {
            0
        };
        if let Some(sr) = &self.sparks {
            if spark_count > 0 {
                self.queue.write_buffer(
                    &sr.buf,
                    0,
                    bytemuck::cast_slice(&sparks[..spark_count]),
                );
                self.queue
                    .write_buffer(&sr.view_buf, 0, bytes_of(&spark_view));
            }
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cat_encoder"),
            });
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cat_rpass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if let Some(sr) = &self.sparks {
                if spark_count > 0 {
                    rpass.set_pipeline(&sr.pipeline);
                    rpass.set_bind_group(0, &sr.bind_group, &[]);
                    rpass.draw(0..4, 0..spark_count as u32);
                }
            }
            rpass.set_pipeline(&self.pipeline);
            rpass.set_bind_group(0, &self.bind_group, &[]);
            rpass.draw(0..3, 0..1);
        }

        let bytes_per_row_unpadded = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let bytes_per_row = bytes_per_row_unpadded.div_ceil(align) * align;
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cat_staging"),
            size: (bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv().unwrap().unwrap();

        let data = slice.get_mapped_range();
        let row_bytes = (width * 4) as usize;
        for row in 0..height as usize {
            let start = row * bytes_per_row as usize;
            let dst_start = row * row_bytes;
            out[dst_start..dst_start + row_bytes].copy_from_slice(&data[start..start + row_bytes]);
        }
        drop(data);
        staging.unmap();
    }

    pub fn render_pixels_into(
        &self,
        frame: &RigFrame,
        width: u32,
        height: u32,
        scale: f32,
        ox: f32,
        oy: f32,
        out: &mut [u8],
    ) {
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cat_offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        self.render_to_view(frame, &view, width, height, scale, ox, oy);

        let bytes_per_row_unpadded = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let bytes_per_row = bytes_per_row_unpadded.div_ceil(align) * align;
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cat_staging"),
            size: (bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cat_copy"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv().unwrap().unwrap();

        let data = slice.get_mapped_range();
        let row_bytes = (width * 4) as usize;
        for row in 0..height as usize {
            let start = row * bytes_per_row as usize;
            let dst_start = row * row_bytes;
            out[dst_start..dst_start + row_bytes].copy_from_slice(&data[start..start + row_bytes]);
        }
        drop(data);
        staging.unmap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_core::{Animator, Rig, Style};

    #[test]
    fn renders_midnight_and_marmalade_to_png() {
        let renderer = CatRenderer::new_offscreen().expect("wgpu offscreen renderer");
        let anim = Animator::default();
        let out_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("target")
            .join("test_renders");
        std::fs::create_dir_all(&out_dir).unwrap();

        for style in Style::builtins().into_iter().filter(|s| s.id == "midnight" || s.id == "marmalade" || s.id == "santri") {
            let frame = Rig::build(
                anim.pose,
                &style,
                anim.heading,
                anim.eyes(),
                -1.0,
                0.5,
                1.0,
            );
            let w = 480;
            let h = 440;
            let rgba = renderer.render_rgba(&frame, w, h, 2.0, 0.0, 0.0);
            assert_eq!(rgba.len(), (w * h * 4) as usize);
            let non_transparent = rgba.chunks_exact(4).filter(|px| px[3] > 10).count();
            assert!(
                non_transparent > 1000,
                "expected visible cat pixels for {}, got {}",
                style.id,
                non_transparent
            );

            let path = out_dir.join(format!("{}.png", style.id));
            let file = std::fs::File::create(&path).unwrap();
            let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&rgba).unwrap();
        }
    }

    #[test]
    fn generates_black_cat_ico_if_missing() {
        let ico_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("cat-app")
            .join("cat.ico");
        let renderer = CatRenderer::new_offscreen().expect("wgpu offscreen renderer");
        let mut anim = Animator::default();
        anim.seek(0.2);
        let style = Style::default();
        let frame = Rig::build(anim.pose, &style, -2.25, anim.eyes(), -1.0, 0.0, 0.0);
        let size = 64u32;
        let z = 1.15_f32;
        let ox = frame.head.x - (size as f32 / 2.0) / z;
        let oy = frame.head.y - (size as f32 / 2.0) / z + 6.0;
        let rgba = renderer.render_rgba(&frame, size, size, z, ox, oy);

        let mut png_bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png_bytes, size, size);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&rgba).unwrap();
        }

        // Vista+ PNG-in-ICO format: 6-byte ICONDIR + 16-byte ICONDIRENTRY + PNG bytes
        let mut ico = Vec::with_capacity(22 + png_bytes.len());
        ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (icon)
        ico.extend_from_slice(&1u16.to_le_bytes()); // count = 1
        ico.push(size as u8); // width
        ico.push(size as u8); // height
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
        ico.extend_from_slice(&(png_bytes.len() as u32).to_le_bytes()); // size
        ico.extend_from_slice(&22u32.to_le_bytes()); // offset
        ico.extend_from_slice(&png_bytes);
        std::fs::write(&ico_path, ico).unwrap();
    }
}
