use iron::{engine::Engine, error::{EngineError, EngineResult}, graphics::{shader::{ShaderId}, vertex_array::{VertexArrayId, VertexAttribute, VertexLayout}, vertex_buffer::BufferUsage}, window::{Window, WindowConfig}, window_handler::WindowHandler};

const VERTICES: [f32; 9] = [
     0.0,  0.5, 0.0,
    -0.5, -0.5, 0.0,
     0.5, -0.5, 0.0,
];

#[derive(Default)]
struct TriangleWindow {
    shader: Option<ShaderId>,
    array: Option<VertexArrayId>
}

impl WindowHandler for TriangleWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let shader = window.create_shader(include_str!("../assets/shaders/triangle.vert.glsl"), include_str!("../assets/shaders/triangle.frag.glsl"))?;
        let buffer = window.create_vertex_buffer(&VERTICES, BufferUsage::Static)?;
        let layout = VertexLayout::new(12, vec![VertexAttribute { location: 0, components: 3, offset: 0 }]);
        let array = window.create_vertex_array(buffer, &layout)?;

        self.shader = Some(shader);
        self.array = Some(array);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let array = self.array.ok_or(EngineError::InvalidGraphicsResource)?;

        window.draw_triangles(array, shader)?;

        Ok(())
    }

    fn on_destroy(&mut self, _window: &mut Window) {
        println!("Destroyed");
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(WindowConfig { title: "Iron Engine - Triangle".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, TriangleWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}