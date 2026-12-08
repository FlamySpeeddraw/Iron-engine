use glfw::Glfw;

use crate::{error::EngineResult, window::{Window, WindowConfig, WindowId}, window_handler::WindowHandler};

pub struct Engine {
    windows: Vec<Window>,
    glfw: Glfw,
    next_window_id: WindowId,
    delta_time: f32
}

impl Engine {
    pub fn new() -> EngineResult<Self> {
        let mut glfw = glfw::init(|error, description| {
            eprintln!("[GLFW] {:?}: {}", error, description);
        })?;

        glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
        glfw.window_hint(glfw::WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Core));

        Ok(Self { glfw, windows: Vec::new(), next_window_id: 0, delta_time: 0.0 })
    }


    pub fn create_window<H>(&mut self, config: WindowConfig, handler: H) -> EngineResult<WindowId> where H: WindowHandler + 'static {
        let id = self.next_window_id;

        let window = Window::new(&mut self.glfw, id, config, handler)?;
        
        self.next_window_id += 1;
        self.windows.push(window);

        Ok(id)
    }

    
    pub fn delta_time(&self) -> f32 {
        self.delta_time
    }


    pub fn run<F>(&mut self, mut update: F) -> EngineResult<()> where F: FnMut(f32) {
        let mut last_time = self.glfw.get_time();

        while !self.windows.is_empty() {
            let current_time = self.glfw.get_time();

            self.delta_time = (current_time - last_time) as f32;
            last_time = current_time;

            self.glfw.poll_events();

            for window in &mut self.windows {
                window.process_events();
            }

            update(self.delta_time);

            for window in &mut self.windows {
                if !window.is_renderable() {
                    continue;
                }

                window.make_current();
                window.render(self.delta_time)?;

                if window.is_open() {
                    window.swap_buffers();
                }
            }

            self.windows.retain_mut(|window|{
                if window.is_open() {
                    true
                } else {
                    window.shutdown();
                    false
                }
            });

            if !self.windows.is_empty() && self.windows.iter().all(|window| !window.is_renderable()) {
                self.glfw.wait_events_timeout(0.05);
            }
        }

        Ok(())
    }
}


impl Drop for Engine {
    fn drop(&mut self) {
        for window in &mut self.windows {
            window.shutdown();
        }

        self.windows.clear();
    }
}