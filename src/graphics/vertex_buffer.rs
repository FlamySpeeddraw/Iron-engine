use glow::HasContext;

use crate::{error::{EngineError, EngineResult}, window::WindowId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VertexBufferId {
    pub(crate) owner: WindowId,
    pub(crate) index: u64
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferUsage {
    Static,
    Dynamic,
    Stream
}


impl BufferUsage {
    pub(crate) fn to_gl(self) -> u32 {
        match self {
            Self::Static => glow::STATIC_DRAW,
            Self::Dynamic => glow::DYNAMIC_DRAW,
            Self::Stream => glow::STREAM_DRAW
        }
    }
}


pub(crate) struct VertexBuffer {
    buffer: glow::NativeBuffer,
    size: usize
}


impl VertexBuffer {
    pub(crate) fn new(gl: &glow::Context, data: &[f32], usage: BufferUsage) -> EngineResult<Self> {
        if data.is_empty() {
            return Err(EngineError::InvalidVertexBuffer);
        }

        let size = std::mem::size_of_val(data);

        if size > i32::MAX as usize {
            return Err(EngineError::InvalidVertexBuffer);
        }

        unsafe {
            let buffer = gl.create_buffer().map_err(EngineError::BufferCreation)?;
            let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, size);

            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, usage.to_gl());
            gl.bind_buffer(glow::ARRAY_BUFFER, None);

            Ok(Self { buffer, size })
        }
    }


    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
        }
    }


    pub(crate) fn size(&self) -> usize {
        self.size
    }


    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_buffer(self.buffer);
        }
    }
}