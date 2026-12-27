//! The dread torch's snowflakes (`BlockDreadTorch.animateTick`, `BlockDreadTorchWall.animateTick`,
//! `ParticleDreadTorch`).
//!
//! Reuse the host's vanilla animate ticks, including torches loaded from an existing world.
use mod_api::{BlockKey, ClientHost, ParticleKey, ParticleOptions};
use std::sync::OnceLock;

pub const TORCH: &str = "iceandfire:dread_torch";
pub const WALL: &str = "iceandfire:dread_torch_wall";

pub static PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
pub static BLOCKS: OnceLock<(BlockKey, BlockKey)> = OnceLock::new();

pub fn animate(host: &mut dyn ClientHost, event: &mod_api::BlockAnimateTickEvent<'_>) {
    let Some(&(torch, wall)) = BLOCKS.get() else { return };
    let block = event.state.block();
    if block != torch && block != wall {
        return;
    }
    let Some(&key) = PARTICLE.get() else { return };
    let at = event.pos;
    let state;
    let facing = if block == wall {
        state = host.block_state_string(event.state).unwrap_or_default();
        Some(state.split("facing=").nth(1).and_then(|f| f.split([',', ']']).next()).unwrap_or(""))
    } else {
        None
    };
    let spot = match facing {
        // `BlockDreadTorch`: above the middle.
        None => [at[0] as f64 + 0.5, at[1] as f64 + 0.6, at[2] as f64 + 0.5],
        // `BlockDreadTorchWall`: 0.27 out from the wall it hangs on, 0.92 up.
        Some(f) => {
            let away: [f64; 2] = match f {
                "north" => [0.0, 1.0],
                "south" => [0.0, -1.0],
                "west" => [1.0, 0.0],
                "east" => [-1.0, 0.0],
                _ => [0.0, 0.0],
            };
            [at[0] as f64 + 0.5 + 0.27 * away[0], at[1] as f64 + 0.7 + 0.22, at[2] as f64 + 0.5 + 0.27 * away[1]]
        }
    };
    let _ = host.add_particle(&ParticleOptions::simple(key), spot, [0.0; 3]);
}

/// `ParticleDreadTorch`: a small or big snowflake (`snowflake_0`, `snowflake_1`), white, lit
/// fully. It drifts as a plain particle does, 0.01 more upward, slows to three quarters each time
/// it moves and shrinks from 0.125 · lifetime · 0.09 to nothing; 4 to 40 ticks.
pub struct Provider;

impl mod_api::ParticleProvider for Provider {
    fn tick(&self, particle: &mut mod_api::ModParticle) {
        if particle.age <= 1 {
            let mut rng = (particle.position[0].to_bits() ^ particle.position[1].to_bits().rotate_left(19) ^ particle.position[2].to_bits().rotate_left(37))
                | 1;
            let mut unit = || {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                (rng >> 11) as f64 / (1u64 << 53) as f64
            };
            particle.lifetime = (4.0 / (unit() * 0.9 + 0.1)) as i32;
            // `Particle`'s spawn motion: a random direction at 0.06 to 0.18 · 0.4, 0.1 up.
            let v = [unit() * 2.0 - 1.0, unit() * 2.0 - 1.0, unit() * 2.0 - 1.0];
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1.0e-6);
            let s = (unit() + unit() + 1.0) * 0.15 * 0.4;
            particle.state = [v[0] / n * s, v[1] / n * s + 0.1 + 0.01, v[2] / n * s, 0.0];
            particle.frame = (unit() < 0.5) as u32;
            particle.rgba = [1.0, 1.0, 1.0, 1.0];
        }
        particle.size = 0.125 * (particle.lifetime - particle.age).max(0) as f32 * 0.09;
        for k in 0..3 {
            particle.position[k] += particle.state[k];
            particle.state[k] *= 0.75;
        }
    }
}
