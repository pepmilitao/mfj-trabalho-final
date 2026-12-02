use matematica_e_fisica_para_jogos::prelude::*;
use raylib::prelude::*;

fn main() {
    let width = 800;
    let height = 600;
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(width, height)
        .title("OBB Collision Test")
        .build();

    let a = OBB2::new_into(
        (400., 300.),
        (20., 20.),
        (
            Vetor2::from_angle(std::f32::consts::FRAC_PI_2),
            Vetor2::DOWN,
        ),
    );

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        a.draw(&mut d, Color::RED);
    }
}
