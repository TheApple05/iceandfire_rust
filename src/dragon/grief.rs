//! What a dragon does to the blocks around it (`EntityDragonBase.breakBlocks`, `isBreakable`,
//! `DragonUtils.canDragonBreak`): from stage 3 a dragon that can move breaks the weak blocks
//! around and above its body every five ticks, so an adult ploughs through a forest instead of
//! sticking in it. Like all of Ice and Fire's dragon griefing, it waits on the `mob_griefing`
//! rule; its breath's changes to the ground ([`super::breath`]) do too.
use super::DragonData;
use mod_api::{BlockShapeKind, EntityRef, GameRuleValue, HostBlockStates, ServerHost};

/// `IafConfig.dragonBreakBlockCooldown`.
pub const BREAK_EVERY: u64 = 5;
/// `IafConfig.dragonBlockBreakingDropChance`.
const DROP_CHANCE: f64 = 0.1;

/// Whether the world lets mobs change blocks (`/gamerule mob_griefing`).
pub fn mob_griefing(host: &dyn ServerHost) -> bool {
    !matches!(host.game_rule("minecraft:mob_griefing"), Ok(GameRuleValue::Bool(false)))
}

/// Breaks what stands in `dragon`'s way: every block from one above its feet to two above its
/// head and one beyond its sides that stops movement, isn't a fluid, is no harder than 2 (5
/// from stage 4), resists explosions below 1200 and isn't in `iceandfire:dragon_block_break_blacklist`.
/// One in ten drops its item, never one in `iceandfire:dragon_block_break_no_drops`.
/// `roll` is a fresh random number per call.
pub fn break_blocks(host: &mut dyn ServerHost, dragon: EntityRef, data: &DragonData, mut roll: impl FnMut() -> f64) {
    let stage = data.stage();
    if stage < 3 || !mob_griefing(host) {
        return;
    }
    let (Some(level), Some([lo, hi])) = (dragon.level(host), dragon.bounding_box(host)) else { return };
    let hardness = if stage <= 3 { 2.0 } else { 5.0 };
    let from = [lo[0].floor() as i32 - 1, lo[1].floor() as i32 + 1, lo[2].floor() as i32 - 1];
    let to = [hi[0].floor() as i32 + 1, hi[1].floor() as i32 + 2, hi[2].floor() as i32 + 1];
    // The world surface is one above the last non-air block. Bail out only if the
    // whole swept box is known clear. At chunk edges use the normal collision path.
    if data.has(super::flag::FLYING) || data.has(super::flag::HOVERING) {
        let columns: Vec<_> = (from[0]..=to[0])
            .flat_map(|x| (from[2]..=to[2]).map(move |z| (x, z)))
            .collect();
        if let Ok(heights) = host.surface_heights(&level.dimension_id().to_string(), &columns, mod_api::Heightmap::WorldSurface)
            && heights.len() == columns.len()
            && heights.iter().all(|h| h.is_some_and(|top| top <= from[1]))
        {
            return;
        }
    }
    let mut broke = false;
    for x in from[0]..=to[0] {
        for y in from[1]..=to[1] {
            for z in from[2]..=to[2] {
                let pos = [x, y, z];
                let Some(state) = level.block_state(host, pos) else { continue };
                if host.block_states().is_air(state) == Some(true) {
                    continue;
                }
                let text = host.block_state_string(state).unwrap_or_default();
                let name = text.split('[').next().unwrap_or("");
                if name.is_empty()
                    || name.ends_with("air")
                    || matches!(name, "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column")
                    || text.contains("waterlogged=true")
                {
                    continue;
                }
                let speed = host.block_states().destroy_speed(state).unwrap_or(-1.0);
                if !(0.0..=hardness).contains(&speed) {
                    continue;
                }
                if host.block_states().explosion_resistance(state).unwrap_or(f32::MAX) >= 1200.0 {
                    continue;
                }
                // `blocksMotion`: nothing to break in a flower or a torch.
                if level.block_shape(host, state, pos, BlockShapeKind::Collision).is_none_or(|b| b.is_empty()) {
                    continue;
                }
                let block = state.block();
                if host.block_in_tag(block, "iceandfire:dragon_block_break_blacklist") == Some(true) {
                    continue;
                }
                let drop = host.block_in_tag(block, "iceandfire:dragon_block_break_no_drops") != Some(true) && roll() <= DROP_CHANCE;
                if level.destroy_block(host, pos, drop, None, false).ok().flatten().is_some() {
                    broke = true;
                }
            }
        }
    }
    // Breaking through slows it (`setDeltaMovement(getDeltaMovement().multiply(0.6, 1, 0.6))`).
    if broke && let Some(v) = dragon.velocity(host) {
        let _ = dragon.set_velocity(host, [v[0] * 0.6, v[1], v[2] * 0.6]);
    }
}
