use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::process::Command;
use glyphon::{Attrs, Buffer, Cache as GlyphCache, Color as GlyphColor, Family, FontSystem, Metrics, Resolution, Shaping, SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer, Viewport};
use wgpu::util::DeviceExt;
use winit::{
    dpi::PhysicalSize,
    event::{ElementState, Event, KeyEvent, MouseButton, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorIcon, Fullscreen, WindowBuilder},
};

const BG: [f32; 4] = [0.063, 0.263, 0.412, 1.0];
const PALE: [f32; 4] = [0.80, 0.98, 0.91, 1.0];
const INK: [f32; 4] = [0.02, 0.08, 0.10, 1.0];
const THISTLE: [f32; 4] = [0.545, 0.482, 0.545, 1.0];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex { position: [f32; 2], color: [f32; 4] }

impl Vertex {
    fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: 8, shader_location: 1, format: wgpu::VertexFormat::Float32x4 },
            ],
        }
    }
}

#[derive(Clone)]
struct AppWindow { x: f32, y: f32, w: f32, h: f32, title: &'static str, color: [f32; 4], minimized: bool }

struct State<'a> {
    surface: wgpu::Surface<'a>, device: wgpu::Device, queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration, pipeline: wgpu::RenderPipeline,
    size: PhysicalSize<u32>, windows: Vec<AppWindow>, focused: usize,
    cursor: (f32, f32), dragging: Option<(usize, f32, f32)>, show_menu: bool, show_app_menu: bool,
    font_system: FontSystem, swash_cache: SwashCache, viewport: Viewport,
    text_atlas: TextAtlas, text_renderer: TextRenderer, text_buffers: Vec<Buffer>,
    text_scale: f32,
    started: Instant,
}

