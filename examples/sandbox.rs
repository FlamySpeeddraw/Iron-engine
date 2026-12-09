use iron::{BufferUsage, Engine, EngineError, EngineResult, ShaderId, VertexArrayId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler};

const VERTICES: [f32; 18] = [
     0.0,  0.5, 0.0,     1.0, 0.0, 0.0,
    -0.5, -0.5, 0.0,     0.0, 1.0, 0.0,
     0.5, -0.5, 0.0,     0.0, 0.0, 1.0,
];

const VERTEX_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/triangle.vert.glsl");
const FRAGMENT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/triangle.frag.glsl");


#[derive(Default)]
struct TriangleWindow {
    shader: Option<ShaderId>,
    array: Option<VertexArrayId>
}

impl WindowHandler for TriangleWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let buffer = ctx.create_vertex_buffer(&VERTICES, BufferUsage::Static)?;
        let layout = VertexLayout::new(24, vec![
            VertexAttribute { location: 0, components: 3, offset: 0 },
            VertexAttribute { location: 1, components: 3, offset: 12 }
        ]);
        let array = ctx.create_vertex_array(buffer, &layout)?;

        self.shader = Some(shader);
        self.array = Some(array);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let array = self.array.ok_or(EngineError::InvalidGraphicsResource)?;
        let mut ctx = window.render_context();

        ctx.draw_triangles(array, shader)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(WindowConfig { title: "Iron Engine - Triangle".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, TriangleWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}