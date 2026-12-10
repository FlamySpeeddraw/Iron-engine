use glow::HasContext;

use crate::graphics::shader_reflection::UniformType;


#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UniformValue {
    Bool(bool),
    Int(i32),
    UInt(u32),
    Float(f32),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Mat2([f32; 4]),
    Mat3([f32; 9]),
    Mat4([f32; 16])
}


impl UniformValue {
    pub(crate) fn upload(&self, gl: &glow::Context, location: &glow::NativeUniformLocation) {
        let location = Some(location);

        unsafe {
            match self {
                Self::Bool(value) => {
                    gl.uniform_1_i32(location, i32::from(*value));
                }
                
                Self::Int(value) => {
                    gl.uniform_1_i32(location, *value);
                },
                
                Self::UInt(value) => {
                    gl.uniform_1_u32(location, *value);
                },
                
                Self::Float(value) => {
                    gl.uniform_1_f32(location, *value);
                },
                
                Self::Vec2(value) => {
                    gl.uniform_2_f32(location, value[0], value[1]);
                },
                
                Self::Vec3(value) => {
                    gl.uniform_3_f32(location, value[0], value[1], value[2]);
                },
                
                Self::Vec4(value) => {
                    gl.uniform_4_f32(location, value[0], value[1], value[2], value[3]);
                },
                
                Self::Mat2(value) => {
                    gl.uniform_matrix_2_f32_slice(location, false, value);
                },
                
                Self::Mat3(value) => {
                    gl.uniform_matrix_3_f32_slice(location, false, value);
                },
                
                Self::Mat4(value) => {
                    gl.uniform_matrix_4_f32_slice(location, false, value);
                },
            }
        }
    }


    pub fn uniform_type(&self) -> UniformType {
        match self {
            Self::Bool(_) => UniformType::Bool,

            Self::Int(_) => UniformType::Int,
            Self::UInt(_) => UniformType::UInt,
            Self::Float(_) => UniformType::Float,

            Self::Vec2(_) => UniformType::Vec2,
            Self::Vec3(_) => UniformType::Vec3,
            Self::Vec4(_) => UniformType::Vec4,

            Self::Mat2(_) => UniformType::Mat2,
            Self::Mat3(_) => UniformType::Mat3,
            Self::Mat4(_) => UniformType::Mat4
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn scalar_uniform_type() {
        assert_eq!(UniformValue::Float(1.0).uniform_type(), UniformType::Float);
    }


    #[test]
    fn vector_uniform_type() {
        assert_eq!(UniformValue::Vec3([1.0, 2.0, 3.0]).uniform_type(), UniformType::Vec3);
    }


    #[test]
    fn matrix_uniform_type() {
        assert_eq!(UniformValue::Mat4([0.0; 16]).uniform_type(), UniformType::Mat4);
    }
}