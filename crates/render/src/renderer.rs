use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use bytemuck::{Pod, Zeroable};
use draw::{DrawList, Mode, StrokeRow, Vertex, View};

use crate::timer::Timer;
use crate::{AtlasImage, Error, Image, paper, screen};

const PAPER: [f32; 3] = [0.941, 0.91, 0.839];
const NIGHT: [f32; 3] = [0.055, 0.05, 0.062];

#[derive(Clone, Copy, Debug, Pod, Zeroable)]
#[repr(C)]
struct Globals {
    view: [f32; 4],
    size: [f32; 2],
    negative: f32,
    time: f32,
    pigments: [[f32; 4]; 8],
}

/// Owns the GPU device and everything needed to paint a [`DrawList`].
#[derive(Debug)]
pub struct Renderer {
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    size: [u32; 2],
    ink: wgpu::RenderPipeline,
    sheet: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    globals: wgpu::Buffer,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    quads: usize,
    timer: Option<Timer>,
    frame: u64,
    /// The last two submitted frames, oldest first.
    submitted: [Option<wgpu::SubmissionIndex>; 2],
    faults: Faults,
}

/// What went wrong on the device since it was created. wgpu reports it from any call, on any thread.
#[derive(Clone, Debug, Default)]
struct Faults {
    lost: Arc<AtomicBool>,
    first: Arc<Mutex<Option<String>>>,
}

