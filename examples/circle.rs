use matematica_e_fisica_para_jogos::prelude::*;
use raylib::prelude::*;

fn main() {
    let width = 800;
    let height = 600;
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(width, height)
        .title("Circle Collision Test")
        .build();

    let mut a = Circle2::new((300., 300.).into(), 100.);
    let mut b = Circle2::new((500., 300.).into(), 100.);

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        b.center
            .set_x(500. + f32::sin(d.get_time() as f32 * 5.) * 50.);
        b.center
            .set_y(300. + f32::cos(d.get_time() as f32 * 5.) * 50.);
        a.center
            .set_x(300. + f32::sin(d.get_time() as f32 * 5. + 5.) * 50.);
        a.center
            .set_y(300. + f32::cos(d.get_time() as f32 * 5. + 5.) * 50.);
        let collides = a.collides_with(b);

        d.draw_circle_lines_v(
            a.center,
            a.radius,
            if collides { Color::GREEN } else { Color::BLUE },
        );
        d.draw_circle_lines_v(
            b.center,
            b.radius,
            if collides { Color::RED } else { Color::BLUE },
        );
    }
}
