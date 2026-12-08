use std::path::Path;

use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};

use crate::error::{EngineError, EngineResult};
use crate::graphics::vertex_array::{VertexArrayId, VertexLayout};
use crate::graphics::vertex_buffer::{BufferUsage, VertexBufferId};
use crate::renderer::Renderer;
use crate::graphics::shader::ShaderId;
use crate::window_handler::WindowHandler;

pub type WindowId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VSync {
    Disabled,
    Enabled,
}

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub vsync: VSync,
    pub clear_color: [f32; 4],
}


impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            title: String::from("Iron Engine"),
            vsync: VSync::Enabled,
            clear_color: [1.0, 1.0, 1.0, 1.0],
        }
    }
}


pub struct Window {
    id: WindowId,
    handler: Option<Box<dyn WindowHandler>>,
    renderer: Renderer,
    events: GlfwReceiver<(f64, WindowEvent)>,
    window: PWindow
}

impl Window {
    pub(crate) fn new<H>(glfw: &mut Glfw, id: WindowId, config: WindowConfig, handler: H) -> EngineResult<Self> where H: WindowHandler + 'static  {
        let (window, events, gl) = Self::init_window(glfw, &config)?;
        let renderer = Renderer::new(id, gl, config.clear_color);
        renderer.init();

        let mut window = Self { id, window, events, renderer, handler: Some(Box::new(handler)) };

        if let Err(error) = window.init() {
            window.shutdown();
            return Err(error);
        }

        Ok(window)
    }


    fn init(&mut self) -> EngineResult<()> {
        self.make_current();

        if let Some(mut handler) = self.handler.take() {
            let result = handler.on_init(self);

            self.handler = Some(handler);

            result
        } else {
            Ok(())
        }
    }
    

    fn init_window(glfw: &mut Glfw, config: &WindowConfig) -> EngineResult<(PWindow, GlfwReceiver<(f64, WindowEvent)>, glow::Context)> {
        let (mut window, events) = glfw.create_window(config.width, config.height, &config.title, glfw::WindowMode::Windowed).ok_or_else(|| EngineError::WindowCreation { title: config.title.clone(), width: config.width, height: config.height })?;
        
        window.make_current();
        window.set_key_polling(true);
        window.set_framebuffer_size_polling(true);

        if window.get_proc_address("glGetString").is_none() {
            return Err(EngineError::OpenGlContextCreation);
        }

        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                window.get_proc_address(name).map_or(std::ptr::null(), |ptr| {
                    ptr as *const std::ffi::c_void
                })
            })
        };

        glfw.set_swap_interval(match config.vsync {
            VSync::Disabled => glfw::SwapInterval::None,
            VSync::Enabled => glfw::SwapInterval::Sync(1)
        });

        Ok((window, events, gl))
    }


    pub(crate) fn process_events(&mut self) {
        for (_, event) in glfw::flush_messages(&self.events) {
            match event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    self.window.set_should_close(true);
                }

                _ => {}
            }
        }
    }


    pub(crate) fn make_current(&mut self) {
        self.window.make_current();
    }


    pub(crate) fn render(&mut self, delta_time: f32) -> EngineResult<()> {
        self.begin_frame();

        if let Some(mut handler) = self.handler.take() {
            let result = handler.on_render(self, delta_time);

            self.handler = Some(handler);

            result
        } else {
            Ok(())
        }
    }


    fn begin_frame(&self) {
        let (width, height) = self.framebuffer_size();

        self.renderer.begin_frame(width, height);
    }


    pub(crate) fn swap_buffers(&mut self) {
        self.window.swap_buffers();
    }


    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.renderer.set_clear_color(r, g, b, a);
    }


    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }


    pub fn renderer_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }


    pub fn id(&self) -> WindowId {
        self.id
    }


    pub fn size(&self) -> (i32, i32) {
        self.window.get_size()
    }


    pub fn framebuffer_size(&self) -> (i32, i32) {
        self.window.get_framebuffer_size()
    }


    pub fn aspect_ratio(&self) -> f32 {
        let (width, height) = self.framebuffer_size();

        if width <= 0 || height <= 0 {
            return 1.0;
        }

        width as f32 / height as f32
    }


    pub fn is_open(&self) -> bool {
        !self.window.should_close()
    }


    pub fn is_renderable(&self) -> bool {
        let (width, height) = self.framebuffer_size();

        self.is_open()
            && !self.window.is_iconified()
            && width > 0
            && height > 0
    }


    pub fn close(&mut self) {
        self.window.set_should_close(true);
    }


    pub(crate) fn shutdown(&mut self) {
        self.make_current();
        
        if let Some(mut handler) = self.handler.take() {
            handler.on_destroy(self);
            drop(handler);
        }
        
        self.renderer.shutdown();
    }


    pub fn create_shader(&mut self, vertex_source: &str, fragment_source: &str) -> EngineResult<ShaderId> {
        self.make_current();

        self.renderer.create_shader(vertex_source, fragment_source)
    }


    pub fn create_shader_from_files(&mut self, vertex_path: impl AsRef<Path>, fragment_path: impl AsRef<Path>) -> EngineResult<ShaderId> {
        self.make_current();

        self.renderer.create_shader_from_files(vertex_path.as_ref(), fragment_path.as_ref())
    }


    pub fn bind_shader(&mut self, id: ShaderId) -> bool {
        self.make_current();
        self.renderer.bind_shader(id)
    }


    pub fn unbind_shader(&mut self) {
        self.make_current();
        self.renderer.unbind_shader();
    }


    pub fn delete_shader(&mut self, id: ShaderId) -> bool {
        self.make_current();
        self.renderer.delete_shader(id)
    }


    pub fn create_vertex_buffer(&mut self, data: &[f32], usage: BufferUsage) -> EngineResult<VertexBufferId> {
        self.make_current();
        self.renderer.create_vertex_buffer(data, usage)
    }


    pub fn delete_vertex_buffer(&mut self, id: VertexBufferId) -> bool {
        self.make_current();
        self.renderer.delete_vertex_buffer(id)
    }


    pub fn create_vertex_array(&mut self, buffer: VertexBufferId, layout: &VertexLayout) -> EngineResult<VertexArrayId> {
        self.make_current();
        self.renderer.create_vertex_array(buffer, layout)
    }


    pub fn delete_vertex_array(&mut self, id: VertexArrayId) -> bool {
        self.make_current();
        self.renderer.delete_vertex_array(id)
    }


    pub fn draw_triangles(&mut self, array: VertexArrayId, shader: ShaderId) -> EngineResult<()> {
        self.make_current();
        self.renderer.draw_triangles(array, shader)
    }
}