impl<'a> State<'a> {
    async fn new(window: &'a winit::window::Window) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window).unwrap();
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface), force_fallback_adapter: false,
        }).await.unwrap();
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("workspace-demo-device"), required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(), memory_hints: wgpu::MemoryHints::Performance,
        }, None).await.unwrap();
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format, width: size.width,
            height: size.height, present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0], view_formats: vec![], desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("flat-color-shader"), source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[], push_constant_ranges: &[] });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("workspace-2d-pipeline"), layout: Some(&layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: &[Vertex::desc()], compilation_options: wgpu::PipelineCompilationOptions::default() },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: "fs_main", targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })], compilation_options: wgpu::PipelineCompilationOptions::default() }),
            primitive: wgpu::PrimitiveState::default(), depth_stencil: None, multisample: wgpu::MultisampleState::default(), multiview: None, cache: None,
        });
        let mut font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        let glyph_cache = GlyphCache::new(&device);
        let viewport = Viewport::new(&device, &glyph_cache);
        let mut text_atlas = TextAtlas::new(&device, &queue, &glyph_cache, format);
        let text_renderer = TextRenderer::new(&mut text_atlas, &device, wgpu::MultisampleState::default(), None);
        let text_buffers = (0..16).map(|_| Buffer::new(&mut font_system, Metrics::new(16.0, 20.0))).collect();
        let windows = vec![
            AppWindow { x: 70.0, y: 100.0, w: 440.0, h: 300.0, title: "Terminal", color: [0.12, 0.32, 0.45, 1.0], minimized: false },
            AppWindow { x: 550.0, y: 170.0, w: 390.0, h: 260.0, title: "Workspace Notes", color: [0.22, 0.38, 0.32, 1.0], minimized: false },
        ];
        Self { surface, device, queue, config, pipeline, size, windows, focused: 0, cursor: (0.0, 0.0), dragging: None, show_menu: true, show_app_menu: false, font_system, swash_cache, viewport, text_atlas, text_renderer, text_buffers, text_scale: 1.0, started: Instant::now() }
    }

    fn configure_framebuffer(&mut self) { self.surface.configure(&self.device, &self.config); }
    fn resize(&mut self, size: PhysicalSize<u32>) { if size.width > 0 && size.height > 0 { self.size = size; self.config.width = size.width; self.config.height = size.height; self.configure_framebuffer(); } }
    fn hit(&self, x: f32, y: f32) -> Option<usize> { self.windows.iter().enumerate().rev().find(|(_, w)| !w.minimized && x >= w.x && x <= w.x+w.w && y >= w.y && y <= w.y+w.h).map(|(i, _)| i) }
    fn launch_app(&mut self, row: usize) { let command = match row { 0 => "x-terminal-emulator", 1 => "xterm", 2 => "xmessage", _ => return }; let _ = Command::new(command).spawn(); self.show_app_menu = false; }
    fn rect(&self, out: &mut Vec<Vertex>, x: f32, y: f32, w: f32, h: f32, color: [f32;4]) {
        let sx = self.size.width.max(1) as f32; let sy = self.size.height.max(1) as f32;
        let (x1, y1) = (x / sx * 2.0 - 1.0, 1.0 - y / sy * 2.0);
        let (x2, y2) = ((x+w) / sx * 2.0 - 1.0, 1.0 - (y+h) / sy * 2.0);
        out.extend_from_slice(&[Vertex{position:[x1,y1],color},Vertex{position:[x2,y1],color},Vertex{position:[x2,y2],color},Vertex{position:[x1,y1],color},Vertex{position:[x2,y2],color},Vertex{position:[x1,y2],color}]);
    }
    fn draw(&self) -> Vec<Vertex> {
        let mut v = Vec::new(); let width = self.size.width as f32; let height = self.size.height as f32;
        let t = self.started.elapsed().as_secs_f32();
        for i in 0..180 { let depth = 0.25 + ((i * 37 % 100) as f32 / 100.0) * 0.75; let speed = 5.0 + depth * 24.0; let base_x = (i * 97 % self.size.width.max(1) as usize) as f32; let base_y = (i * 53 + 19) % self.size.height.max(1) as usize; let x = (base_x + t * speed) % width; let y = (base_y as f32 + (t * (1.0 + depth) + i as f32).sin() * 5.0) % (height - 74.0).max(1.0); let size = 0.8 + depth * 2.0; let brightness = 0.25 + depth * 0.55; self.rect(&mut v,x,y,size,size,[brightness * 0.72,brightness,brightness,0.5 + depth * 0.5]); }
        self.rect(&mut v, 0.0, height-74.0, width, 74.0, [0.03,0.12,0.17,0.94]);
        for i in 0..5 { let x=22.0+i as f32*66.0; self.rect(&mut v,x,height-62.0,48.0,48.0, if i==0 {PALE} else {THISTLE}); self.rect(&mut v,x+9.0,height-53.0,30.0,30.0, if i==0 {BG} else {INK}); self.rect(&mut v,x+15.0,height-47.0,18.0,18.0,if i==0 {PALE} else {[0.20,0.45,0.55,1.0]}); }
        self.rect(&mut v, 14.0, 10.0, 190.0, 32.0, [0.03,0.12,0.17,0.94]);
        if self.show_app_menu { self.rect(&mut v, 14.0, 46.0, 250.0, 142.0, [0.03,0.12,0.17,0.98]); for row in 0..4 { self.rect(&mut v, 24.0, 54.0 + row as f32 * 32.0, 230.0, 28.0, if row == 0 { PALE } else { [0.05,0.20,0.28,1.0] }); } }
        for (i,w) in self.windows.iter().enumerate() {
            if w.minimized { continue; }
            self.rect(&mut v,w.x-3.0,w.y-3.0,w.w+6.0,w.h+6.0,if i==self.focused {PALE} else {THISTLE});
            self.rect(&mut v,w.x,w.y,w.w,w.h,w.color); self.rect(&mut v,w.x,w.y,w.w,28.0,if i==self.focused {PALE} else {BG});
            self.rect(&mut v,w.x+w.w-23.0,w.y+7.0,12.0,12.0,if i==self.focused {BG} else {PALE});
            self.rect(&mut v,w.x+w.w-43.0,w.y+7.0,12.0,12.0,if i==self.focused {BG} else {PALE});
            if i==self.focused && self.show_menu { self.rect(&mut v,w.x,w.y+28.0,w.w,24.0,BG); }
            let content_y = if i==self.focused && self.show_menu { 76.0 } else { 55.0 };
            self.rect(&mut v,w.x+16.0,w.y+content_y,w.w-32.0,2.0,[0.65,0.88,0.82,0.5]);
            self.rect(&mut v,w.x+16.0,w.y+content_y+20.0,w.w*0.58,2.0,[0.65,0.88,0.82,0.35]);
        }
        v
    }
    fn prepare_text(&mut self) {
        let width = self.size.width as f32;
        let height = self.size.height as f32;
        let mut items: Vec<(String, f32, f32, GlyphColor)> = vec![("Workspace".into(), 26.0, 16.0, GlyphColor::rgb(204, 250, 233))];
        if self.show_app_menu { for (row, label) in ["Terminal", "XTerm test", "Message", "Quit"].iter().enumerate() { items.push(((*label).into(), 34.0, 58.0 + row as f32 * 32.0, GlyphColor::rgb(255, 255, 255))); } }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() % 86_400;
        items.push((format!("{:02}:{:02}", now / 3_600, (now / 60) % 60), width - 82.0, height - 53.0, GlyphColor::rgb(204, 250, 233)));
        for (i, w) in self.windows.iter().enumerate() {
            if w.minimized { continue; }
            let active = i == self.focused;
            let title_color = if active { GlyphColor::rgb(16, 67, 105) } else { GlyphColor::rgb(240, 248, 245) };
            items.push((w.title.to_string(), w.x + 10.0, w.y + 4.0, title_color));
            if active && self.show_menu { items.push(("File   Edit   View".into(), w.x + 12.0, w.y + 30.0, GlyphColor::rgb(255, 255, 255))); }
            let content_y = if active && self.show_menu { 76.0 } else { 55.0 };
            items.push(((if i == 0 { "READY" } else { "NOTES" }).into(), w.x + 16.0, w.y + content_y + 28.0, GlyphColor::rgb(225, 242, 236)));
        }
        for (i, (value, x, y, color)) in items.iter().enumerate() {
            let buffer = &mut self.text_buffers[i];
            buffer.set_metrics(&mut self.font_system, Metrics::new(16.0 * self.text_scale, 20.0 * self.text_scale));
            buffer.set_size(&mut self.font_system, Some(width), Some(height));
            buffer.set_text(&mut self.font_system, value, Attrs::new().family(Family::Monospace), Shaping::Advanced);
            buffer.shape_until_scroll(&mut self.font_system, false);
            let _ = (x, y, color);
        }
        self.viewport.update(&self.queue, Resolution { width: self.config.width, height: self.config.height });
        let areas = items.iter().enumerate().map(|(i, (_, x, y, color))| TextArea {
            buffer: &self.text_buffers[i], left: *x, top: *y, scale: self.text_scale,
            bounds: TextBounds { left: 0, top: 0, right: self.size.width as i32, bottom: self.size.height as i32 },
            default_color: *color, custom_glyphs: &[],
        });
        let _ = self.text_renderer.prepare(&self.device, &self.queue, &mut self.font_system, &mut self.text_atlas, &self.viewport, areas, &mut self.swash_cache);
    }
    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        self.prepare_text();
        let output=self.surface.get_current_texture()?; let view=output.texture.create_view(&wgpu::TextureViewDescriptor::default()); let vertices=self.draw();
        let buf=self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label:Some("scene"), contents:bytemuck::cast_slice(&vertices), usage:wgpu::BufferUsages::VERTEX });
        let mut encoder=self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{label:Some("render")});
        { let mut pass=encoder.begin_render_pass(&wgpu::RenderPassDescriptor{label:Some("desktop"),color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:&view,resolve_target:None,ops:wgpu::Operations{load:wgpu::LoadOp::Clear(wgpu::Color{r:BG[0] as f64,g:BG[1] as f64,b:BG[2] as f64,a:1.0}),store:wgpu::StoreOp::Store}})],depth_stencil_attachment:None, occlusion_query_set:None, timestamp_writes:None}); pass.set_pipeline(&self.pipeline); pass.set_vertex_buffer(0,buf.slice(..)); pass.draw(0..vertices.len() as u32,0..1); let _ = self.text_renderer.render(&self.text_atlas, &self.viewport, &mut pass); }
        self.queue.submit(Some(encoder.finish())); output.present(); Ok(())
    }
}

