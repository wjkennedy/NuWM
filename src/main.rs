use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wgpu::util::DeviceExt;
use winit::{
    dpi::PhysicalSize,
    event::{ElementState, Event, KeyEvent, MouseButton, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};

const BG: [f32; 4] = [0.063, 0.263, 0.412, 1.0];
const PALE: [f32; 4] = [0.80, 0.98, 0.91, 1.0];
const WHITE: [f32; 4] = [0.97, 0.99, 0.98, 1.0];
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
struct AppWindow { x: f32, y: f32, w: f32, h: f32, title: &'static str, color: [f32; 4] }

struct State<'a> {
    surface: wgpu::Surface<'a>, device: wgpu::Device, queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration, pipeline: wgpu::RenderPipeline,
    size: PhysicalSize<u32>, windows: Vec<AppWindow>, focused: usize,
    cursor: (f32, f32), dragging: Option<(usize, f32, f32)>, show_menu: bool,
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
            required_limits: wgpu::Limits::default(),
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
            vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: &[Vertex::desc()] },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: "fs_main", targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: wgpu::PrimitiveState::default(), depth_stencil: None, multisample: wgpu::MultisampleState::default(), multiview: None,
        });
        let windows = vec![
            AppWindow { x: 70.0, y: 100.0, w: 440.0, h: 300.0, title: "Terminal", color: [0.12, 0.32, 0.45, 1.0] },
            AppWindow { x: 550.0, y: 170.0, w: 390.0, h: 260.0, title: "Workspace Notes", color: [0.22, 0.38, 0.32, 1.0] },
        ];
        Self { surface, device, queue, config, pipeline, size, windows, focused: 0, cursor: (0.0, 0.0), dragging: None, show_menu: true }
    }

    fn resize(&mut self, size: PhysicalSize<u32>) { if size.width > 0 && size.height > 0 { self.size = size; self.config.width = size.width; self.config.height = size.height; self.surface.configure(&self.device, &self.config); } }
    fn hit(&self, x: f32, y: f32) -> Option<usize> { self.windows.iter().enumerate().rev().find(|(_, w)| x >= w.x && x <= w.x+w.w && y >= w.y && y <= w.y+w.h).map(|(i, _)| i) }
    fn rect(&self, out: &mut Vec<Vertex>, x: f32, y: f32, w: f32, h: f32, color: [f32;4]) {
        let sx = self.size.width.max(1) as f32; let sy = self.size.height.max(1) as f32;
        let (x1, y1) = (x / sx * 2.0 - 1.0, 1.0 - y / sy * 2.0);
        let (x2, y2) = ((x+w) / sx * 2.0 - 1.0, 1.0 - (y+h) / sy * 2.0);
        out.extend_from_slice(&[Vertex{position:[x1,y1],color},Vertex{position:[x2,y1],color},Vertex{position:[x2,y2],color},Vertex{position:[x1,y1],color},Vertex{position:[x2,y2],color},Vertex{position:[x1,y2],color}]);
    }
    fn glyph(c: char) -> [&'static str; 5] {
        match c.to_ascii_uppercase() {
            'A'=>["01110","10001","11111","10001","10001"], 'B'=>["11110","10001","11110","10001","11110"],
            'C'=>["01111","10000","10000","10000","01111"], 'D'=>["11110","10001","10001","10001","11110"],
            'E'=>["11111","10000","11110","10000","11111"], 'F'=>["11111","10000","11110","10000","10000"],
            'G'=>["01111","10000","10111","10001","01111"], 'H'=>["10001","10001","11111","10001","10001"],
            'I'=>["11111","00100","00100","00100","11111"], 'L'=>["10000","10000","10000","10000","11111"],
            'M'=>["10001","11011","10101","10001","10001"], 'N'=>["10001","11001","10101","10011","10001"],
            'O'=>["01110","10001","10001","10001","01110"], 'P'=>["11110","10001","11110","10000","10000"],
            'R'=>["11110","10001","11110","10100","10010"], 'S'=>["01111","10000","01110","00001","11110"],
            'T'=>["11111","00100","00100","00100","00100"], 'U'=>["10001","10001","10001","10001","01110"],
            'V'=>["10001","10001","10001","01010","00100"], 'W'=>["10001","10001","10101","11011","10001"],
            'Y'=>["10001","01010","00100","00100","00100"],
            '0'=>["01110","10011","10101","11001","01110"], '1'=>["00100","01100","00100","00100","01110"],
            '2'=>["01110","10001","00010","00100","11111"], '3'=>["11110","00001","00110","00001","11110"],
            '4'=>["10010","10010","11111","00010","00010"], '5'=>["11111","10000","11110","00001","11110"],
            '6'=>["01110","10000","11110","10001","01110"], '7'=>["11111","00001","00010","00100","00100"],
            '8'=>["01110","10001","01110","10001","01110"], '9'=>["01110","10001","01111","00001","01110"],
            ':'=>["00000","00100","00000","00100","00000"], '-'=>["00000","00000","11111","00000","00000"],
            _=>["00000","00000","00000","00000","00000"],
        }
    }
    fn text(&self, out: &mut Vec<Vertex>, x: f32, y: f32, value: &str, scale: f32, color: [f32;4]) {
        for (ci, ch) in value.chars().enumerate() { for (row, pattern) in Self::glyph(ch).iter().enumerate() { for (col, bit) in pattern.chars().enumerate() { if bit == '1' { self.rect(out, x + ci as f32 * scale * 6.0 + col as f32 * scale, y + row as f32 * scale, scale, scale, color); } } } }
    }
    fn draw(&self) -> Vec<Vertex> {
        let mut v = Vec::new(); let width = self.size.width as f32; let height = self.size.height as f32;
        for i in 0..150 { let x = ((i * 97) % self.size.width.max(1) as usize) as f32; let y = ((i * 53 + 19) % self.size.height.max(1) as usize) as f32; let b = if i%7==0 { PALE } else { [0.35,0.65,0.75,0.8] }; self.rect(&mut v,x,y,if i%7==0 {2.0}else{1.0},if i%7==0 {2.0}else{1.0},b); }
        self.rect(&mut v, 0.0, height-74.0, width, 74.0, [0.03,0.12,0.17,0.94]);
        for i in 0..5 { let x=22.0+i as f32*66.0; self.rect(&mut v,x,height-62.0,48.0,48.0, if i==0 {PALE} else {THISTLE}); self.rect(&mut v,x+9.0,height-53.0,30.0,30.0, if i==0 {BG} else {INK}); self.rect(&mut v,x+15.0,height-47.0,18.0,18.0,if i==0 {PALE} else {[0.20,0.45,0.55,1.0]}); }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() % 86_400;
        let clock = format!("{:02}:{:02}", now / 3_600, (now / 60) % 60);
        self.text(&mut v, width-78.0, height-49.0, &clock, 3.0, PALE);
        for (i,w) in self.windows.iter().enumerate() {
            self.rect(&mut v,w.x-3.0,w.y-3.0,w.w+6.0,w.h+6.0,if i==self.focused {PALE} else {THISTLE});
            self.rect(&mut v,w.x,w.y,w.w,w.h,w.color); self.rect(&mut v,w.x,w.y,w.w,28.0,if i==self.focused {PALE} else {BG});
            self.text(&mut v,w.x+10.0,w.y+7.0,w.title,2.0,if i==self.focused {BG} else {WHITE});
            self.rect(&mut v,w.x+w.w-23.0,w.y+7.0,12.0,12.0,if i==self.focused {BG} else {PALE});
            if i==self.focused && self.show_menu { self.rect(&mut v,w.x,w.y+28.0,w.w,24.0,BG); self.text(&mut v,w.x+12.0,w.y+34.0,"FILE",2.0,WHITE); self.text(&mut v,w.x+72.0,w.y+34.0,"EDIT",2.0,WHITE); self.text(&mut v,w.x+132.0,w.y+34.0,"VIEW",2.0,WHITE); }
            let content_y = if i==self.focused && self.show_menu { 76.0 } else { 55.0 };
            self.rect(&mut v,w.x+16.0,w.y+content_y,w.w-32.0,2.0,[0.65,0.88,0.82,0.5]);
            self.rect(&mut v,w.x+16.0,w.y+content_y+20.0,w.w*0.58,2.0,[0.65,0.88,0.82,0.35]);
            self.text(&mut v,w.x+16.0,w.y+content_y+34.0,if i==0 {"READY"} else {"NOTES"},2.0,[0.75,0.92,0.86,0.8]);
        }
        self.text(&mut v,18.0,18.0,"WORKSPACE",2.0,PALE);
        v
    }
    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output=self.surface.get_current_texture()?; let view=output.texture.create_view(&wgpu::TextureViewDescriptor::default()); let vertices=self.draw();
        let buf=self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label:Some("scene"), contents:bytemuck::cast_slice(&vertices), usage:wgpu::BufferUsages::VERTEX });
        let mut encoder=self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{label:Some("render")});
        { let mut pass=encoder.begin_render_pass(&wgpu::RenderPassDescriptor{label:Some("desktop"),color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:&view,resolve_target:None,ops:wgpu::Operations{load:wgpu::LoadOp::Clear(wgpu::Color{r:BG[0] as f64,g:BG[1] as f64,b:BG[2] as f64,a:1.0}),store:wgpu::StoreOp::Store}})],depth_stencil_attachment:None, occlusion_query_set:None, timestamp_writes:None}); pass.set_pipeline(&self.pipeline); pass.set_vertex_buffer(0,buf.slice(..)); pass.draw(0..vertices.len() as u32,0..1); }
        self.queue.submit(Some(encoder.finish())); output.present(); Ok(())
    }
}

