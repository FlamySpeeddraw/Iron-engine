use glow::HasContext;

pub struct Renderer {
    gl: glow::Context,
    clear_color: [f32; 4]
}


impl Renderer {
    pub(crate) fn new(gl: glow::Context, clear_color: [f32; 4]) -> Self {
        Self { gl, clear_color }
    }


    pub(crate) fn init(&self) {
        unsafe {
            self.gl.enable(glow::DEPTH_TEST);
        }
    }


    pub(crate) fn gl(&self) -> &glow::Context {
        &self.gl
    }


    pub(crate) fn set_viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            self.gl.viewport(x, y, width, height);
        }
    }


    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = [r, g, b, a];
    }


    pub fn clear_color(&self) -> [f32; 4] {
        self.clear_color
    }


    pub(crate) fn clear(&self) {
        let [r, g, b, a] = self.clear_color;

        unsafe {
            self.gl.clear_color(r, g, b, a);
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }


    pub(crate) fn begin_frame(&self, width: i32, height: i32) {
        self.set_viewport(0, 0, width, height);
        self.clear();
    }
}