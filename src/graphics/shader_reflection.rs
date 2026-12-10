use glow::HasContext;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniformType {
    Bool,
    Int,
    UInt,
    Float,
    Vec2,
    Vec3,
    Vec4,
    IVec2,
    IVec3,
    IVec4,
    UVec2,
    UVec3,
    UVec4,
    BVec2,
    BVec3,
    BVec4,
    Mat2,
    Mat3,
    Mat4,
    Sampler1D,
    Sampler2D,
    Sampler3D,
    SamplerCube,
    Sampler1DArray,
    Sampler2DArray,
    Sampler1DShadow,
    Sampler2DShadow,
    SamplerCubeShadow,
    Unknown(u32)
}


impl UniformType {
    pub(crate) fn from_gl(value: u32) -> Self {
        match value {
            glow::BOOL => Self::Bool,

            glow::INT => Self::Int,
            glow::UNSIGNED_INT => Self::UInt,
            glow::FLOAT => Self::Float,

            glow::FLOAT_VEC2 => Self::Vec2,
            glow::FLOAT_VEC3 => Self::Vec3,
            glow::FLOAT_VEC4 => Self::Vec4,

            glow::INT_VEC2 => Self::IVec2,
            glow::INT_VEC3 => Self::IVec3,
            glow::INT_VEC4 => Self::IVec4,

            glow::UNSIGNED_INT_VEC2 => Self::UVec2,
            glow::UNSIGNED_INT_VEC3 => Self::UVec3,
            glow::UNSIGNED_INT_VEC4 => Self::UVec4,

            glow::BOOL_VEC2 => Self::BVec2,
            glow::BOOL_VEC3 => Self::BVec3,
            glow::BOOL_VEC4 => Self::BVec4,

            glow::FLOAT_MAT2 => Self::Mat2,
            glow::FLOAT_MAT3 => Self::Mat3,
            glow::FLOAT_MAT4 => Self::Mat4,

            glow::SAMPLER_1D => Self::Sampler1D,
            glow::SAMPLER_2D => Self::Sampler2D,
            glow::SAMPLER_3D => Self::Sampler3D,
            glow::SAMPLER_CUBE => Self::SamplerCube,

            glow::SAMPLER_1D_ARRAY => {
                Self::Sampler1DArray
            }

            glow::SAMPLER_2D_ARRAY => {
                Self::Sampler2DArray
            }

            glow::SAMPLER_1D_SHADOW => {
                Self::Sampler1DShadow
            }

            glow::SAMPLER_2D_SHADOW => {
                Self::Sampler2DShadow
            }

            glow::SAMPLER_CUBE_SHADOW => {
                Self::SamplerCubeShadow
            }

            _ => Self::Unknown(value),
        }
    }


    pub fn is_sampler(self) -> bool {
        matches!(self,
            Self::Sampler1D
            | Self::Sampler2D
            | Self::Sampler3D
            | Self::SamplerCube
            | Self::Sampler1DArray
            | Self::Sampler2DArray
            | Self::Sampler1DShadow
            | Self::Sampler2DShadow
            | Self::SamplerCubeShadow
        )
    }


    pub fn accepts(self, received: Self) -> bool {
        self == received || (self.is_sampler() && received == Self::Int)
    }
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformInfo {
    pub name: String,
    pub uniform_type: UniformType,
    pub array_size: usize
}


pub(crate) struct ShaderReflection {
    uniforms: Vec<UniformInfo>
}


impl ShaderReflection {
    pub(crate) fn new(gl: &glow::Context, program: glow::NativeProgram) -> Self {
        let mut uniforms = Vec::new();

        unsafe {
            let count = gl.get_active_uniforms(program);

            for index in 0..count {
                if let Some(uniform) = gl.get_active_uniform(program, index) {
                    uniforms.push(UniformInfo { name: uniform.name, uniform_type: UniformType::from_gl(uniform.utype), array_size: uniform.size as usize});
                }
            }
        }

        uniforms.sort_by(|a, b| {
            a.name.cmp(&b.name)
        });

        Self { uniforms }
    }


    pub(crate) fn uniforms(&self) -> &[UniformInfo] {
        &self.uniforms
    }


    pub(crate) fn uniform(&self, name: &str) -> Option<&UniformInfo> {
        if let Some(uniform) = self.uniforms.iter().find(|uniform| uniform.name == name) {
            return Some(uniform);
        }

        self.uniforms.iter().find(|uniform| {
            Self::matches_array_element(uniform, name)
        })
    }


    fn matches_array_element(uniform: &UniformInfo, name: &str) -> bool {
        let Some((prefix, suffix)) = uniform.name.split_once("[0]") else {
            return false;
        };

        if suffix.is_empty() && name == prefix {
            return true;
        }

        let Some(rest) = name.strip_prefix(prefix) else {
            return false;
        };

        let Some(rest) = rest.strip_prefix('[') else {
            return false;
        };

        let Some((index, remaining)) = rest.split_once(']') else {
            return false;
        };

        if remaining != suffix {
            return false;
        }

        if index.is_empty() || !index.bytes().all(|c| c.is_ascii_digit()) {
            return false;
        }

        let Ok(index) = index.parse::<usize>() else {
            return false;
        };

        index < uniform.array_size
    }
}