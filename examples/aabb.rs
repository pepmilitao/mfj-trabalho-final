use matematica_e_fisica_para_jogos::prelude::*;
use raylib::prelude::*;

fn main() {
    let width = 800;
    let height = 600;
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(width, height)
        .title("AABB Collision Test")
        .build();

    let mut a = AABB2::new_into((300., 300.), (220., 100.));
    let mut b = AABB2::new_into((500., 300.), (100., 200.));

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        b.position
            .set_x(500. + f32::sin(d.get_time() as f32 * 5.) * 50.);
        b.position
            .set_y(300. + f32::cos(d.get_time() as f32 * 5.) * 50.);
        a.position
            .set_x(300. + f32::sin(d.get_time() as f32 * 5. + 5.) * 50.);
        a.position
            .set_y(300. + f32::cos(d.get_time() as f32 * 5. + 5.) * 50.);
        let collides = a.collides_with(b);

        a.draw_lines(&mut d, if collides { Color::RED } else { Color::GREEN });
        b.draw_lines(&mut d, if collides { Color::RED } else { Color::BLUE });
    }
}
