use ggez::{
    glam::*, graphics::{self, Color, DrawParam, Mesh, Rect}, input::keyboard::{KeyCode, KeyInput}, winit::dpi::Position, Context, GameResult
};

use game_common::*;

pub struct Location {
    x:f32,
    y:f32,
}

impl Location {
    pub fn new(x: f32, y: f32) -> Location {
        return Location { x, y };
    }
}

pub struct Player {
    pub rect: Rect,
    mesh: Mesh,
    location: Location,
}

impl Player {
    pub fn new(ctx: &mut Context, initial_x: f32, initial_y: f32) -> GameResult<Self> {
        let location = Location::new(initial_x, initial_y);
        let rect = Rect::new(location.x, location.y, PLAYER_SIZE, PLAYER_SIZE);
        let mesh = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            Rect::new(0.0, 0.0, PLAYER_SIZE, PLAYER_SIZE),
            Color::RED,
        )?;
        Ok(Player { rect, mesh, location })
    }

    pub fn update(&mut self, ctx: &mut Context, window_bounds: Rect) {
        let dt = ctx.time.delta().as_secs_f32();
        let keyboard_context = &ctx.keyboard;
        let mut delta_x = 0.0;
        let mut delta_y = 0.0;

        if keyboard_context.is_key_pressed(KeyCode::Left) { delta_x -= 1.0; }
        if keyboard_context.is_key_pressed(KeyCode::Right) { delta_x += 1.0; }
        if keyboard_context.is_key_pressed(KeyCode::Up) { delta_y -= 1.0; }
        if keyboard_context.is_key_pressed(KeyCode::Down) { delta_y += 1.0; }

        let movement_vector = Vec2::new(delta_x, delta_y).normalize_or_zero();
        self.location.x += movement_vector.x * PLAYER_SPEED * dt;
        self.location.y += movement_vector.y * PLAYER_SPEED * dt;

        self.location.x = self.location.x.clamp(window_bounds.x, window_bounds.x + window_bounds.w - PLAYER_SIZE);
        self.location.y = self.location.y.clamp(window_bounds.y, window_bounds.y + window_bounds.h - PLAYER_SIZE);

        self.rect.x = self.location.x;
        self.rect.y = self.location.y;
    }

    pub fn draw(&self, canvas: &mut graphics::Canvas) {
        canvas.draw(
            &self.mesh,
            DrawParam::new().dest(Vec2::new(self.location.x, self.location.y)),
        );
    }
}
