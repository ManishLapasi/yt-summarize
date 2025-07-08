use std::collections::HashMap;
use ggez::{
    glam::*, graphics::{self, DrawParam, Image, Rect}, input::keyboard::KeyCode, Context, GameResult
};
use game_common::*;
use anyhow::{Result, Context as AnyhowContext};
use serde_yaml::Value;

pub struct Character {
    x: f32,
    y: f32,
    movable: bool,
    speed: f32,
    size: f32,
    sprite_sheet: Image,
    sprite_frame_x: f32,
    sprite_frame_y: f32,
    sprite_width: f32,
    sprite_height: f32,
    animation_timer: f32,
    frame_duration: f32,
    is_moving: bool,
}

impl Character {
    pub fn new(ctx: &mut Context, config: HashMap<String, Value>) -> Result<Self> {
        let character_vars = character_utils::load_from_config_or_defaults(config);
        Ok(Character {
            x: character_vars["x"].as_f64().context("set position x")? as f32,
            y: character_vars["y"].as_f64().context("set position y")? as f32,
            movable: character_vars["movable"].as_bool().context("set movable")?,
            speed: character_vars["speed"].as_f64().context("set speed")? as f32,
            size: character_vars["size"].as_f64().context("set size")? as f32,
            sprite_sheet: Image::from_path(ctx, character_vars["sprite_sheet"].as_str().context("set sprite_sheet path")?)?,
            sprite_frame_x: character_vars["sprite_frame_x"].as_f64().context("set sprite_frame_x")? as f32,
            sprite_frame_y: character_vars["sprite_frame_y"].as_f64().context("set sprite_frame_y")? as f32,
            sprite_width: character_vars["sprite_width"].as_f64().context("set sprite_width")? as f32,
            sprite_height: character_vars["sprite_height"].as_f64().context("set sprite_height")? as f32,
            animation_timer: character_vars["animation_timer"].as_f64().context("set animation_timer")? as f32,
            frame_duration: character_vars["frame_duration"].as_f64().context("set frame_duration")? as f32,
            is_moving: character_vars["is_moving"].as_bool().context("set is_moving")? 
        })
    }

    pub fn update(&mut self, ctx: &mut Context, window_bounds: Rect) {
        if !self.movable {return;}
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
            self.x += movement_vector.x * self.speed * dt;
            self.y += movement_vector.y * self.speed * dt;
            self.x = self.x.clamp(window_bounds.x, window_bounds.x + window_bounds.w - self.size);
            self.y = self.y.clamp(window_bounds.y, window_bounds.y + window_bounds.h - self.size);
        } else {
            self.animation_timer = 0.0;
            self.sprite_frame_x = 1.0;
        }

    }

    pub fn draw(&self, canvas: &mut graphics::Canvas) {
        let draw_params = DrawParam::new()
            .dest(Vec2::new(self.x, self.y))
            .src(Rect::new(
                self.sprite_frame_x / 3.0,
                self.sprite_frame_y / 4.0,
                self.sprite_width/self.sprite_sheet.width() as f32,
                self.sprite_height/self.sprite_sheet.height() as f32
            ));
        canvas.draw(&self.sprite_sheet, draw_params);
    }
}
