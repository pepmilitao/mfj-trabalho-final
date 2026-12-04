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

    let u_1 = (0.8575, 0.5145);
    let v_1 = (0.5145, -0.8575);
    let u_2 = (0.9806, -0.1961);
    let v_2 = (0.1961, 0.9806);
    let mut a = OBB2::new_into((260., 200.), (100., 60.), (u_1.into(), v_1.into()));
    let mut b = OBB2::new_into((300., 250.), (100., 60.), (u_2.into(), v_2.into()));

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        b.set_center((
            500. + f32::sin(d.get_time() as f32 * 5.) * 50.,
            300. + f32::cos(d.get_time() as f32 * 5.) * 50.,
        ));
        a.set_center((
            300. + f32::sin(d.get_time() as f32 * 5. + 5.) * 50.,
            300. + f32::cos(d.get_time() as f32 * 5. + 5.) * 50.,
        ));
        let collides = a.collides_with(b);

        a.draw_lines(&mut d, if collides { Color::RED } else { Color::GREEN });
        b.draw_lines(&mut d, if collides { Color::RED } else { Color::BLUE });
    }
}
