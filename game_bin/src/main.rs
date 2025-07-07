use ggez::{
    self,
    event::{self, EventHandler},
    graphics::{self, Color, Rect},
    Context, GameResult,
    glam::*
};

use game_lib::player::Player; // Or `use game_lib::Player;` if you used `pub use player::Player;` in lib.rs
use game_common::*;

struct MainState {
    player: Player,
    window_bounds: Rect,
}

impl MainState {
    pub fn new(ctx: &mut Context) -> GameResult<MainState> {
        let window_bounds = Rect::new(0.0, 0.0, WINDOW_WIDTH, WINDOW_HEIGHT);

        let initial_player_x = (WINDOW_WIDTH - PLAYER_SIZE) / 2.0;
        let initial_player_y = (WINDOW_HEIGHT - PLAYER_SIZE) / 2.0;

        let player = Player::new(ctx, initial_player_x, initial_player_y)?;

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

fn main() -> GameResult {
    let resource_dir = if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let mut path = std::path::PathBuf::from(manifest_dir);
        path.push("resources");
        path
    } else {
        std::path::PathBuf::from("./resources")
    };

    let cb = ggez::ContextBuilder::new("Game", "BumRush")
        .window_setup(ggez::conf::WindowSetup::default().title("Game"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(WINDOW_WIDTH, WINDOW_HEIGHT)
                .resizable(false),
        )
        .add_resource_path(resource_dir);

    let (mut ctx, event_loop) = cb.build()?;
    let state = MainState::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
