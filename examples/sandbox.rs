use iron::{engine::Engine, error::EngineResult, window::WindowConfig};

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    let mut time: f32 = 0.0;

    engine.create_window(WindowConfig {
        ..Default::default()
    }, move |window, delta_time| {
        time += delta_time;

        let r = time.sin() * 0.5 + 0.5;
        let g = (time + 2.0).sin() * 0.5 + 0.5;
        let b = (time + 4.0).sin() * 0.5 + 0.5;

        window.set_clear_color(r, g, b, 1.0);
    })?;

    engine.run(|_| {

    });

    Ok(())
}