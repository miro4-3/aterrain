#[allow(unused_mut, unused_imports, unused)]
#[allow(nonstandard_style)]
use macroquad::input::{ set_cursor_grab, show_mouse };
use macroquad::window::next_frame;
use crate::{init::{GameInformation, config_window}, renderer::chunk_cache::ChunkGpuCache, world::chunk_manager::ChunkManager};
mod gameloop;
mod user;
mod world;
mod renderer;
mod global_constants;
mod init;

#[macroquad::main(config_window())]
async fn main() {
    let (renderer, chunk_generation) = init::init_game();
    set_cursor_grab(true);
    show_mouse(false);

    let camera = user::camera::Camera::default();

    let mut gi = GameInformation {
        camera,
        settings: user::setting::CameraSetting::default(),
        renderer,
        mesh_cache: ChunkGpuCache::new(),
        chunk_manager: ChunkManager::new(),
        chunk_generation,
    };
    loop {
        gameloop::step(&mut gi);
        next_frame().await;
    }
}
