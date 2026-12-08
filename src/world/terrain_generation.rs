use noise::{ NoiseFn, Perlin };

use crate::{ global_constants::{ CHUNK_SIZE, HEIGHT_SCALE }, world::chunk::Chunk };

const NOISE_FREQUENCY: f64 = 0.01;
const NOISE_SAMPLE_STEP: usize = 4;
const NOISE_GRID_SIZE: usize = CHUNK_SIZE / NOISE_SAMPLE_STEP + 1;

fn chunk_world_bounds(chunk: i32) -> Option<(i32, i32)> {
    let chunk_size = i32::try_from(CHUNK_SIZE).ok()?;
    let first_block = chunk.checked_mul(chunk_size)?;
    let last_block = first_block.checked_add(chunk_size.checked_sub(1)?)?;

    Some((first_block, last_block))
}

struct NoiseSettings {
    pub noise_layers: u8,
    pub lacunarity: f64,
    pub persistence: f64,
    pub base_frequency: f64
}
const noisef: NoiseSettings = NoiseSettings { noise_layers: 5, lacunarity: 2.0, persistence: 0.5, base_frequency: 0.005 };
#[inline]
fn get_noise_phase(x: i64, z: i64, perlin: &Perlin) -> f64 {
    let mut frequency = noisef.base_frequency;
    let mut amplitude = 1.0;
    let mut total = 0.0;
    let mut max_amplitude = 0.0;

    for _ in 0..noisef.noise_layers {
        let noise = perlin.get([
            x as f64 * frequency,
            z as f64 * frequency,
        ]);

        total += noise * amplitude;
        max_amplitude += amplitude;

        frequency *= noisef.lacunarity;
        amplitude *= noisef.persistence;
    }
    (total / max_amplitude + 1.0) * 0.5
    // perlin.get([(x as f64) * NOISE_FREQUENCY, (z as f64) * NOISE_FREQUENCY]).abs()
}

#[inline]
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn generate_noise_grid(
    chunk_min_x: i32,
    chunk_min_z: i32,
    perlin: &Perlin
) -> [[f64; NOISE_GRID_SIZE]; NOISE_GRID_SIZE] {
    let mut grid = [[0.0; NOISE_GRID_SIZE]; NOISE_GRID_SIZE];

    for x in 0..NOISE_GRID_SIZE {
        for z in 0..NOISE_GRID_SIZE {
            let world_x = (chunk_min_x as i64) + ((x * NOISE_SAMPLE_STEP) as i64);
            let world_z = (chunk_min_z as i64) + ((z * NOISE_SAMPLE_STEP) as i64);

            grid[x][z] = get_noise_phase(world_x, world_z, perlin);
        }
    }

    grid
}

#[inline]
fn upsample_noise(grid: &[[f64; NOISE_GRID_SIZE]; NOISE_GRID_SIZE], x: usize, z: usize) -> f64 {
    let x0 = x / NOISE_SAMPLE_STEP;
    let z0 = z / NOISE_SAMPLE_STEP;

    let tx = ((x % NOISE_SAMPLE_STEP) as f64) / (NOISE_SAMPLE_STEP as f64);
    let tz = ((z % NOISE_SAMPLE_STEP) as f64) / (NOISE_SAMPLE_STEP as f64);

    let a = lerp(grid[x0][z0], grid[x0 + 1][z0], tx);
    let b = lerp(grid[x0][z0 + 1], grid[x0 + 1][z0 + 1], tx);

    lerp(a, b, tz)
}

pub fn generate_chunk_data(cx: i32, cy: i32, cz: i32, perlin: &Perlin) -> Chunk {
    let mut chunk = Chunk::new();

    let Some((chunk_min_x, _)) = chunk_world_bounds(cx) else {
        return chunk;
    };

    let Some((chunk_min_y, chunk_max_y)) = chunk_world_bounds(cy) else {
        return chunk;
    };

    let Some((chunk_min_z, _)) = chunk_world_bounds(cz) else {
        return chunk;
    };

    if chunk_max_y < 0 || (chunk_min_y as i64) > (HEIGHT_SCALE as i64) {
        return chunk;
    }

    let chunk_size = CHUNK_SIZE as i64;
    let chunk_min_y = chunk_min_y as i64;
    let noise_grid = generate_noise_grid(chunk_min_x, chunk_min_z, perlin);

    for x in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            let noise = upsample_noise(&noise_grid, x, z);
            let height = ((HEIGHT_SCALE as f64) * noise) as i64;
            // let height = (noise * (HEIGHT_SCALE as f64)) as i64;

            let max_y = (height - chunk_min_y + 1).clamp(0, chunk_size) as usize;

            for y in 0..max_y {
                chunk.set_block(x, y, z, 1);
            }
        }
    }

    chunk
}