fn main() {
    let event_loop=EventLoop::new().unwrap(); let window: &'static _=Box::leak(Box::new(WindowBuilder::new().with_title("Workspace — BeOS / MWM prototype").with_inner_size(PhysicalSize::new(1100,760)).with_fullscreen(Some(Fullscreen::Borderless(None))).build(&event_loop).unwrap()));
    let mut state=pollster::block_on(State::new(&window)); let mut last=Instant::now();
    let mut fullscreen = true;
    event_loop.run(move |event, elwt| { elwt.set_control_flow(ControlFlow::Poll); match event {
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::CloseRequested => elwt.exit(), WindowEvent::Resized(s)=>state.resize(s),
            WindowEvent::CursorMoved { position, .. } => { state.cursor=(position.x as f32,position.y as f32); if let Some((i,dx,dy))=state.dragging { state.windows[i].x=state.cursor.0-dx; state.windows[i].y=state.cursor.1-dy; window.set_cursor_icon(CursorIcon::Grabbing); } else if state.hit(state.cursor.0,state.cursor.1).is_some() { window.set_cursor_icon(CursorIcon::Grab); } else { window.set_cursor_icon(CursorIcon::Default); } },
            WindowEvent::MouseInput { state:ElementState::Pressed, button:MouseButton::Left, .. } => {
                let (x, y) = state.cursor;
                if x >= 14.0 && x <= 204.0 && y >= 10.0 && y <= 42.0 { state.show_app_menu = !state.show_app_menu; state.dragging = None; }
                else if state.show_app_menu && x >= 14.0 && x <= 264.0 && y >= 46.0 && y < 188.0 { let row = ((y - 54.0) / 32.0) as usize; if row < 3 { state.launch_app(row); } else { elwt.exit(); } }
                else if y >= state.size.height as f32 - 74.0 && x >= 88.0 { let slot = ((x - 88.0) / 66.0) as usize; if slot < state.windows.len() { state.windows[slot].minimized = false; state.focused = slot; } }
                else if let Some(i) = state.hit(x, y) {
                    let (close, minimize) = { let w = &state.windows[i]; (x >= w.x + w.w - 26.0, x >= w.x + w.w - 46.0 && x < w.x + w.w - 26.0 && y < w.y + 28.0) };
                    if close { if state.windows.len() > 1 { state.windows.remove(i); state.focused = state.focused.min(state.windows.len() - 1); } else { state.windows[i].minimized = true; } }
                    else if minimize { state.windows[i].minimized = true; }
                    else { state.focused=i; let w=&state.windows[i]; state.dragging=Some((i,x-w.x,y-w.y)); }
                }
            },
            WindowEvent::MouseInput { state:ElementState::Released, button:MouseButton::Left, .. } => state.dragging=None,
            WindowEvent::KeyboardInput { event:KeyEvent { physical_key:PhysicalKey::Code(code), state:ElementState::Pressed, repeat:false, .. }, .. } => match code { KeyCode::Tab=>{ if !state.windows.is_empty() { state.focused=(state.focused+1)%state.windows.len(); } }, KeyCode::KeyM=>state.show_menu=!state.show_menu, KeyCode::F1=>state.show_app_menu=!state.show_app_menu, KeyCode::Equal|KeyCode::NumpadAdd=>state.text_scale=(state.text_scale+0.1).min(2.0), KeyCode::Minus|KeyCode::NumpadSubtract=>state.text_scale=(state.text_scale-0.1).max(0.8), KeyCode::F11=>{ fullscreen=!fullscreen; window.set_fullscreen(if fullscreen { Some(Fullscreen::Borderless(None)) } else { None }); }, KeyCode::Escape=>{ state.dragging=None; state.show_app_menu=false; }, _=>{} },
            WindowEvent::RedrawRequested => { match state.render() { Ok(()) => {}, Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => state.resize(state.size), Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(), Err(wgpu::SurfaceError::Timeout) => {} } }, _=>{}
        }, Event::AboutToWait => { if last.elapsed()>Duration::from_millis(15) { window.request_redraw(); last=Instant::now(); } }, _=>{}
    }}).unwrap();
}
