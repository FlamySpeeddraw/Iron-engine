use std::{collections::HashMap, path::Path};

use glow::HasContext;

use crate::{error::{EngineError, EngineResult}, graphics::{vertex_array::{VertexArray, VertexArrayId, VertexLayout}, vertex_buffer::{BufferUsage, VertexBuffer, VertexBufferId}}, window::WindowId};

use super::shader::{Shader, ShaderId};

pub struct Renderer {
    owner: WindowId,
    gl: glow::Context,
    clear_color: [f32; 4],
    shaders: HashMap<ShaderId, Shader>,
    next_shader_id: u64,
    vertex_buffers: HashMap<VertexBufferId, VertexBuffer>,
    next_vertex_buffer_id: u64,
    vertex_arrays: HashMap<VertexArrayId, VertexArray>,
    next_vertex_array_id: u64
}


impl Renderer {
    pub(crate) fn new(owner: WindowId, gl: glow::Context, clear_color: [f32; 4]) -> Self {
        Self { owner, gl, clear_color, shaders: HashMap::new(), next_shader_id: 0, vertex_buffers: HashMap::new(), next_vertex_buffer_id: 0, vertex_arrays: HashMap::new(), next_vertex_array_id: 0 }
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


    pub(crate) fn create_shader(&mut self, vertex_source: &str, fragment_source: &str) -> EngineResult<ShaderId> {
        let shader = Shader::new(&self.gl, vertex_source, fragment_source)?;

        Ok(self.register_shader(shader))
    }


    pub(crate) fn create_shader_from_files(&mut self, vertex_path: &Path, fragment_path: &Path) -> EngineResult<ShaderId> {
        let shader = Shader::from_files(&self.gl, vertex_path, fragment_path)?;

        Ok(self.register_shader(shader))
    }


    fn register_shader(&mut self, shader: Shader) -> ShaderId {
        let id = ShaderId { owner: self.owner, index: self.next_shader_id };

        self.next_shader_id += 1;
        self.shaders.insert(id, shader);

        id
    }


    pub(crate) fn bind_shader(&self, id: ShaderId) -> bool {
        if let Some(shader) = self.shaders.get(&id) {
            shader.bind(&self.gl);
            true
        } else {
            false
        }
    }


    pub(crate) fn unbind_shader(&self) {
        unsafe {
            self.gl.use_program(None);
        }
    }


    pub(crate) fn delete_shader(&mut self, id: ShaderId) -> bool {
        if let Some(shader) = self.shaders.remove(&id) {
            shader.destroy(&self.gl);
            true
        } else {
            false
        }
    }


    pub(crate) fn create_vertex_buffer(&mut self, data: &[f32], usage: BufferUsage) -> EngineResult<VertexBufferId> {
        let buffer = VertexBuffer::new(&self.gl, data, usage)?;
        let id = VertexBufferId { owner: self.owner, index: self.next_vertex_buffer_id };
        
        self.next_vertex_buffer_id += 1;
        self.vertex_buffers.insert(id, buffer);

        Ok(id)
    }


    pub(crate) fn delete_vertex_buffer(&mut self, id: VertexBufferId) -> bool {
        if self.vertex_arrays.values().any(|array| {
            array.vertex_buffer() == id
        }) {
            return false;
        }

        if let Some(buffer) = self.vertex_buffers.remove(&id) {
            buffer.destroy(&self.gl);
            true
        } else {
            false
        }
    }


    pub(crate) fn create_vertex_array(&mut self, buffer_id: VertexBufferId, layout: &VertexLayout) -> EngineResult<VertexArrayId> {
        let buffer = self.vertex_buffers.get(&buffer_id).ok_or(EngineError::InvalidGraphicsResource)?;
        let array = VertexArray::new(&self.gl, buffer_id, buffer, layout)?;
        let id = VertexArrayId { owner: self.owner, index: self.next_vertex_array_id };

        self.next_vertex_array_id += 1;
        self.vertex_arrays.insert(id, array);

        Ok(id)
    }


    pub(crate) fn delete_vertex_array(&mut self, id: VertexArrayId) -> bool {
        if let Some(array) = self.vertex_arrays.remove(&id) {
            array.destroy(&self.gl);
            true
        } else {
            false
        }
    }


    pub(crate) fn shutdown(&mut self) {
        self.unbind_shader();

        unsafe {
            self.gl.bind_vertex_array(None);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }

        for (_, array) in self.vertex_arrays.drain() {
            array.destroy(&self.gl);
        }

        for (_, buffer) in self.vertex_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for (_, shader) in self.shaders.drain() {
            shader.destroy(&self.gl);
        }
    }


    pub(crate) fn draw_triangles(&self, array_id: VertexArrayId, shader_id: ShaderId) -> EngineResult<()> {
        let array = self.vertex_arrays.get(&array_id).ok_or(EngineError::InvalidGraphicsResource)?;
        let shader = self.shaders.get(&shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        shader.bind(&self.gl);
        array.bind(&self.gl);

        unsafe {
            self.gl.draw_arrays(glow::TRIANGLES, 0, array.vertex_count());
            self.gl.bind_vertex_array(None);
        }

        Ok(())
    }
}