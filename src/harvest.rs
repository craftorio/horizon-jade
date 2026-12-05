//! The tools that harvest a block, as the original Jade's `HarvestToolProvider` shows them at the
//! end of the name line: a small icon of each kind of tool that is correct for the block's drops
//! (the lowest tier that is), and for a block that needs a tool, a green ✔ when the tool in the
//! hand is right or a red ✕ when it is not. Nothing in creative or spectator mode, and nothing for
//! a block that can't be broken.
use crate::kit::lang::item_key;
use crate::settings::Role;
#[allow(unused_imports)]
use mod_api::prelude::*;
use mod_api::{BlockState, ClientHost, DrawContext, Hand, HostBlockStates, ItemKey, ItemStack};
use std::sync::Mutex;

/// Jade's tool kinds and their tiers, lowest first (`VanillaPlugin.registerHarvestTools`). A
/// tier whose item the game does not have is skipped.
const KINDS: &[&[&str]] = &[
    &[
        "wooden_pickaxe",
        "golden_pickaxe",
        "stone_pickaxe",
        "copper_pickaxe",
        "iron_pickaxe",
        "diamond_pickaxe",
        "netherite_pickaxe",
    ],
    &[
        "wooden_axe",
        "golden_axe",
        "stone_axe",
        "copper_axe",
        "iron_axe",
        "diamond_axe",
        "netherite_axe",
    ],
    &[
        "wooden_shovel",
        "golden_shovel",
        "stone_shovel",
        "copper_shovel",
        "iron_shovel",
        "diamond_shovel",
        "netherite_shovel",
    ],
    &[
        "wooden_hoe",
        "golden_hoe",
        "stone_hoe",
        "copper_hoe",
        "iron_hoe",
        "diamond_hoe",
        "netherite_hoe",
    ],
    &["wooden_sword"],
    &[SHEARS],
];
const SHEARS: &str = "shears";
/// Blocks that shears harvest beyond their own rules (Jade's default shears tier).
const SHEARS_EXTRA: &[&str] = &["minecraft:tripwire"];

/// The tool icons of a block and the mark after them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tools {
    pub items: Vec<ItemKey>,
    /// Some(true) ✔, Some(false) ✕, None no mark (the block needs no tool).
    pub mark: Option<bool>,
}

/// The last block asked about and its tools: the answer needs some forty calls to the game, and
/// the box is drawn each frame.
static LAST: Mutex<Option<(BlockState, Vec<ItemKey>)>> = Mutex::new(None);

/// Whether a kind of tool is looked at for a block at all. Jade skips a block that breaks at once
/// and needs no tool (a flower, a torch) for every kind but shears; it skips a block that can't be
/// broken (bedrock) for all.
fn tried(shears: bool, requires_tool: bool, destroy_speed: f32) -> bool {
    destroy_speed >= 0.0 && (shears || requires_tool || destroy_speed > 0.0)
}

/// Jade's mark: only for a block that needs a tool, ✔ when the tool in the hand is right.
fn mark(requires_tool: bool, held_ok: bool) -> Option<bool> {
    requires_tool.then_some(held_ok)
}

/// The tools of the block in `state` (id `id`), or None in creative or spectator mode.
pub fn tools(host: &dyn ClientHost, state: BlockState, id: &str) -> Option<Tools> {
    let player = host.local_player()?;
    if player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true) {
        return None;
    }
    let states = host.block_states();
    let requires = states.requires_correct_tool(state) == Some(true);
    let items = {
        let mut last = crate::lock(&LAST);
        match last.as_ref().filter(|(s, _)| *s == state) {
            Some((_, items)) => items.clone(),
            None => {
                let destroy = states.destroy_speed(state).unwrap_or(0.0);
                let items = find(host, state, id, requires, destroy);
                *last = Some((state, items.clone()));
                items
            }
        }
    };
    let held_ok = host
        .living(player.entity())
        .and_then(|l| l.hand_item(host, Hand::Main))
        .and_then(|stack| states.is_correct_tool_for_drops(state, &stack))
        .unwrap_or(false);
    Some(Tools {
        mark: mark(requires, held_ok).filter(|_| !items.is_empty()),
        items,
    })
}