impl Renderer {
    /// Compiles every pipeline and draws once with each brush, so nothing is left to prepare during a match.
    /// Without a surface, the renderer only works offscreen.
    pub async fn new(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        size: [u32; 2],
        atlas: &AtlasImage,
    ) -> Result<Renderer, Error> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .map_err(|e| Error::NoDevice(e.to_string()))?;
        let format = match surface {
            Some(s) => screen::formats(&s.get_capabilities(&adapter).formats)?.1,
            None => wgpu::TextureFormat::Rgba8Unorm,
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("game"),
                required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
                required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::Performance,
                ..Default::default()
            })
            .await
            .map_err(|e| Error::NoDevice(e.to_string()))?;
        let faults = Faults::watch(&device);
        let limits = device.limits();
        let [w, h] = atlas.size();
        if w.max(h) > limits.max_texture_dimension_2d || atlas.pages().len() as u32 > limits.max_texture_array_layers {
            return Err(Error::Image(format!("this GPU cannot hold {} atlas pages of {w}x{h}", atlas.pages().len())));
        }

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = bindings_layout(&device);
        let bindings = bindings(&device, &queue, &layout, &globals, atlas);
        let [ink, sheet] = pipelines(&device, &layout, format);
        let (vertices, indices) = quad_buffers(&device, DrawList::FIRST_QUADS);
        let timer = Timer::new(&device, &queue);
        let mut renderer = Renderer {
            adapter,
            device,
            queue,
            format,
            size: [0, 0],
            ink,
            sheet,
            bindings,
            globals,
            vertices,
            indices,
            quads: DrawList::FIRST_QUADS,
            timer,
            frame: 0,
            submitted: [None, None],
            faults,
        };
        renderer.warm_up()?;
        renderer.resize(size);
        Ok(renderer)
    }

    fn warm_up(&mut self) -> Result<(), Error> {
        self.resize([64, 64]);
        let target = self.offscreen_target();
        let view = target.create_view(&Default::default());
        let mut list = DrawList::new();
        for negative in [0.0, 1.0] {
            list.begin(View { zoom: 1.0, size: [64.0, 64.0], ..Default::default() });
            list.negative = negative;
            list.screen(Mode::Mist, [-1.0, 1.0], 1.0, 0.0);
            list.shape(Mode::Bloom, [0.0; 2], [500.0; 2], 0.0, [0.7, 0.5, 1.0]);
            list.shape(Mode::Drop, [0.0; 2], [500.0; 2], 0.0, [0.5, 0.0, 0.0]);
            for mode in [Mode::Smoke, Mode::Splat, Mode::Shock] {
                list.shape(mode, [0.0; 2], [500.0; 2], 0.0, [0.5, 0.5, 1.0]);
            }
            let row = |x| StrokeRow { at: [x, 0.0], half_width: 400.0, dryness: 0.1, length: x };
            list.stroke(&[row(-900.0), row(900.0)], 1.0, 1.0);
            list.circle([0.0; 2], 400.0, [1.0; 4]);
            self.render(&list, &view);
        }
        self.wait();
        self.check()
    }

    /// Format of the views `render` draws to.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    pub fn adapter(&self) -> &wgpu::Adapter {
        &self.adapter
    }

    /// Size of the target in pixels. Zero is fine: a minimised window draws nothing.
    pub fn resize(&mut self, size: [u32; 2]) {
        let max = self.device.limits().max_texture_dimension_2d;
        self.size = size.map(|v| v.min(max));
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// Reports a lost device, or the first command the GPU refused since the last call.
    pub fn check(&self) -> Result<(), Error> {
        if self.faults.lost.load(Ordering::Acquire) {
            return Err(Error::DeviceLost);
        }
        match self.faults.first.lock().unwrap_or_else(PoisonError::into_inner).take() {
            Some(message) => Err(Error::Gpu(message)),
            None => Ok(()),
        }
    }

    /// Blocks until the GPU has finished everything it was given.
    pub fn wait(&self) {
        // A failed wait means a lost device, which `check` reports.
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// GPU time of the most recent finished frame, when the GPU can measure it.
    pub fn gpu_time(&mut self) -> Option<Duration> {
        self.timer.as_mut()?.latest()
    }

    /// Paints a frame. The target must be `size` pixels, in `format`.
    pub fn render(&mut self, list: &DrawList, target: &wgpu::TextureView) {
        if self.size.contains(&0) || self.faults.lost.load(Ordering::Acquire) {
            return;
        }
        let vertices = list.vertices();
        self.reserve(vertices.len() / 4);
        if !vertices.is_empty() {
            self.queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(vertices));
        }
        self.queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&self.globals_for(list)));

        // The pass clears to bare paper already, which makes a leading sheet of paper redundant.
        let first = u32::from(vertices.first().is_some_and(|v| v.tag[0] == Mode::Paper as u8));
        let count = (vertices.len() / 4) as u32;
        if let Some(timer) = &mut self.timer {
            timer.latest();
        }
        let slot = self.timer.as_ref().and_then(|t| t.free_slot());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(bare_paper(list.negative)),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                timestamp_writes: self.timer.as_ref().zip(slot).map(|(t, slot)| t.writes(slot)),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.bindings, &[]);
            if first < count {
                pass.set_pipeline(&self.ink);
                pass.set_vertex_buffer(0, self.vertices.slice(..));
                pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(first * 6..count * 6, 0, 0..1);
            }
            pass.set_pipeline(&self.sheet);
            pass.draw(0..3, 0..1);
        }
        self.frame += 1;
        if let (Some(timer), Some(slot)) = (&mut self.timer, slot) {
            timer.read_back(&mut encoder, slot, self.frame);
        }
        let index = self.queue.submit([encoder.finish()]);
        self.submitted = [self.submitted[1].take(), index];
    }

    /// Blocks while the GPU is more than one frame behind. Frames piling up there are as many frames of input lag.
    pub fn catch_up(&mut self) {
        if let Some(index) = self.submitted[0].take() {
            // A failed wait means a lost device, which `check` reports.
            let _ = self
                .device
                .poll(wgpu::PollType::Wait { submission_index: Some(index), timeout: Some(Duration::from_secs(1)) });
        }
    }

    /// Paints a frame offscreen and reads it back.
    pub async fn capture(&mut self, list: &DrawList) -> Result<Image, Error> {
        let [w, h] = self.size;
        if w == 0 || h == 0 {
            return Ok(Image { size: self.size, rgba: Vec::new() });
        }
        let target = self.offscreen_target();
        self.render(list, &target.create_view(&Default::default()));
        let row = w * 4;
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("capture"),
            size: u64::from(padded) * u64::from(h),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: None },
            },
            target.size(),
        );
        self.queue.submit([encoder.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |_| {});
        self.wait();
        self.check()?;
        let view = buffer.get_mapped_range(..).map_err(|e| Error::Gpu(e.to_string()))?;
        let mut rgba = Vec::with_capacity(row as usize * h as usize);
        for line in view.chunks_exact(padded as usize) {
            rgba.extend_from_slice(&line[..row as usize]);
        }
        if matches!(self.format, wgpu::TextureFormat::Bgra8Unorm) {
            rgba.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
        }
        Ok(Image { size: self.size, rgba })
    }

    fn offscreen_target(&self) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: self.size[0], height: self.size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    fn reserve(&mut self, quads: usize) {
        if quads > self.quads {
            self.quads = quads.next_power_of_two();
            (self.vertices, self.indices) = quad_buffers(&self.device, self.quads);
        }
    }

    fn globals_for(&self, list: &DrawList) -> Globals {
        let v = list.view();
        let scale = v.scale();
        let (x, y) = (2.0 * scale / v.size[0].max(1.0), -2.0 * scale / v.size[1].max(1.0));
        Globals {
            view: [x, y, -v.center[0] * x, -v.center[1] * y],
            size: self.size.map(|v| v as f32),
            negative: list.negative.clamp(0.0, 1.0),
            time: v.time,
            pigments: list.pigments.map(|[r, g, b]| [r, g, b, 0.0]),
        }
    }
}

impl Faults {
    fn watch(device: &wgpu::Device) -> Faults {
        let faults = Faults::default();
        let lost = faults.lost.clone();
        device.set_device_lost_callback(move |_, _| lost.store(true, Ordering::Release));
        let first = faults.first.clone();
        device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            first.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| error.to_string());
        }));
        faults
    }
}

fn bare_paper(negative: f32) -> wgpu::Color {
    let n = negative.clamp(0.0, 1.0);
    let [r, g, b] = [0, 1, 2].map(|i| f64::from(PAPER[i] + (NIGHT[i] - PAPER[i]) * n));
    wgpu::Color { r, g, b, a: 1.0 }
}

