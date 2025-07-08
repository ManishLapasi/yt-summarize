use ggez::{
    self,
    event::{self, EventHandler},
    graphics::{self, Color, Rect},
    Context, GameResult
};
use serde_yaml::Value;
use game_lib::character::Character;
use game_common::*;
use std::{collections::HashMap, path::PathBuf, str::FromStr};
use anyhow::{Result, Context as AnyhowContext};

struct MainState {
    player: Character,
    window_bounds: Rect,
}

impl MainState {
    pub fn new(ctx: &mut Context, global_config: HashMap<String, Value>, player_config: HashMap<String, Value>) -> Result<MainState, anyhow::Error> {
        let window_bounds = Rect::new(0.0, 0.0, global_config["window"]["window_width"].as_f64().context("set window width")? as f32, global_config["window"]["window_height"].as_f64().context("set window height")? as f32);
        let player = Character::new(ctx, player_config)?;
        Ok(MainState { player, window_bounds })
    }
}

impl EventHandler<ggez::GameError> for MainState {
    fn update(&mut self, ctx: &mut Context) -> GameResult<()> {
        self.player.update(ctx, self.window_bounds);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult<()> {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);
        self.player.draw(&mut canvas);
        canvas.finish(ctx)?;
        Ok(())
    }
}

fn main() -> Result<()> {
    let resource_dir = if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let mut path = std::path::PathBuf::from(manifest_dir);
        path.push("resources");
        path
    } else {
        std::path::PathBuf::from("./resources")
    };
    let global_config = utils::load_config(&PathBuf::from_str("config/global.yaml")?)?;
    let player_config = utils::load_config(&PathBuf::from_str("config/player.yaml")?)?;
    let cb = ggez::ContextBuilder::new("Game", "BumRush")
        .window_setup(ggez::conf::WindowSetup::default().title("Game"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(global_config["window"]["window_width"].as_f64().context("set window width")? as f32, global_config["window"]["window_height"].as_f64().context("set window height")? as f32)
                .resizable(false),
        )
        .add_resource_path(resource_dir);

    let (mut ctx, event_loop) = cb.build()?;
    let state = MainState::new(&mut ctx, global_config, player_config)?;
    event::run(ctx, event_loop, state);
}
