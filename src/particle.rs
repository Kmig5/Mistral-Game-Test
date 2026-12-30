use macroquad::prelude::*;
use macroquad::rand::gen_range;

pub struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

pub fn spawn_burst(particles: &mut Vec<Particle>, x: f32, y: f32, color: Color, count: i32) {
    for _ in 0..count {
        particles.push(Particle {
            x,
            y,
            vx: gen_range(-3.0, 3.0),
            vy: gen_range(-4.0, 1.0),
            life: 30.0,
            max_life: 30.0,
            color,
            size: gen_range(2.0, 5.0),
        });
    }
}

pub fn update_particles(particles: &mut Vec<Particle>) {
    particles.retain_mut(|p| {
        p.x += p.vx;
        p.y += p.vy;
        p.vy += 0.15;
        p.life -= 1.0;
        p.life > 0.0
    });
}

pub fn draw_particles(particles: &[Particle], cam_x: f32) {
    for p in particles {
        let c = Color::new(p.color.r, p.color.g, p.color.b, p.life / p.max_life);
        let sx = p.x - cam_x + crate::display::world_width() / 2.0;
        draw_circle(sx, p.y, p.size, c);
    }
}
