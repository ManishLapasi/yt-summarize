use ggez::{
    glam::*, graphics::{self, Color, DrawParam, Drawable, Image, Mesh, Rect}, input::keyboard::{KeyCode, KeyInput}, winit::dpi::Position, Context, GameResult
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
    location: Location,
    sprite_sheet: Image,
    sprite_frame_x: f32,
    sprite_frame_y: f32,
    sprite_width: f32,
    sprite_height: f32,
    animation_timer: f32,
    frame_duration: f32,
    is_moving: bool,
}

impl Player {
    pub fn new(ctx: &mut Context, initial_x: f32, initial_y: f32) -> GameResult<Self> {
        let sprite_sheet = Image::from_path(ctx, "/assets/Pipoya/Male/Male 03-1.png")?;
        let location = Location::new(initial_x, initial_y);
        Ok(Player { location, sprite_sheet, sprite_frame_x: 1.0, sprite_frame_y: 0.0, sprite_width: 32.0, sprite_height: 32.0, animation_timer: 0.0, frame_duration: 0.15, is_moving: false })
    }

    pub fn update(&mut self, ctx: &mut Context, window_bounds: Rect) {
        let dt = ctx.time.delta().as_secs_f32();
        let keyboard_context = &ctx.keyboard;
        let mut delta_x = 0.0;
        let mut delta_y = 0.0;

        if keyboard_context.is_key_pressed(KeyCode::Left) || keyboard_context.is_key_pressed(KeyCode::Right) || keyboard_context.is_key_pressed(KeyCode::Down) || keyboard_context.is_key_pressed(KeyCode::Up) { 
            if !self.is_moving {
                self.sprite_frame_x = 0.0;
                self.is_moving = true;
            }
        } else { 
            self.is_moving = false; 
        }

        if keyboard_context.is_key_pressed(KeyCode::Left) { 
            delta_x -= 1.0;
            self.sprite_frame_y = 1.0;
        }
        if keyboard_context.is_key_pressed(KeyCode::Right) { 
            delta_x += 1.0; 
            self.sprite_frame_y = 2.0;
        }
        if keyboard_context.is_key_pressed(KeyCode::Up) { 
            delta_y -= 1.0;
            self.sprite_frame_y = 3.0;
        }
        if keyboard_context.is_key_pressed(KeyCode::Down) { 
            delta_y += 1.0; 
            self.sprite_frame_y = 0.0;
        }

        if self.is_moving {
            self.animation_timer += dt;
            if self.animation_timer > self.frame_duration {
                self.sprite_frame_x = 2.0 - self.sprite_frame_x;
                self.animation_timer -= self.frame_duration;
            }
            let movement_vector = Vec2::new(delta_x, delta_y).normalize_or_zero();
            self.location.x += movement_vector.x * PLAYER_SPEED * dt;
            self.location.y += movement_vector.y * PLAYER_SPEED * dt;
            self.location.x = self.location.x.clamp(window_bounds.x, window_bounds.x + window_bounds.w - PLAYER_SIZE);
            self.location.y = self.location.y.clamp(window_bounds.y, window_bounds.y + window_bounds.h - PLAYER_SIZE);
        } else {
            self.animation_timer = 0.0;
            self.sprite_frame_x = 1.0;
        }

    }

    pub fn draw(&self, canvas: &mut graphics::Canvas) {
        let draw_params = DrawParam::new()
            .dest(Vec2::new(self.location.x, self.location.y))
            .src(Rect::new(
                self.sprite_frame_x / 3.0,
                self.sprite_frame_y / 4.0,
                self.sprite_width/self.sprite_sheet.width() as f32,
                self.sprite_height/self.sprite_sheet.height() as f32
            ));
        canvas.draw(&self.sprite_sheet, draw_params);
    }
}