fn main() {
    let event_loop=EventLoop::new().unwrap(); let window: &'static _=Box::leak(Box::new(WindowBuilder::new().with_title("Workspace — BeOS / MWM prototype").with_inner_size(PhysicalSize::new(1100,760)).build(&event_loop).unwrap()));
    let mut state=pollster::block_on(State::new(&window)); let mut last=Instant::now();
    event_loop.run(move |event, elwt| { elwt.set_control_flow(ControlFlow::Poll); match event {
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::CloseRequested => elwt.exit(), WindowEvent::Resized(s)=>state.resize(s),
            WindowEvent::CursorMoved { position, .. } => { state.cursor=(position.x as f32,position.y as f32); if let Some((i,dx,dy))=state.dragging { state.windows[i].x=state.cursor.0-dx; state.windows[i].y=state.cursor.1-dy; } },
            WindowEvent::MouseInput { state:ElementState::Pressed, button:MouseButton::Left, .. } => { if let Some(i)=state.hit(state.cursor.0,state.cursor.1) { state.focused=i; let w=&state.windows[i]; state.dragging=Some((i,state.cursor.0-w.x,state.cursor.1-w.y)); } },
            WindowEvent::MouseInput { state:ElementState::Released, button:MouseButton::Left, .. } => state.dragging=None,
            WindowEvent::KeyboardInput { event:KeyEvent { physical_key:PhysicalKey::Code(code), state:ElementState::Pressed, repeat:false, .. }, .. } => match code { KeyCode::Tab=>state.focused=(state.focused+1)%state.windows.len(), KeyCode::KeyM=>state.show_menu=!state.show_menu, KeyCode::Escape=>state.dragging=None, _=>{} },
            WindowEvent::RedrawRequested => { let _=state.render(); }, _=>{}
        }, Event::AboutToWait => { if last.elapsed()>Duration::from_millis(15) { window.request_redraw(); last=Instant::now(); } }, _=>{}
    }}).unwrap();
}
