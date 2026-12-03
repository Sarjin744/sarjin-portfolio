use bytemuck::{Pod, Zeroable};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasGradient, CanvasRenderingContext2d, HtmlCanvasElement, Window};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferBindingType, BufferDescriptor,
    BufferUsages, Color, ColorTargetState, ColorWrites, CommandEncoderDescriptor,
    CurrentSurfaceTexture, Device, DeviceDescriptor, FragmentState, Instance, Limits, LoadOp,
    MultisampleState, Operations, PipelineLayoutDescriptor, PowerPreference, PresentMode,
    PrimitiveState, Queue, RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, RequestAdapterOptions, ShaderModuleDescriptor, ShaderSource,
    ShaderStages, StoreOp, Surface, SurfaceColorSpace, SurfaceConfiguration, SurfaceTarget,
    TextureUsages, TextureViewDescriptor, VertexAttribute, VertexBufferLayout, VertexFormat,
    VertexState, VertexStepMode,
};

use crate::particles::ParticleInstance;

/// Per-frame immutable view passed from the runtime loop into any render backend.
pub struct FrameView<'a> {
    pub elapsed_sec: f32,
    pub pointer: [f32; 2],
    pub pointer_down: bool,
    pub scroll_parallax: f32,
    pub quality: f32,
    pub reduced_motion: bool,
    pub upload_particles: bool,
    pub particles: &'a [ParticleInstance],
}

/// Metadata describing the active rendering backend and WebGPU availability.
#[derive(Clone, Debug)]
pub struct RendererInfo {
    pub backend_kind: &'static str,
    pub adapter_name: String,
    pub webgpu_available: bool,
    pub is_hardware_webgpu: bool,
}

