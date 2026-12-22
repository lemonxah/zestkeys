use crate::backdrop::Photo;
use bytemuck::{Pod, Zeroable};
use nice_plug_iced::iced::widget::shader::{self, Viewport};
use nice_plug_iced::iced::{Color, Rectangle, mouse, wgpu};
use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Accent,
    Pitch,
    Velocity,
    Hands,
    Retro,
}

const PALETTE: [u32; 12] = [
    0x7ABFC7, 0x8A46AE, 0x68A941, 0x7C70DA, 0xD0DC71, 0x8A5F29, 0xC1816F, 0xAFF29C, 0xBB776D,
    0x9AE29B, 0xADADAD, 0xFFFFFF,
];

impl Tint {
    pub const ALL: [Tint; 5] = [Tint::Accent, Tint::Pitch, Tint::Velocity, Tint::Hands, Tint::Retro];

    pub fn name(self) -> &'static str {
        match self {
            Tint::Accent => "Colour: instrument",
            Tint::Pitch => "Colour: pitch",
            Tint::Velocity => "Colour: velocity",
            Tint::Hands => "Colour: two hands",
            Tint::Retro => "Colour: 8-bit",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Tint::Accent => Tint::Pitch,
            Tint::Pitch => Tint::Velocity,
            Tint::Velocity => Tint::Hands,
            Tint::Hands => Tint::Retro,
            Tint::Retro => Tint::Accent,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Stars,
    Black,
    Image,
}

impl Backdrop {
    pub fn name(self) -> &'static str {
        match self {
            Backdrop::Stars => "Backdrop: stars",
            Backdrop::Black => "Backdrop: black",
            Backdrop::Image => "Backdrop: image",
        }
    }

