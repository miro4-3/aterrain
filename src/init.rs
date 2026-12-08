use macroquad::{conf::Conf, window::get_internal_gl};
use miniquad::RenderingBackend;
use crate::{
    renderer::{ chunk_cache::ChunkGpuCache, packed_renderer::PackedRenderer },
    world::{
        chunk_generation::ChunkGeneration,
        chunk_manager::ChunkManager,
    },
};
pub fn init_game() -> (PackedRenderer, ChunkGeneration) {
    let gl = unsafe { get_internal_gl() };
    let ctx = &mut *gl.quad_context;

    let renderer = load_renderer(ctx);
    let chunk_generation = ChunkGeneration::new(0);

    (renderer, chunk_generation)
}

pub struct GameInformation {
    pub camera: crate::user::camera::Camera,
    pub settings: crate::user::setting::CameraSetting,
    pub renderer: PackedRenderer,
    pub mesh_cache: ChunkGpuCache,
    pub chunk_manager: ChunkManager,
    pub chunk_generation: ChunkGeneration,
}

pub fn config_window() -> Conf {
    let miniquad_conf = miniquad::conf::Conf {
        window_title: "Game".into(),
        window_resizable: true,
        ..Default::default()
    };
    Conf {
        miniquad_conf: miniquad_conf,
        default_filter_mode: miniquad::FilterMode::Nearest,
        ..Default::default()
    }
}
pub fn load_renderer(ctx: &mut dyn RenderingBackend) -> PackedRenderer {
    PackedRenderer::new(
        ctx,
        include_str!("../assets/shaders/default.vert"),
        include_str!("../assets/shaders/default.frag")
    )
}