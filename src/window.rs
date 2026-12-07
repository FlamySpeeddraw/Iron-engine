use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use glow::HasContext;

use crate::error::{EngineError, EngineResult};

pub type WindowId = u64;
type RenderCallback = Box<dyn FnMut(&mut Window, f32)>;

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
    render_callback: Option<RenderCallback>,
    gl: glow::Context,
    events: GlfwReceiver<(f64, WindowEvent)>,
    clear_color: [f32; 4],
    window: PWindow
}

impl Window {
    pub(crate) fn new<F>(glfw: &mut Glfw, id: WindowId, config: WindowConfig, render: F) -> EngineResult<Window> where F: FnMut(&mut Window, f32) + 'static  {
        let (window, events, gl) = Self::init_window(glfw, &config)?;

        Ok(Self { id, window, events, gl, render_callback: Some(Box::new(render)), clear_color: config.clear_color })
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

        let (width, height) = window.get_framebuffer_size();

        unsafe {
            gl.viewport(0, 0, width, height);
            gl.enable(glow::DEPTH_TEST);
        }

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


    pub(crate) fn render(&mut self, delta_time: f32) {
        self.begin_frame();

        if let Some(mut callback) = self.render_callback.take() {
            callback(self, delta_time);
            self.render_callback = Some(callback);
        }
    }


    fn begin_frame(&self) {
        let [r, g, b, a] = self.clear_color;
        let (width, height) = self.framebuffer_size();

        unsafe {
            self.gl.viewport(0, 0, width, height);
            self.gl.clear_color(r, g, b, a);
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }


    pub(crate) fn swap_buffers(&mut self) {
        self.window.swap_buffers();
    }


    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = [r, g, b, a];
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

    
    pub(crate) fn gl(&self) -> &glow::Context {
        &self.gl
    }


    pub fn close(&mut self) {
        self.window.set_should_close(true);
    }


    pub(crate) fn shutdown(&mut self) {
        self.make_current();
        drop(self.render_callback.take());
    }
}