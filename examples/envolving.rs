#![allow(unused_variables)]
use std::f32;

use matematica_e_fisica_para_jogos::prelude::*;
use rand::RngExt;
use raylib::prelude::*;

fn main() {
    let width = 800;
    let height = 600;
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(width, height)
        .title("Point Clouds")
        .build();

    let center = Vetor2::new(400., 300.);
    let mut cloud = generate_cloud(129, center, 10.0, 250.0);
    let mut a = AABB::from_points(&cloud);
    let mut b = Circle::from_points(&cloud);
    let mut c = OBB::from_points(&cloud);

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        a.draw_lines(&mut d, Color::BLUE);
        b.draw_lines(&mut d, Color::BLUE);
        c.draw_lines(&mut d, Color::BLUE);

        cloud.iter().for_each(|p| p.draw(&mut d, Color::BLACK));

        if d.is_key_pressed(KeyboardKey::KEY_SPACE) {
            cloud = generate_cloud(129, center, 10.0, 250.0);
            a = AABB::from_points(&cloud);
            b = Circle::from_points(&cloud);
            c = OBB::from_points(&cloud);
        }
    }
}

fn generate_cloud(number: i32, center: Vetor2, min_radius: f32, max_radius: f32) -> Vec<Point> {
    let mut rng = rand::rng();

    (0..number)
        .map(|_| {
            let angle = rng.random_range(-f32::consts::PI..f32::consts::PI);
            let x = rng.random_range(min_radius..max_radius);
            let y = rng.random_range(min_radius..max_radius);
            center + Point::new(angle.sin() * x, angle.cos() * y)
        })
        .collect()
}