/// For each kind of tool, the lowest tier that is correct for the block's drops.
fn find(
    host: &dyn ClientHost,
    state: BlockState,
    id: &str,
    requires: bool,
    destroy: f32,
) -> Vec<ItemKey> {
    let states = host.block_states();
    KINDS
        .iter()
        .filter(|tiers| tried(tiers[0] == SHEARS, requires, destroy))
        .filter_map(|tiers| {
            tiers.iter().find_map(|tier| {
                let item = item_key(host, &format!("minecraft:{tier}"))?;
                let extra = *tier == SHEARS && SHEARS_EXTRA.contains(&id);
                let ok = extra
                    || states.is_correct_tool_for_drops(state, &ItemStack::of(item)) == Some(true);
                ok.then_some(item)
            })
        })
        .collect()
}

/// Jade's harvest tools: a 5 px gap, then 10 px for each tool.
const TOOL: f32 = 10.0;
pub fn tools_room(tools: usize) -> f32 {
    5.0 + tools as f32 * TOOL
}

/// Draws the harvest tools at the end of the name line as Jade does: each icon at 3/4 size, a
/// little above the line, and the ✔ or ✕ at 3/4 size over the last icon's lower corner. `at`
/// takes a distance from the box's right inner edge, a height from the name line's top and a
/// width (for a mirrored box), and gives the place on the screen.
pub fn draw(
    draw: &mut dyn DrawContext,
    tools: &Tools,
    at: impl Fn(f32, f32, f32) -> [f32; 2],
    scale: f32,
) {
    let n = tools.items.len() as f32;
    for (i, item) in tools.items.iter().enumerate() {
        // Jade's item element: size 10, drawn 12 px wide from 1 px to the left, 3 px up.
        draw.item(
            *item,
            at((n - i as f32) * TOOL + 1.0, -3.0, 12.0),
            12.0 * scale,
        );
    }
    if let Some(ok) = tools.mark {
        let (text, role) = if ok {
            ("\u{2714}", Role::Good)
        } else {
            ("\u{2715}", Role::Bad)
        };
        let mut mark = crate::draw::Painter::new(at(3.0, 3.0, 5.0), 0.75 * scale);
        mark.text(text, [0.0, 0.0], role.colour(), true);
        mark.finish(draw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harvest_tools_widen_the_name_line() {
        assert_eq!(tools_room(1), 15.0, "a 5 px gap and one tool");
        assert_eq!(tools_room(2), 25.0, "a hoe and shears for leaves");
    }

    #[test]
    fn tools_are_looked_for_as_in_jade() {
        assert!(tried(false, false, 0.5), "dirt: a shovel");
        assert!(tried(false, true, 1.5), "stone: a pickaxe");
        assert!(
            !tried(false, false, 0.0),
            "a flower breaks at once: no tool"
        );
        assert!(
            tried(true, false, 0.0),
            "but shears are looked for (tripwire)"
        );
        assert!(!tried(false, true, -1.0), "bedrock: nothing");
        assert!(!tried(true, false, -1.0));
    }

    #[test]
    fn the_mark_is_only_for_blocks_that_need_a_tool() {
        assert_eq!(mark(true, true), Some(true), "stone with a pickaxe: ✔");
        assert_eq!(mark(true, false), Some(false), "stone by hand: ✕");
        assert_eq!(mark(false, false), None, "dirt by hand: no mark");
    }

    #[test]
    fn every_kind_starts_at_its_lowest_tier() {
        assert!(KINDS.iter().all(|tiers| !tiers.is_empty()));
        assert_eq!(KINDS[0][0], "wooden_pickaxe");
        assert_eq!(KINDS.last().map(|k| k[0]), Some(SHEARS));
    }
}