/// Backend-agnostic rendering contract separating GPU/2D implementation from app logic.
pub trait RenderBackend {
    fn info(&self) -> &RendererInfo;
    fn resize(&mut self, width: u32, height: u32);
    fn render(&mut self, frame: &FrameView<'_>) -> Result<(), String>;
}

/// Static-dispatch renderer wrapper choosing WebGPU with graceful Canvas2D fallback.
pub enum Renderer {
    WebGpu(WebGpuBackend),
    Canvas2d(Canvas2dBackend),
}

impl Renderer {
    /// Initializes WebGPU when available, falling back gracefully to Canvas2D if unsupported.
    pub async fn init(
        window: &Window,
        canvas: HtmlCanvasElement,
        width: u32,
        height: u32,
        max_particles: usize,
    ) -> Result<Self, String> {
        let webgpu_api_present = has_webgpu_api(window);
        let force_fallback = crate::input::has_query_param(window, "renderer", "2d");

        if !force_fallback && webgpu_api_present {
            match WebGpuBackend::new(canvas.clone(), width, height, max_particles).await {
                Ok(gpu) => return Ok(Self::WebGpu(gpu)),
                Err(err) => {
                    web_sys::console::warn_1(&JsValue::from_str(&format!(
                        "WebGPU initialization failed, using Canvas2D fallback: {err}"
                    )));
                }
            }
        }

        let fallback = Canvas2dBackend::new(canvas, width, height, webgpu_api_present)?;
        Ok(Self::Canvas2d(fallback))
    }
}

impl RenderBackend for Renderer {
    fn info(&self) -> &RendererInfo {
        match self {
            Self::WebGpu(b) => b.info(),
            Self::Canvas2d(b) => b.info(),
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        match self {
            Self::WebGpu(b) => b.resize(width, height),
            Self::Canvas2d(b) => b.resize(width, height),
        }
    }

    fn render(&mut self, frame: &FrameView<'_>) -> Result<(), String> {
        match self {
            Self::WebGpu(b) => b.render(frame),
            Self::Canvas2d(b) => b.render(frame),
        }
    }
}

fn has_webgpu_api(window: &Window) -> bool {
    let nav = window.navigator();
    js_sys::Reflect::get(nav.as_ref(), &JsValue::from_str("gpu"))
        .map(|v| !v.is_undefined() && !v.is_null())
        .unwrap_or(false)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    resolution: [f32; 2],
    pointer: [f32; 2],
    time: f32,
    pointer_down: f32,
    scroll_parallax: f32,
    quality: f32,
    reduced_motion: f32,
    _pad: [f32; 3],
}

const SHADER_WGSL: &str = r#"
struct Uniforms {
    resolution: vec2<f32>,
    pointer: vec2<f32>,
    time: f32,
    pointer_down: f32,
    scroll_parallax: f32,
    quality: f32,
    reduced_motion: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct BgOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_bg(@builtin(vertex_index) vid: u32) -> BgOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = positions[vid];
    var out: BgOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = p;
    return out;
}

@fragment
fn fs_bg(in: BgOut) -> @location(0) vec4<f32> {
    let aspect = u.resolution.x / max(u.resolution.y, 1.0);
    let motion = 1.0 - u.reduced_motion;
    let t = u.time * motion;
    let scroll_shift = u.scroll_parallax * motion;

    var uv_distorted = in.uv;
    if (u.quality >= 0.45 && motion > 0.5) {
        let p_vec = vec2<f32>((in.uv.x - u.pointer.x) * aspect, in.uv.y - u.pointer.y);
        let p_dist = length(p_vec);
        let lens = exp(-p_dist * p_dist * 3.2) * 0.022;
        let caustic_x = sin(in.uv.y * 3.2 + t * 0.28 + scroll_shift * 1.4) * 0.012;
        let caustic_y = cos(in.uv.x * 2.6 - t * 0.22 - scroll_shift * 1.1) * 0.012;
        uv_distorted += vec2<f32>(caustic_x, caustic_y) + p_vec * lens;
    }

    let depth_y = uv_distorted.y + scroll_shift * 0.22;
    let wave = 0.5 + 0.5 * sin(t * 0.26 + uv_distorted.x * 1.15 - depth_y * 0.85);
    var color = mix(
        vec3<f32>(0.022, 0.030, 0.048),
        vec3<f32>(0.042, 0.062, 0.096),
        clamp(wave * 0.55 + (1.0 - uv_distorted.y) * 0.22, 0.0, 1.0)
    );

    if (u.quality >= 0.85 && motion > 0.5) {
        let band = sin(uv_distorted.x * 2.4 + uv_distorted.y * 1.8 - t * 0.35 + scroll_shift * 2.0);
        let shimmer = pow(0.5 + 0.5 * band, 4.0) * 0.028;
        color += vec3<f32>(0.22, 0.48, 0.72) * shimmer;
    }

    let delta = vec2<f32>((in.uv.x - u.pointer.x) * aspect, in.uv.y - u.pointer.y);
    let dist = length(delta);
    let cursor_light = exp(-dist * dist * 2.1) * (0.11 + u.pointer_down * 0.07);
    let cursor_core = exp(-dist * dist * 26.0) * (0.06 + u.pointer_down * 0.06);
    let press_ring = exp(-pow((dist - 0.16) * 16.0, 2.0)) * 0.055 * u.pointer_down;

    color += vec3<f32>(0.20, 0.55, 0.86) * (cursor_light + cursor_core + press_ring);

    let edge_vignette = clamp(1.0 - dot(in.uv * 0.55, in.uv * 0.55) * 0.22, 0.78, 1.0);
    return vec4<f32>(color * edge_vignette, 1.0);
}

struct ParticleIn {
    @location(0) center: vec2<f32>,
    @location(1) vel: vec2<f32>,
    @location(2) radius: f32,
    @location(3) alpha: f32,
    @location(4) phase: f32,
};

struct ParticleOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) alpha: f32,
};

@vertex
fn vs_particle(
    @builtin(vertex_index) vid: u32,
    inst: ParticleIn,
) -> ParticleOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    let corner = quad[vid];
    let aspect = u.resolution.x / max(u.resolution.y, 1.0);
    let motion = 1.0 - u.reduced_motion;
    let t = u.time * motion;

    let depth = 0.35 + 0.65 * fract(inst.phase * 0.15915494);
    let parallax = vec2<f32>(
        -u.pointer.x * 0.032 * depth * motion,
        u.scroll_parallax * 0.24 * depth * motion - u.pointer.y * 0.025 * depth * motion
    );

    let pulse = 0.9 + 0.1 * sin(t * 1.3 + inst.phase);
    let r = inst.radius * pulse * (0.85 + 0.3 * depth);
    let offset = vec2<f32>(corner.x * r / max(aspect, 0.1), corner.y * r);

    var wrapped = inst.center + parallax;
    wrapped.y = fract((wrapped.y + 1.06) / 2.12) * 2.12 - 1.06;

    var out: ParticleOut;
    out.pos = vec4<f32>(wrapped + offset, 0.0, 1.0);
    out.local = corner;
    out.alpha = inst.alpha * (0.82 + 0.18 * sin(t * 1.05 + inst.phase)) * (0.65 + 0.35 * depth);
    return out;
}

@fragment
fn fs_particle(in: ParticleOut) -> @location(0) vec4<f32> {
    let d = dot(in.local, in.local);
    if (d > 1.0) {
        discard;
    }
    let falloff = (1.0 - d) * (1.0 - d);
    return vec4<f32>(0.48, 0.80, 0.98, in.alpha * falloff);
}
"#;

