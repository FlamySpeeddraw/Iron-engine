use iron::{engine::Engine, error::EngineResult, graphics::{shader::ShaderId, vertex_array::{VertexArrayId, VertexAttribute}, vertex_buffer::BufferUsage}, window::{Window, WindowConfig}};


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

const VERTICES: [f32; 9] = [
     0.0,  0.5, 0.0,
    -0.5, -0.5, 0.0,
     0.5, -0.5, 0.0,
];

struct Triangle { shader: ShaderId, array: VertexArrayId }

impl Triangle {
    fn new(window: &mut Window) -> EngineResult<Self> {
        let shader = window.create_shader(VERTEX_SOURCE, FRAGMENT_SOURCE)?;
        let buffer = window.create_vertex_buffer(&VERTICES, BufferUsage::Static)?;
        let layout = iron::graphics::vertex_array::VertexLayout::new(3 * std::mem::size_of::<f32>() as i32, vec![VertexAttribute { location: 0, components: 3, offset: 0 }]);
        let array = window.create_vertex_array(buffer, &layout)?;

        Ok(Self { shader, array })
    }

    fn draw(&self, window: &mut Window) -> EngineResult<()> {
        window.draw_triangles(self.array, self.shader)
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    let mut triangle: Option<Triangle> = None;

    engine.create_window(WindowConfig { title: "Iron Engine - Triangle".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, move |window, _dt| {
        if triangle.is_none() {
            match Triangle::new(window) {
                Ok(value) => {
                    triangle = Some(value);
                    println!("Triangle initialized!");
                }

                Err(error) => {
                    eprintln!("{}", error);
                    window.close();
                    return;
                }
            }
        }

        if let Some(triangle) = &triangle {
            if let Err(error) = triangle.draw(window) {
                eprintln!("{}", error);
                window.close();
            }
        }
    })?;

    engine.run(|_dt| {});

    Ok(())
}
