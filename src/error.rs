use std::fmt;

#[derive(Debug)]
pub enum EngineError {
    GlfwInit(glfw::InitError),
    WindowCreation { title: String, width: u32, height: u32 },
    OpenGlContextCreation
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GlfwInit(error) => {
                write!(f, "Unable to initialize GLFW: {:?}", error)
            }

            Self::WindowCreation { title, width, height } => {
                write!(f, "Unable to create window '{}' ({}x{})", title, width, height)
            }

            Self::OpenGlContextCreation => {
                write!(f, "Unable to initialize OpenGL context")
            }
        }
    }
}

impl std::error::Error for EngineError {}

impl From<glfw::InitError> for EngineError {
    fn from(error: glfw::InitError) -> Self {
        Self::GlfwInit(error)
    }
}

pub type EngineResult<T> = Result<T, EngineError>;