/// Hardware-accelerated WebGPU renderer built on `wgpu` with pre-allocated reusable GPU buffers.
pub struct WebGpuBackend {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    uniform_buffer: Buffer,
    uniform_bind_group: BindGroup,
    particle_buffer: Buffer,
    particle_capacity: usize,
    bg_pipeline: RenderPipeline,
    particle_pipeline: RenderPipeline,
    info: RendererInfo,
}

impl WebGpuBackend {
    pub async fn new(
        canvas: HtmlCanvasElement,
        width: u32,
        height: u32,
        max_particles: usize,
    ) -> Result<Self, String> {
        let instance = Instance::default();
        let surface = instance
            .create_surface(SurfaceTarget::Canvas(canvas))
            .map_err(|e| format!("Failed to create WebGPU surface: {e}"))?;

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("No compatible WebGPU adapter found: {e}"))?;

        let adapter_info = adapter.get_info();
        let is_hardware_webgpu = adapter_info.device_type != wgpu::DeviceType::Cpu;
        let adapter_name = if adapter_info.name.is_empty() {
            format!("{:?}", adapter_info.backend)
        } else {
            adapter_info.name
        };

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("sarjin-device"),
                required_features: wgpu::Features::empty(),
                required_limits: Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("Failed to request WebGPU device: {e}"))?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: SurfaceColorSpace::Auto,
            width: width.max(1),
            height: height.max(1),
            present_mode: PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let uniform_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("uniform-buffer"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("uniform-bgl"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX_FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let uniform_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("uniform-bg"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let particle_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("particle-instance-buffer"),
            size: (max_particles.max(1) * std::mem::size_of::<ParticleInstance>()) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("portfolio-shader"),
            source: ShaderSource::Wgsl(SHADER_WGSL.into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("portfolio-pipeline-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let bg_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("bg-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_bg"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_bg"),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });

        let particle_attribs = [
            VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: VertexFormat::Float32x2,
            },
            VertexAttribute {
                offset: 8,
                shader_location: 1,
                format: VertexFormat::Float32x2,
            },
            VertexAttribute {
                offset: 16,
                shader_location: 2,
                format: VertexFormat::Float32,
            },
            VertexAttribute {
                offset: 20,
                shader_location: 3,
                format: VertexFormat::Float32,
            },
            VertexAttribute {
                offset: 24,
                shader_location: 4,
                format: VertexFormat::Float32,
            },
        ];

        let particle_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("particle-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_particle"),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: std::mem::size_of::<ParticleInstance>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &particle_attribs,
                })],
                compilation_options: Default::default(),
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_particle"),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });

        Ok(Self {
            surface,
            device,
            queue,
            config,
            uniform_buffer,
            uniform_bind_group,
            particle_buffer,
            particle_capacity: max_particles,
            bg_pipeline,
            particle_pipeline,
            info: RendererInfo {
                backend_kind: "WebGPU",
                adapter_name,
                webgpu_available: true,
                is_hardware_webgpu,
            },
        })
    }
}

impl RenderBackend for WebGpuBackend {
    fn info(&self) -> &RendererInfo {
        &self.info
    }

    fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if w != self.config.width || h != self.config.height {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn render(&mut self, frame_view: &FrameView<'_>) -> Result<(), String> {
        let uniforms = Uniforms {
            resolution: [self.config.width as f32, self.config.height as f32],
            pointer: frame_view.pointer,
            time: frame_view.elapsed_sec,
            pointer_down: if frame_view.pointer_down { 1.0 } else { 0.0 },
            scroll_parallax: frame_view.scroll_parallax,
            quality: frame_view.quality,
            reduced_motion: if frame_view.reduced_motion { 1.0 } else { 0.0 },
            _pad: [0.0; 3],
        };
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));

        let draw_count = frame_view.particles.len().min(self.particle_capacity);
        if draw_count > 0 && frame_view.upload_particles {
            self.queue.write_buffer(
                &self.particle_buffer,
                0,
                bytemuck::cast_slice(&frame_view.particles[..draw_count]),
            );
        }

        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(tex) | CurrentSurfaceTexture::Suboptimal(tex) => tex,
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => return Ok(()),
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            CurrentSurfaceTexture::Validation => {
                return Err("Surface validation error".to_string());
            }
        };

        let view = frame
            .texture
            .create_view(&TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("frame-encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("main-render-pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.022,
                            g: 0.030,
                            b: 0.048,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });

            pass.set_pipeline(&self.bg_pipeline);
            pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            pass.draw(0..3, 0..1);

            if draw_count > 0 {
                pass.set_pipeline(&self.particle_pipeline);
                pass.set_bind_group(0, &self.uniform_bind_group, &[]);
                pass.set_vertex_buffer(0, self.particle_buffer.slice(..));
                pass.draw(0..6, 0..draw_count as u32);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }
}