fn quad_buffers(device: &wgpu::Device, quads: usize) -> (wgpu::Buffer, wgpu::Buffer) {
    let vertices = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("quads"),
        size: (quads * 4 * size_of::<Vertex>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let order: Vec<u32> = (0..quads as u32).flat_map(|q| [0, 1, 2, 2, 1, 3].map(|c| q * 4 + c)).collect();
    let indices = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("quad corners"),
        size: (order.len() * size_of::<u32>()) as u64,
        usage: wgpu::BufferUsages::INDEX,
        mapped_at_creation: true,
    });
    if let Ok(mut view) = indices.get_mapped_range_mut(..) {
        view.copy_from_slice(bytemuck::cast_slice(&order));
    }
    indices.unmap();
    (vertices, indices)
}

fn bindings_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    };
    let texture = |view_dimension| wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension,
        multisampled: false,
    };
    let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
    let uniform = wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ink"),
        entries: &[
            entry(0, uniform),
            entry(1, texture(wgpu::TextureViewDimension::D2Array)),
            entry(2, sampler),
            entry(3, texture(wgpu::TextureViewDimension::D2)),
            entry(4, texture(wgpu::TextureViewDimension::D2)),
            entry(5, sampler),
        ],
    })
}

fn bindings(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    globals: &wgpu::Buffer,
    atlas: &AtlasImage,
) -> wgpu::BindGroup {
    use wgpu::TextureFormat::{R8Unorm, Rgba8Unorm};
    let side = paper::NOISE_SIZE as u32;
    let levels = atlas.mip_levels();
    let pages: Vec<&[u8]> = atlas.pages().iter().map(Vec::as_slice).collect();
    let atlas = texture(device, queue, "atlas", atlas.size(), Rgba8Unorm, levels, &pages);
    let noise = texture(device, queue, "noise", [side; 2], R8Unorm, side.ilog2() + 1, &[&paper::noise()]);
    let sheet = texture(device, queue, "paper", paper::PAPER_SIZE.map(|v| v as u32), R8Unorm, 1, &[&paper::paper()]);
    let sampler = |label, address: wgpu::AddressMode, anisotropy| {
        device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            address_mode_u: address,
            address_mode_v: address,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: anisotropy,
            ..Default::default()
        })
    };
    let atlas_view = atlas.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let (noise_view, sheet_view) = (noise.create_view(&Default::default()), sheet.create_view(&Default::default()));
    // Turning bodies and bent ribbons squeeze parts along one axis, which plain mip levels would blur along both.
    let clamp = sampler("atlas", wgpu::AddressMode::ClampToEdge, 8);
    let tile = sampler("tile", wgpu::AddressMode::Repeat, 1);
    let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ink"),
        layout,
        entries: &[
            entry(0, globals.as_entire_binding()),
            entry(1, wgpu::BindingResource::TextureView(&atlas_view)),
            entry(2, wgpu::BindingResource::Sampler(&clamp)),
            entry(3, wgpu::BindingResource::TextureView(&noise_view)),
            entry(4, wgpu::BindingResource::TextureView(&sheet_view)),
            entry(5, wgpu::BindingResource::Sampler(&tile)),
        ],
    })
}

/// Uploads one image per layer and builds the smaller levels on the GPU.
fn texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
    levels: u32,
    layers: &[&[u8]],
) -> wgpu::Texture {
    let bytes_per_texel = if format == wgpu::TextureFormat::R8Unorm { 1 } else { 4 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: layers.len() as u32 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for (layer, texels) in layers.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: 0, z: layer as u32 },
                aspect: wgpu::TextureAspect::All,
            },
            texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * bytes_per_texel),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }
    if levels > 1 {
        shrink(device, queue, &texture);
    }
    texture
}

fn shrink(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) {
    let shader = device.create_shader_module(wgpu::include_wgsl!("mips.wgsl"));
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("mips"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(texture.format().into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    for layer in 0..texture.depth_or_array_layers() {
        let level = |mip| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_mip_level: mip,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        for mip in 1..texture.mip_level_count() {
            let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("mips"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&level(mip - 1)),
                }],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mips"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &level(mip),
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bindings, &[]);
            pass.draw(0..3, 0..1);
        }
    }
    queue.submit([encoder.finish()]);
}

/// The ink pipeline, then the sheet laid over the finished frame.
fn pipelines(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> [wgpu::RenderPipeline; 2] {
    let shader = device.create_shader_module(wgpu::include_wgsl!("ink.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("ink"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let attributes = wgpu::vertex_attr_array![
        0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32, 4 => Uint8x4
    ];
    let quads = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &attributes,
    };
    let twice = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Dst,
        dst_factor: wgpu::BlendFactor::Src,
        operation: wgpu::BlendOperation::Add,
    };
    let keep = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    let build = |label, vertex, fragment, buffers: &[Option<wgpu::VertexBufferLayout<'_>>], blend| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(vertex),
                compilation_options: Default::default(),
                buffers,
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(fragment),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    [
        build("ink", "vertex", "fragment", &[Some(quads)], wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        build("sheet", "sheet_vertex", "sheet_fragment", &[], wgpu::BlendState { color: twice, alpha: keep }),
    ]
}
