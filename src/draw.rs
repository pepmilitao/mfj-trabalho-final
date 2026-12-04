use crate::vetor2::Vetor2;
use raylib::prelude::*;

pub trait RaylibShapeDrawing
where
    Self: std::marker::Sized,
{
    fn draw(self, d: &mut RaylibDrawHandle, color: Color);
    fn draw_lines(self, d: &mut RaylibDrawHandle, color: Color) {
        self.draw(d, color);
    }
    fn draw_lines_ex(self, d: &mut RaylibDrawHandle, line_thick: f32, color: Color) {
        let _ = line_thick;
        self.draw(d, color);
    }
}

pub enum PosTexto {
    Meio,
    Final,
}

pub fn draw_arrow(
    draw_handle: &mut RaylibDrawHandle,
    ponto_inicial: Vetor2,
    direcao: Vetor2,
    expessura: f32,
    cor: Color,
    nome: Option<(String, PosTexto)>,
    numeros: Option<i32>,
) {
    let ponto_final = ponto_inicial + direcao;
    draw_handle.draw_line_ex(
        ponto_inicial.get_point(),
        ponto_final.get_point(),
        expessura,
        cor,
    );
    let direcao_norm = direcao.normalize();
    let perpendicular = direcao_norm.get_perpendicular();

    let ponto_final_x = ponto_final.x;
    let ponto_final_y = ponto_final.y;
    let direcao_norm_x = direcao_norm.x;
    let direcao_norm_y = direcao_norm.y;
    let perpendicular_x = perpendicular.x;
    let perpendicular_y = perpendicular.y;

    draw_handle.draw_triangle(
        (
            ponto_final_x - 10.0 * direcao_norm_x + 4.0 * perpendicular_x,
            ponto_final_y - 10.0 * direcao_norm_y + 4.0 * perpendicular_y,
        ),
        ponto_final.get_point(),
        (
            ponto_final_x - 10.0 * direcao_norm_x - 4.0 * perpendicular_x,
            ponto_final_y - 10.0 * direcao_norm_y - 4.0 * perpendicular_y,
        ),
        cor,
    );

    if let Some(v) = nome {
        let ponto_texto = match v.1 {
            PosTexto::Meio => ponto_inicial + direcao / 2.0 + perpendicular * 4.0,
            PosTexto::Final => ponto_final + perpendicular * 4.0,
        };
        draw_handle.draw_text(
            v.0.as_str(),
            ponto_texto.x as i32,
            ponto_texto.y as i32,
            20,
            Color::BLACK,
        );
    }

    if let Some(grid_spacing) = numeros {
        let n = (direcao.mag() / grid_spacing as f32).ceil() as i32;
        for i in 1..n {
            let ponto_numero =
                ponto_inicial + direcao_norm * (grid_spacing * i) as f32 + perpendicular * 4.0;
            draw_handle.draw_text(
                &i.to_string(),
                ponto_numero.x as i32,
                ponto_numero.y as i32,
                20,
                cor,
            );
        }
    }
}