/// Graceful Canvas2D fallback renderer with cached radial gradient (zero per-frame allocations).
pub struct Canvas2dBackend {
    ctx: CanvasRenderingContext2d,
    width: u32,
    height: u32,
    cached_grad: Option<CanvasGradient>,
    info: RendererInfo,
}

impl Canvas2dBackend {
    pub fn new(
        canvas: HtmlCanvasElement,
        width: u32,
        height: u32,
        webgpu_available: bool,
    ) -> Result<Self, String> {
        let ctx_obj = canvas
            .get_context("2d")
            .map_err(|e| format!("Failed to request Canvas2D context: {e:?}"))?
            .ok_or_else(|| "Canvas2D context unavailable".to_string())?;

        let ctx = ctx_obj
            .dyn_into::<CanvasRenderingContext2d>()
            .map_err(|_| "Invalid CanvasRenderingContext2d instance".to_string())?;

        let w = width.max(1);
        let h = height.max(1);
        let cached_grad = build_origin_gradient(&ctx, w, h);

        Ok(Self {
            ctx,
            width: w,
            height: h,
            cached_grad,
            info: RendererInfo {
                backend_kind: "Canvas2D Fallback",
                adapter_name: "HTML5 2D Context".to_string(),
                webgpu_available,
                is_hardware_webgpu: false,
            },
        })
    }
}

fn build_origin_gradient(
    ctx: &CanvasRenderingContext2d,
    width: u32,
    height: u32,
) -> Option<CanvasGradient> {
    let glow_r = (width.max(height) as f64) * 0.42;
    let grad = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, glow_r).ok()?;
    let _ = grad.add_color_stop(0.0, "rgba(48, 132, 204, 0.16)");
    let _ = grad.add_color_stop(1.0, "rgba(7, 11, 20, 0.0)");
    Some(grad)
}

impl RenderBackend for Canvas2dBackend {
    fn info(&self) -> &RendererInfo {
        &self.info
    }

    fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if w != self.width || h != self.height {
            self.width = w;
            self.height = h;
            self.cached_grad = build_origin_gradient(&self.ctx, w, h);
        }
    }

    fn render(&mut self, frame: &FrameView<'_>) -> Result<(), String> {
        let w = self.width as f64;
        let h = self.height as f64;

        self.ctx.set_global_alpha(1.0);
        self.ctx.set_fill_style_str("#070b14");
        self.ctx.fill_rect(0.0, 0.0, w, h);

        if !frame.reduced_motion {
            if let Some(grad) = &self.cached_grad {
                let px = ((frame.pointer[0] + 1.0) * 0.5) as f64 * w;
                let py = ((1.0 - frame.pointer[1]) * 0.5) as f64 * h;
                self.ctx.save();
                self.ctx.set_global_alpha(if frame.pointer_down { 1.0 } else { 0.72 });
                let _ = self.ctx.translate(px, py);
                self.ctx.set_fill_style_canvas_gradient(grad);
                self.ctx.fill_rect(-px, -py, w, h);
                self.ctx.restore();
            }
        }

        self.ctx.set_fill_style_str("#78c8f8");
        let two_pi = std::f64::consts::TAU;
        let half_h = h * 0.5;
        let half_w = w * 0.5;
        let motion = if frame.reduced_motion { 0.0_f32 } else { 1.0_f32 };

        for p in frame.particles {
            let py_shifted = ((p.pos[1] + frame.scroll_parallax * 0.16 * motion + 1.06)
                .rem_euclid(2.12))
                - 1.06;
            let sx = (p.pos[0] as f64 + 1.0) * half_w;
            let sy = (1.0 - py_shifted as f64) * half_h;
            let pulse = 0.9 + 0.1 * (frame.elapsed_sec * 1.3 * motion + p.phase).sin();
            let radius = (p.radius * pulse) as f64 * half_h;
            let alpha = (p.alpha * (0.82 + 0.18 * (frame.elapsed_sec * 1.05 * motion + p.phase).sin()))
                .clamp(0.0, 1.0) as f64;

            self.ctx.set_global_alpha(alpha);
            self.ctx.begin_path();
            let _ = self.ctx.arc(sx, sy, radius.max(1.0), 0.0, two_pi);
            self.ctx.fill();
        }

        self.ctx.set_global_alpha(1.0);
        Ok(())
    }
}
