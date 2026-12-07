use glow::HasContext;

use crate::{error::{EngineError, EngineResult}, graphics::vertex_buffer::{VertexBuffer, VertexBufferId}, window::WindowId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VertexArrayId {
    pub(crate) owner: WindowId,
    pub(crate) index: u64,
}


#[derive(Debug, Clone, Copy)]
pub struct VertexAttribute {
    pub location: u32,
    pub components: i32,
    pub offset: i32,
}


#[derive(Debug, Clone)]
pub struct VertexLayout {
    pub stride: i32,
    pub attributes: Vec<VertexAttribute>,
}


impl VertexLayout {
    pub fn new(stride: i32, attributes: Vec<VertexAttribute>) -> Self {
        Self { stride, attributes }
    }


    pub(crate) fn is_valid(&self) -> bool {
        if self.stride <= 0 || self.stride % 4 != 0 || self.attributes.is_empty() {
            return false;
        }

        for (index, attribute) in self.attributes.iter().enumerate() {
            if !(1..=4).contains(&attribute.components) || attribute.offset < 0 || attribute.offset % 4 != 0 {
                return false;
            }

            let end = attribute.offset.checked_add(attribute.components * 4);

            match end {
                Some(end) if end <= self.stride => {}
                _ => return false
            }

            if self.attributes[..index].iter().any(|other| {
                other.location == attribute.location
            }) {
                return false;
            }
        }

        true
    }
}


pub(crate) struct VertexArray {
    array: glow::NativeVertexArray,
    vertex_buffer: VertexBufferId,
    vertex_count: i32,
}


impl VertexArray {
    pub(crate) fn new(gl: &glow::Context, buffer_id: VertexBufferId, buffer: &VertexBuffer, layout: &VertexLayout) -> EngineResult<Self> {
        if !layout.is_valid() {
            return Err(EngineError::InvalidVertexLayout);
        }

        let stride = layout.stride as usize;

        if buffer.size() % stride != 0 {
            return Err(EngineError::InvalidVertexLayout);
        }

        let vertex_count = buffer.size() / stride;

        if vertex_count > i32::MAX as usize {
            return Err(EngineError::InvalidVertexBuffer);
        }

        unsafe {
            let max_attributes = gl.get_parameter_i32(glow::MAX_VERTEX_ATTRIBS) as u32;

            if layout.attributes.iter().any(|attribute| {
                attribute.location >= max_attributes
            }) {
                return Err(EngineError::InvalidVertexLayout);
            }

            let array = gl.create_vertex_array().map_err(EngineError::VertexArrayCreation)?;

            gl.bind_vertex_array(Some(array));
            buffer.bind(gl);

            for attribute in &layout.attributes {
                gl.enable_vertex_attrib_array(attribute.location);
                gl.vertex_attrib_pointer_f32(attribute.location, attribute.components, glow::FLOAT, false, layout.stride, attribute.offset);
            }

            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);

            Ok(Self { array, vertex_buffer: buffer_id, vertex_count: vertex_count as i32 })
        }
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_vertex_array(Some(self.array));
        }
    }

    pub(crate) fn vertex_count(&self) -> i32 {
        self.vertex_count
    }

    pub(crate) fn vertex_buffer(&self) -> VertexBufferId {
        self.vertex_buffer
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.array);
        }
    }
}