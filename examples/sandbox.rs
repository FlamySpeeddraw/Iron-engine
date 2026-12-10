use iron::{CullMode, Engine, EngineError, EngineResult, MeshId, RenderState, ShaderId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler};

const VERTICES: [f32; 12] = [
    -0.35,  0.35, 0.0,
     0.35,  0.35, 0.0,
     0.35, -0.35, 0.0,
    -0.35, -0.35, 0.0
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
    mesh: Option<MeshId>,
    elapsed_time: f32
}

impl WindowHandler for QuadWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let layout = VertexLayout::new(12, vec![
            VertexAttribute { location: 0, components: 3, offset: 0 }
        ]);
        let mesh = ctx.create_mesh(&VERTICES, &INDICES, &layout)?;

        ctx.set_render_state(RenderState { cull_mode: CullMode::Back, ..Default::default() });

        self.shader = Some(shader);
        self.mesh = Some(mesh);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.elapsed_time += delta_time;
        let time = self.elapsed_time;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let color = [
            time.sin() * 0.5 + 0.5,
            (time + 2.0).sin() * 0.5 + 0.5,
            (time + 4.0).sin() * 0.5 + 0.5,
            1.0
        ];

        let offset = [
            (time * 0.5).sin() * 0.4,
            (time * 0.5).cos() * 0.25,
        ];

        let mut ctx = window.render_context();
        let aspect_ratio = ctx.aspect_ratio();

        ctx.set_uniform_float(shader, "uTime", time)?;
        ctx.set_uniform_vec2(shader, "uOffset", offset)?;
        ctx.set_uniform_float(shader, "uAspectRatio", aspect_ratio)?;
        ctx.set_uniform_vec4(shader, "uColor", color)?;
        ctx.draw_mesh(mesh, shader)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(WindowConfig { title: "Iron Engine - Uniforms".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, QuadWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}