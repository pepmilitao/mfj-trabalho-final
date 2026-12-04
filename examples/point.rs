#![allow(unused_variables)]
use matematica_e_fisica_para_jogos::prelude::*;
use raylib::prelude::*;

fn main() {
    let width = 800;
    let height = 600;
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(width, height)
        .title("Point In Shapes Test")
        .build();

    let u_1 = Vetor2::RIGHT;
    let v_1 = Vetor2::DOWN;
    let mut a = OBB2::new_into(
        (300., 300.),
        (20., 60.),
        (Vetor2::new(0.5, -0.5), Vetor2::new(0.5, 0.5)),
    );
    let mut b = Circle::new_into((500., 300.), 100.);
    let mut c = AABB2::new_into((400., 200.), (420., 230.));

    let mut p: Point;

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        a.set_center((
            300. + f32::sin(d.get_time() as f32 * 2. + 5.) * 50.,
            300. + f32::cos(d.get_time() as f32 * 2. + 5.) * 50.,
        ));
        b.set_center((
            500. + f32::sin(d.get_time() as f32 * 2.) * 50.,
            300. + f32::cos(d.get_time() as f32 * 2.) * 50.,
        ));
        c.set_center((
            410. + f32::sin(d.get_time() as f32 * 2. + 10.) * 50.,
            215. + f32::cos(d.get_time() as f32 * 2. + 10.) * 50.,
        ));

        p = d.get_mouse_position().into();
        d.draw_text("Ponto Aqui", p.x as i32 - 16, p.y as i32 - 16, 12, Color::GREEN);
        p.draw(&mut d, Color::GREEN);
        a.draw_lines(&mut d, if p.is_in(a) { Color::RED } else { Color::BLUE });
        b.draw_lines(&mut d, if p.is_in(b) { Color::RED } else { Color::BLUE });
        c.draw_lines(&mut d, if p.is_in(c) { Color::RED } else { Color::BLUE });
    }
}
