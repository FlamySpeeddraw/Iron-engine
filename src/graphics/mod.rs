mod debug;
mod renderer;
mod resource;
mod shader;
mod vertex_buffer;
mod vertex_array;
mod render_context;

pub(crate) use renderer::Renderer;

pub use resource::ResourceId;

pub use render_context::RenderContext;

pub use shader::{
    ShaderId,
    ShaderResource,
};

pub use vertex_buffer::{
    VertexBufferId,
    VertexBufferResource,
    BufferUsage,
};

pub use vertex_array::{
    VertexArrayId,
    VertexArrayResource,
    VertexAttribute,
    VertexLayout,
};