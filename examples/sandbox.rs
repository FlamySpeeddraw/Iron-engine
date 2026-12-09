use iron::{Engine, EngineError, EngineResult, MeshId, ShaderId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler};

const VERTICES: [f32; 24] = [
    -0.5,  0.5, 0.0,     1.0, 0.0, 0.0,
     0.5,  0.5, 0.0,     0.0, 1.0, 0.0,
     0.5, -0.5, 0.0,     0.0, 0.0, 1.0,
    -0.5, -0.5, 0.0,     1.0, 1.0, 0.0,
];

const INDICES: [u32; 6] = [
    0, 2, 1,
    0, 3, 2,
];

const VERTEX_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/triangle.vert.glsl");
const FRAGMENT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/triangle.frag.glsl");


#[derive(Default)]
struct QuadWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>
}

impl WindowHandler for QuadWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let layout = VertexLayout::new(24, vec![
            VertexAttribute { location: 0, components: 3, offset: 0 },
            VertexAttribute { location: 1, components: 3, offset: 12 }
        ]);
        let mesh = ctx.create_mesh(&VERTICES, &INDICES, &layout)?;

        self.shader = Some(shader);
        self.mesh = Some(mesh);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;
        let mut ctx = window.render_context();

        ctx.draw_mesh(mesh, shader)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(WindowConfig { title: "Iron Engine - Quad".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, QuadWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}