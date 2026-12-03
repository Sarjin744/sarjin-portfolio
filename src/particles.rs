use bytemuck::{Pod, Zeroable};

/// GPU-ready per-particle instance layout (32 bytes, 16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ParticleInstance {
    pub pos: [f32; 2],
    pub vel: [f32; 2],
    pub radius: f32,
    pub alpha: f32,
    pub phase: f32,
    pub _pad: f32,
}

/// Fixed-capacity particle simulation with zero heap allocations inside `step()`.
pub struct ParticleSystem {
    particles: Vec<ParticleInstance>,
    base_vel: Vec<[f32; 2]>,
}

impl ParticleSystem {
    /// Pre-allocates `count` ambient particles with deterministic initial positions and phases.
    pub fn new(count: usize) -> Self {
        let mut particles = Vec::with_capacity(count);
        let mut base_vel = Vec::with_capacity(count);
        let mut seed: u32 = 0x5A17_9E37;

        for _ in 0..count {
            let rx = next_unit(&mut seed) * 2.0 - 1.0;
            let ry = next_unit(&mut seed) * 2.0 - 1.0;
            let vx = (next_unit(&mut seed) - 0.5) * 0.045;
            let vy = (next_unit(&mut seed) - 0.5) * 0.045;
            let radius = 0.005 + next_unit(&mut seed) * 0.008;
            let alpha = 0.16 + next_unit(&mut seed) * 0.34;
            let phase = next_unit(&mut seed) * std::f32::consts::TAU;

            particles.push(ParticleInstance {
                pos: [rx, ry],
                vel: [vx, vy],
                radius,
                alpha,
                phase,
                _pad: 0.0,
            });
            base_vel.push([vx, vy]);
        }

        Self {
            particles,
            base_vel,
        }
    }

    /// Advances particles smoothly using aspect-aware pointer interaction and gentle drift.
    pub fn step(
        &mut self,
        dt: f32,
        elapsed_sec: f32,
        pointer: [f32; 2],
        pointer_down: bool,
        aspect: f32,
    ) {
        let safe_aspect = aspect.max(0.2);
        let push_strength = if pointer_down { 0.72 } else { 0.22 };
        let radius_sq = 0.14;
        let relax = 1.0 - (-2.4 * dt).exp();

        for (p, base) in self.particles.iter_mut().zip(self.base_vel.iter()) {
            let dx = (p.pos[0] - pointer[0]) * safe_aspect;
            let dy = p.pos[1] - pointer[1];
            let dist_sq = dx * dx + dy * dy;

            if dist_sq > 0.0002 && dist_sq < radius_sq {
                let dist = dist_sq.sqrt();
                let nx = dx / (dist * safe_aspect);
                let ny = dy / dist;
                let falloff = 1.0 - (dist_sq / radius_sq);
                let impulse = falloff * falloff * push_strength * dt;

                p.vel[0] += (nx - ny * 0.35) * impulse;
                p.vel[1] += (ny + nx * 0.35) * impulse;
            }

            let wave_x = (elapsed_sec * 0.4 + p.phase).cos() * 0.006;
            let wave_y = (elapsed_sec * 0.35 + p.phase * 1.3).sin() * 0.006;
            let target_vx = base[0] + wave_x;
            let target_vy = base[1] + wave_y;

            p.vel[0] += (target_vx - p.vel[0]) * relax;
            p.vel[1] += (target_vy - p.vel[1]) * relax;

            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;

            if p.pos[0] > 1.06 {
                p.pos[0] = -1.06;
            } else if p.pos[0] < -1.06 {
                p.pos[0] = 1.06;
            }
            if p.pos[1] > 1.06 {
                p.pos[1] = -1.06;
            } else if p.pos[1] < -1.06 {
                p.pos[1] = 1.06;
            }
        }
    }

    /// Returns a contiguous slice ready for direct GPU upload or 2D fallback drawing.
    pub fn instances(&self) -> &[ParticleInstance] {
        &self.particles
    }
}

fn next_unit(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x as f32) / (u32::MAX as f32)
}
