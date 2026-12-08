use glow::HasContext;

use crate::error::{EngineError, EngineResult};
use crate::window::WindowId;

use std::fs;
use std::path::Path;


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShaderId {
    pub(crate) owner: WindowId,
    pub(crate) index: u64,
}


pub struct Shader {
    program: glow::NativeProgram
}


impl Shader {
    pub(crate) fn new(gl: &glow::Context, vertex_source: &str, fragment_source: &str) -> EngineResult<Self> {
        unsafe {
            let vertex = Self::compile(&gl, glow::VERTEX_SHADER, "Vertex", vertex_source)?;
            let fragment = match Self::compile(&gl, glow::FRAGMENT_SHADER, "fragment", fragment_source) {
                Ok(shader) => shader,
                Err(error) => {
                    gl.delete_shader(vertex);
                    return Err(error);
                }
            };

            let program = match gl.create_program() {
                Ok(program) => program,
                Err(error) => {
                    gl.delete_shader(vertex);
                    gl.delete_shader(fragment);

                    return Err(EngineError::ShaderCreation(error));
                }
            };

            gl.attach_shader(program, vertex);
            gl.attach_shader(program, fragment);
            gl.link_program(program);

            let success = gl.get_program_link_status(program);
            let log = if !success {
                gl.get_program_info_log(program)
            } else {
                String::new()
            };

            gl.detach_shader(program, vertex);
            gl.detach_shader(program, fragment);

            gl.delete_shader(vertex);
            gl.delete_shader(fragment);

            if !success {
                gl.delete_program(program);

                return Err(EngineError::ShaderLinking(log));
            }

            Ok(Self { program })
        }
    }


    fn compile(gl: &glow::Context, shader_type: u32, stage: &'static str, source: &str) -> EngineResult<glow::NativeShader> {
        unsafe {
            let shader = gl.create_shader(shader_type).map_err(EngineError::ShaderCreation)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);

            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);

                return Err(EngineError::ShaderCompilation { stage, log });
            }

            Ok(shader)
        }
    }


    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.use_program(Some(self.program));
        }
    }


    pub(crate) fn from_files(gl: &glow::Context, vertex_path: &Path, fragment_path: &Path) -> EngineResult<Self> {
        let vertex_source = Self::read_source(vertex_path)?;
        let fragment_source = Self::read_source(fragment_path)?;

        Self::new(gl, &vertex_source, &fragment_source)
    }


    fn read_source(path: &Path) -> EngineResult<String> {
        fs::read_to_string(path).map_err(|source| {
            EngineError::ShaderFileRead { path: path.to_path_buf(), source }
        })
    }


    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
        }
    }
}