    pub fn next(self, image: bool) -> Self {
        match self {
            Backdrop::Stars => Backdrop::Black,
            Backdrop::Black if image => Backdrop::Image,
            Backdrop::Black | Backdrop::Image => Backdrop::Stars,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Off,
    Transparent,
    Green,
    Blue,
    Magenta,
}

impl Overlay {
    pub fn name(self) -> &'static str {
        match self {
            Overlay::Off => "OBS mode: off",
            Overlay::Transparent => "OBS mode: transparent",
            Overlay::Green => "OBS mode: green key",
            Overlay::Blue => "OBS mode: blue key",
            Overlay::Magenta => "OBS mode: magenta key",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Overlay::Off => Overlay::Transparent,
            Overlay::Transparent => Overlay::Green,
            Overlay::Green => Overlay::Blue,
            Overlay::Blue => Overlay::Magenta,
            Overlay::Magenta => Overlay::Off,
        }
    }

    pub fn key(self) -> Option<[f32; 3]> {
        match self {
            Overlay::Off | Overlay::Transparent => None,
            Overlay::Green => Some([0.0, 1.0, 0.0]),
            Overlay::Blue => Some([0.0, 0.0, 1.0]),
            Overlay::Magenta => Some([1.0, 0.0, 1.0]),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Note {
    key: u8,
    velocity: f32,
    start: f64,
    end: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub tint: Tint,
    pub backdrop: Backdrop,
    pub overlay: Overlay,
    pub keys: bool,
    pub speed: f32,
}

pub struct Stage {
    notes: VecDeque<Note>,
    pub options: Options,
    pub photo: Option<Arc<Photo>>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Instance {
    rect: [f32; 4],
    color: [f32; 4],
    shape: [f32; 4],
}

fn hue(h: f32, s: f32, v: f32) -> [f32; 3] {
    let f = |n: f32| {
        let k = (n + h * 6.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [f(5.0), f(3.0), f(1.0)]
}

fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}

impl Stage {
    pub fn new(retro: bool) -> Self {
        Self {
            notes: VecDeque::new(),
            options: Options {
                tint: if retro { Tint::Retro } else { Tint::Accent },
                backdrop: Backdrop::Stars,
                overlay: Overlay::Off,
                keys: true,
                speed: 170.0,
            },
            photo: None,
        }
    }

    pub fn press(&mut self, key: u8, velocity: f32, time: f64) {
        self.release(key, time);
        self.notes.push_back(Note { key, velocity, start: time, end: None });
        if self.notes.len() > 1500 {
            self.notes.pop_front();
        }
    }

    pub fn release(&mut self, key: u8, time: f64) {
        for n in self.notes.iter_mut().filter(|n| n.key == key && n.end.is_none()) {
            n.end = Some(time.max(n.start + 0.03));
        }
    }

    pub fn tidy(&mut self, now: f64) {
        let gone = 1400.0 / self.options.speed as f64;
        self.notes.retain(|n| n.end.is_none_or(|e| now - e < gone));
    }

    fn color(&self, n: &Note, accent: [f32; 3]) -> [f32; 3] {
        let v = 0.62 + 0.38 * n.velocity;
        match self.options.tint {
            Tint::Accent => accent.map(|c| c * v),
            Tint::Pitch => hue((n.key % 12) as f32 / 12.0, 0.62, 0.45 + 0.55 * v),
            Tint::Velocity => hue(0.62 - 0.62 * n.velocity, 0.7, 0.98),
            Tint::Retro => {
                let c = PALETTE[n.key as usize % 12];
                [16, 8, 0].map(|b| (c >> b & 255) as f32 / 255.0)
            }
            Tint::Hands if n.key < 60 => [0.30 * v, 0.62 * v, 1.0 * v],
            Tint::Hands => [0.42 * v, 0.95 * v, 0.50 * v],
        }
    }

    pub fn picture(
        &self,
        now: f64,
        accent: [f32; 3],
        line: f32,
        width: f32,
        lane: impl Fn(u8) -> (f32, f32, bool),
    ) -> Picture {
        let mut out = Vec::with_capacity(self.notes.len() * 8 + 64);
        let speed = self.options.speed;
        let whole = [0.0, 0.0, width, line];
        let overlay = self.options.overlay;
        let base = match (overlay.key(), self.options.backdrop) {
            (Some([r, g, b]), _) => ([r, g, b, 1.0], 4.0),
            (None, Backdrop::Stars) => ([accent[0], accent[1], accent[2], 1.0], 3.0),
            (None, Backdrop::Image) if self.photo.is_some() => ([0.0, 0.0, 0.0, 1.0], 5.0),
            (None, Backdrop::Black | Backdrop::Image) => ([0.0, 0.0, 0.0, 1.0], 4.0),
        };
        if overlay != Overlay::Transparent {
            out.push(Instance { rect: whole, color: base.0, shape: [base.1, 0.0, 0.0, 0.0] });
        }
        if overlay == Overlay::Off && self.options.backdrop == Backdrop::Stars {
            for key in (24..=108).step_by(12) {
                let (x, _, _) = lane(key);
                out.push(Instance {
                    rect: [x - 0.5, 0.0, 1.0, line],
                    color: [1.0, 1.0, 1.0, 0.045],
                    shape: [4.0, 0.0, 0.0, 0.0],
                });
            }
        }
        for black in [false, true] {
            for n in &self.notes {
                let (x, w, is_black) = lane(n.key);
                if is_black != black {
                    continue;
                }
                let head = line - ((now - n.start) as f32 * speed).max(0.0);
                let tail = n.end.map_or(line, |e| line - ((now - e) as f32 * speed).max(0.0));
                if tail < -20.0 {
                    continue;
                }
                let c = self.color(n, accent);
                let shade = if black { 0.82 } else { 1.0 };
                let fade = (tail / (line * 0.22)).clamp(0.0, 1.0);
                let height = (tail - head).max(5.0);
                out.push(Instance {
                    rect: [x + 1.0, tail - height, w - 2.0, height],
                    color: [c[0] * shade, c[1] * shade, c[2] * shade, fade],
                    shape: [0.0, if self.options.tint == Tint::Retro { 0.0 } else { 5.0 }, 22.0, if n.end.is_none() { 1.0 } else { 0.0 }],
                });
            }
        }
        for n in &self.notes {
            let (x, w, _) = lane(n.key);
            let c = self.color(n, accent);
            let since = n.end.map_or(0.0, |e| (now - e) as f32);
            if since < 0.25 {
                let age = (now - n.start) as f32;
                let power = (1.0 - since / 0.25) * (0.55 + 0.45 * (-age * 5.0).exp() + 0.35 * n.velocity);
                out.push(Instance {
                    rect: [x, line - 190.0, w, 190.0],
                    color: [c[0], c[1], c[2], power.max(0.0)],
                    shape: [2.0, 0.0, 26.0, 0.0],
                });
            }
            const LIFE: f32 = 1.3;
            let rate = 26.0 + 30.0 * n.velocity;
            let burst = 10 + (n.velocity * 16.0) as u32;
            let age = (now - n.start) as f32;
            let until = n.end.map_or(age, |e| (e - n.start) as f32);
            let seed = (n.start * 1000.0) as u32 ^ ((n.key as u32) << 20);
            let first = burst + ((age - LIFE).max(0.0) * rate) as u32;
            let last = burst + (until * rate) as u32;
            let early = if age < LIFE { 0..burst } else { 0..0 };
            for i in early.chain(first..last) {
                let born = if i < burst { 0.0 } else { (i - burst) as f32 / rate };
                let t = age - born;
                let life = LIFE * (0.45 + 0.55 * hash(seed, i * 4));
                if t < 0.0 || t > life {
                    continue;
                }
                let kick = if i < burst { 1.7 } else { 1.0 };
                let side = (hash(seed, i * 4 + 1) - 0.5) * 95.0 * kick;
                let rise = (60.0 + 190.0 * hash(seed, i * 4 + 2)) * kick * (0.5 + 0.5 * n.velocity);
                let drag = (1.0 - (-2.4 * t).exp()) / 2.4;
                let sway = (t * 6.0 + hash(seed, i) * 6.3).sin() * 5.0 * t;
                let px = x + w * hash(seed, i * 4 + 3) + side * drag + sway;
                let py = line - rise * drag + 16.0 * t * t;
                let size = 1.5 + 3.0 * hash(seed, i * 4 + 5);
                let light = (1.0 - t / life).powf(1.3) * 0.9;
                out.push(Instance {
                    rect: [px - size, py - size, size * 2.0, size * 2.0],
                    color: [c[0], c[1], c[2], light],
                    shape: [1.0, 0.0, size * 1.6, 0.0],
                });
            }
        }
        out.push(Instance {
            rect: [0.0, line - 1.5, width, 1.5],
            color: [accent[0], accent[1], accent[2], 0.8],
            shape: [4.0, 0.0, 0.0, 0.0],
        });
        Picture {
            instances: out,
            width,
            time: (now % 3600.0) as f32,
            photo: if base.1 == 5.0 { self.photo.clone() } else { None },
            cover: if overlay == Overlay::Off { 0.0 } else { 1.0 },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Picture {
    instances: Vec<Instance>,
    width: f32,
    time: f32,
    cover: f32,
    photo: Option<Arc<Photo>>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    size: [f32; 2],
    time: f32,
    scale: f32,
    cover: f32,
    aspect: f32,
    spare: [f32; 2],
}

pub struct Pipeline {
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    group: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bind: wgpu::BindGroup,
    photo: Option<Arc<Photo>>,
    srgb: bool,
    buffer: wgpu::Buffer,
    capacity: usize,
    count: u32,
}

fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stage instances"),
        size: (capacity * size_of::<Instance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn bind_photo(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    group: &wgpu::BindGroupLayout,
    globals: &wgpu::Buffer,
    sampler: &wgpu::Sampler,
    (width, height, pixels): (u32, u32, &[u8]),
    srgb: bool,
) -> wgpu::BindGroup {
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("stage photo"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        texture.as_image_copy(),
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        size,
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stage"),
        layout: group,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
        ],
    })
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("stage"),
            source: wgpu::ShaderSource::Wgsl(include_str!("stage.wgsl").into()),
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stage globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stage"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("stage"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let srgb = format.is_srgb();
        let bind = bind_photo(device, queue, &group, &globals, &sampler, (1, 1, &[0; 4]), srgb);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stage"),
            bind_group_layouts: &[&group],
            push_constant_ranges: &[],
        });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("stage"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                }],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });
        Self {
            pipeline,
            globals,
            group,
            sampler,
            bind,
            photo: None,
            srgb,
            buffer: instance_buffer(device, 4096),
            capacity: 4096,
            count: 0,
        }
    }
}

impl shader::Primitive for Picture {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let density = viewport.scale_factor() as f32;
        let k = bounds.width / self.width * density;
        let scaled: Vec<Instance> = self
            .instances
            .iter()
            .map(|i| Instance {
                rect: i.rect.map(|v| v * k),
                color: i.color,
                shape: [i.shape[0], i.shape[1] * k, i.shape[2] * k, i.shape[3]],
            })
            .collect();
        if scaled.len() > pipeline.capacity {
            pipeline.capacity = scaled.len().next_power_of_two();
            pipeline.buffer = instance_buffer(device, pipeline.capacity);
        }
        if let Some(photo) = &self.photo
            && !pipeline.photo.as_ref().is_some_and(|p| Arc::ptr_eq(p, photo))
        {
            pipeline.bind = bind_photo(
                device,
                queue,
                &pipeline.group,
                &pipeline.globals,
                &pipeline.sampler,
                (photo.width, photo.height, &photo.pixels),
                pipeline.srgb,
            );
            pipeline.photo = Some(photo.clone());
        }
        let globals = Globals {
            size: [bounds.width * density, bounds.height * density],
            time: self.time,
            scale: k,
            cover: self.cover,
            aspect: self.photo.as_ref().map_or(1.0, |p| p.width as f32 / p.height as f32),
            spare: [0.0; 2],
        };
        queue.write_buffer(&pipeline.globals, 0, bytemuck::bytes_of(&globals));
        queue.write_buffer(&pipeline.buffer, 0, bytemuck::cast_slice(&scaled));
        pipeline.count = scaled.len() as u32;
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.pipeline);
        pass.set_bind_group(0, &pipeline.bind, &[]);
        pass.set_vertex_buffer(0, pipeline.buffer.slice(..));
        pass.draw(0..4, 0..pipeline.count);
        true
    }
}

pub struct Screen<F>(pub F);

impl<M, F: Fn(Rectangle) -> Picture> shader::Program<M> for Screen<F> {
    type State = ();
    type Primitive = Picture;

    fn draw(&self, _state: &(), _cursor: mouse::Cursor, bounds: Rectangle) -> Picture {
        (self.0)(bounds)
    }
}

pub fn components(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b]
}
