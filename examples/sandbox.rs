use iron::{engine::Engine, error::EngineResult, window::WindowConfig};

const VERTEX_SOURCE: &str = r#"
    #version 330 core

    layout (location = 0) in vec3 aPosition;

    void main()
    {
        gl_Position = vec4(aPosition, 1.0);
    }
"#;

const FRAGMENT_SOURCE: &str = r#"
    #version 330 core

    out vec4 FragColor;

    void main()
    {
        FragColor = vec4(1.0, 0.5, 0.2, 1.0);
    }
"#;

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    
    let mut initialized = false;
    let mut shader = None;

    engine.create_window(WindowConfig {
        ..Default::default()
    }, move |window, delta_time| {
        if !initialized {
            initialized = true;

            match window.create_shader(VERTEX_SOURCE, FRAGMENT_SOURCE) {
                Ok(id) => {
                    println!("Shader compiled: {:?}", id);
                    shader = Some(id);
                }

                Err(error) => {
                    eprintln!("{}", error);
                    window.close();
                    return;
                }
            }
        }

        if let Some(id) = shader {
            window.bind_shader(id);
        }
    })?;

    engine.run(|_| {

    });

    Ok(())
}