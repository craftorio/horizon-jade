//! Client side: builds the tooltip for the crosshair's target (`entity.rs` for an entity,
//! `draw.rs` draws it).
use crate::draw::shown_items;
use crate::payloads::BLOCK_INFO;
use crate::settings::{self as s, Role};
use crate::text::*;
use crate::{MINING, TICKS, lock};
#[allow(unused_imports)]
use mod_api::prelude::*;
use mod_api::{BlockState, ClientHost, CrosshairTarget, Hand, HostBlockStates, ItemKey, ItemStack};
use std::sync::atomic::Ordering;

/// The mining bar shows while the last mining prediction is at most this many ticks old.
const MINING_FRESH: u32 = 4;

/// Vanilla crops whose `age` property is growth. Any modded block with an `age` property also
/// counts; vanilla's other `age` blocks (fire, cactus, sugar cane, kelp, bamboo…) use it as an
/// internal counter.
const VANILLA_CROPS: &[&str] = &[
    "wheat",
    "carrots",
    "potatoes",
    "beetroots",
    "melon_stem",
    "pumpkin_stem",
    "cocoa",
    "nether_wart",
    "sweet_berry_bush",
    "torchflower_crop",
    "pitcher_crop",
];

/// What the overlay shows: an optional icon, lines of text, a row of items (container
/// contents, an item frame's item), a villager's trades and an optional progress bar (mining).
pub struct Tooltip {
    pub(crate) icon: Option<ItemStack>,
    pub(crate) lines: Vec<(String, Role)>,
    /// A mob's health and most, drawn as the HUD's hearts under the title.
    pub(crate) hearts: Option<(f32, f32)>,
    pub(crate) items: Vec<(ItemKey, i32)>,
    /// Container items past those shown, said in a last "+N" cell.
    pub(crate) more: usize,
    pub(crate) trades: Vec<Trade>,
    pub(crate) bar: Option<f32>,
    /// The tools that harvest a block, at the end of the name line (`harvest.rs`).
    pub(crate) tools: Option<crate::harvest::Tools>,
}

/// One trade row: its costs (one or two), its result, and whether it is out of stock.
pub struct Trade {
    pub(crate) costs: Vec<(ItemKey, i32)>,
    pub(crate) result: (ItemKey, i32),
    pub(crate) out: bool,
}
/// The tooltip for what the crosshair is on, or None when it's on nothing.
pub fn look(host: &dyn ClientHost) -> Option<Tooltip> {
    match host.crosshair_target()? {
        CrosshairTarget::Block { pos, state, .. } => {
            let (pos, state) = crate::look::whole(host, [pos.x, pos.y, pos.z], state);
            look_block(host, pos, state)
        }
        CrosshairTarget::Entity { entity, .. } => crate::entity::look(host, entity),
        _ => None,
    }
}

pub(crate) use crate::kit::lang::item_key;

/// Ends a box with its mod's name, as the original Jade does for every block and entity:
/// "Minecraft" for the game's own things too (Craftorio fork: the box of plain dirt or sand was
/// a name alone and was not shown, so only some blocks had a box).
pub(crate) fn add_mod_line(lines: &mut Vec<(String, Role)>, namespace: &str, on: bool) {
    if on {
        lines.push((words(namespace), Role::Mod));
    }
}

/// Whether to warn that the block will drop nothing: only while it is being mined, with the
/// tool really in the hand then (Hands may have swapped the hotbar's best tool in on the first
/// hit, so the item held before the hit says nothing; "needs the right tool" over plain stone
/// went stale that way: seen in the game). A tool that can harvest says nothing.
fn wrong_tool(mining: bool, needs_tool: bool, held_ok: bool) -> bool {
    mining && needs_tool && !held_ok
}

fn look_block(host: &dyn ClientHost, pos: [i32; 3], state: BlockState) -> Option<Tooltip> {
    let block = state.block();
    let id = block.id(host);
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", &id));
    let (name, own) = crate::look::name(host, &id, state).unzip();
    let mut lines = vec![(
        name.unwrap_or_else(|| id_name(host, "block", &id)),
        Role::Title,
    )];
    let mut items = Vec::new();
    let mut more = 0;
    let states = host.block_states();
    let text_of =
        |name: &str| -> Option<String> { Some(state.property(&states, name).ok()??.to_owned()) };
    let number_of = |name: &str| -> Option<(u32, u32)> {
        let value: u32 = text_of(name)?.parse().ok()?;
        let max = states
            .definition(block)?
            .into_iter()
            .find(|p| p.name == name)?
            .values
            .iter()
            .filter_map(|v| v.parse::<u32>().ok())
            .max()?;
        Some((value, max))
    };
    let mut push = |key: &str, args: &[&str], role: Role| lines.push((tr(host, key, args), role));

    // Crop growth, as Jade's "Growth: 57%" / "Mature".
    if s::on(host, s::GROWTH)
        && (namespace != "minecraft" || VANILLA_CROPS.contains(&path))
        && let Some((age, max)) = number_of("age")
        && max > 0
    {
        if age >= max {
            push("jade.mature", &[], Role::Good);
        } else {
            push(
                "jade.growth",
                &[&format!("{}%", age * 100 / max)],
                Role::Info,
            );
        }
    }

    // Block state details: levels, redstone, note blocks…
    if s::on(host, s::BLOCK_STATES) {
        let level = |value: u32, max: u32| (format!("{value} / {max}"), value >= max);
        let mut lvl = |key: &str, prop: &str| {
            if let Some((value, max)) = number_of(prop) {
                let (text, full) = level(value, max);
                push(key, &[&text], if full { Role::Good } else { Role::Info });
            }
        };
        match path {
            "beehive" | "bee_nest" => lvl("jade.honey", "honey_level"),
            "composter" => lvl("jade.compost", "level"),
            "respawn_anchor" => lvl("jade.charges", "charges"),
            "farmland" => lvl("jade.moisture", "moisture"),
            "turtle_egg" | "sniffer_egg" => lvl("jade.hatch", "hatch"),
            "redstone_wire"
            | "daylight_detector"
            | "target"
            | "sculk_sensor"
            | "calibrated_sculk_sensor"
            | "weighted_pressure_plate" => {
                if let Some((power, _)) = number_of("power") {
                    push("jade.power", &[&power.to_string()], Role::Info);
                }
            }
            "repeater" => {
                if let Some(delay) = text_of("delay") {
                    push("jade.delay", &[&delay], Role::Info);
                }
            }
            "comparator" => {
                if let Some(mode) = text_of("mode") {
                    push(&format!("jade.comparator.{mode}"), &[], Role::Info);
                }
            }
            "lever" => {
                let on = text_of("powered").as_deref() == Some("true");
                push(
                    if on { "jade.on" } else { "jade.off" },
                    &[],
                    if on { Role::Good } else { Role::Bad },
                );
            }
            "note_block" => {
                if let Some((note, _)) = number_of("note") {
                    let instrument = text_of("instrument").map(|i| words(&i)).unwrap_or_default();
                    let text = format!("{} ({note}) \u{2013} {instrument}", note_name(note));
                    push("jade.note", &[&text], Role::Info);
                }
            }
            "cake" => {
                if let Some((bites, max)) = number_of("bites") {
                    let left = (max + 1 - bites).to_string();
                    push("jade.slices", &[&left, &(max + 1).to_string()], Role::Info);
                }
            }
            _ => {}
        }
    }

    // Server-side block entity data.
    if let Some(info) = lock(&BLOCK_INFO)
        .as_ref()
        .filter(|i| [i.x, i.y, i.z] == pos)
    {
        if s::on(host, s::WORK) {
            if let Some(f) = info.cooking {
                push("jade.cooking", &[&percent(f)], Role::Info);
            }
            if let Some(f) = info.brewing {
                push("jade.brewing", &[&percent(f)], Role::Info);
            }
        }
        if s::on(host, s::BLOCK_STATES) {
            if let Some(mob) = &info.spawner {
                push("jade.spawner", &[&id_name(host, "entity", mob)], Role::Info);
            }
            if let Some(bees) = info.bees {
                push("jade.bees", &[&bees.to_string()], Role::Info);
            }
            if let Some(record) = &info.record {
                let (ns, disc) = record.split_once(':').unwrap_or(("minecraft", record));
                let song = disc.strip_prefix("music_disc_").unwrap_or(disc);
                let name = translated(host, &format!("jukebox_song.{ns}.{song}"), song);
                push("jade.record", &[&name], Role::Info);
            }
        }
        if s::on(host, s::CONTAINERS) {
            if info.loot {
                push("jade.loot", &[], Role::Info);
            }
            items = info
                .items
                .iter()
                .filter_map(|i| Some((item_key(host, &i.id)?, i.count)))
                .collect();
            let (shown, rest) = shown_items(items.len());
            items.truncate(shown);
            more = rest;
        }
    }

    let now = TICKS.load(Ordering::Relaxed);
    let mining = lock(&MINING)
        .filter(|(at, progress, seen)| {
            *at == pos && *progress > 0.0 && now.wrapping_sub(*seen) <= MINING_FRESH
        })
        .map(|(_, progress, _)| progress.min(1.0));

    // Harvestability, for blocks that drop nothing without the right tool.
    if s::on(host, s::HARVEST) {
        let needs_tool = states.requires_correct_tool(state) == Some(true);
        let held_ok = host
            .local_player()
            .and_then(|p| host.living(p.entity()))
            .and_then(|l| l.hand_item(host, Hand::Main))
            .and_then(|stack| states.is_correct_tool_for_drops(state, &stack))
            .unwrap_or(false);
        if wrong_tool(mining.is_some(), needs_tool, held_ok) {
            push("jade.wrong_tool", &[], Role::Bad);
        }
    }
    let tools = s::on(host, s::HARVEST)
        .then(|| crate::harvest::tools(host, state, &id))
        .flatten();
    add_mod_line(&mut lines, namespace, s::on(host, s::MOD_NAME));
    let bar = mining.filter(|_| s::on(host, s::MINING));

    // Every block has a box, as in the original Jade.
    Some(Tooltip {
        icon: crate::icon::block_icon(host, block, &id)
            .map(|item| crate::look::icon(item, own.as_ref())),
        lines,
        hearts: None,
        items,
        more,
        trades: Vec::new(),
        bar,
        tools,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_dirt_has_its_name_and_its_mod() {
        let line = |text: &str, role| (text.to_owned(), role);
        let mut lines = vec![line("Dirt", Role::Title)];
        add_mod_line(&mut lines, "minecraft", true);
        assert_eq!(
            lines,
            [line("Dirt", Role::Title), line("Minecraft", Role::Mod)]
        );
        let mut lines = vec![line("Copper Barrel", Role::Title)];
        add_mod_line(&mut lines, "craftorio_barrels", true);
        assert_eq!(lines[1], line("Craftorio Barrels", Role::Mod));
        let mut lines = vec![line("Dirt", Role::Title)];
        add_mod_line(&mut lines, "minecraft", false);
        assert_eq!(
            lines.len(),
            1,
            "the mod's name is turned off in the settings"
        );
    }

    #[test]
    fn the_tool_warning_follows_the_tool_really_used() {
        assert!(
            !wrong_tool(false, true, false),
            "looking is not mining: Hands may still swap"
        );
        assert!(wrong_tool(true, true, false), "mining stone by hand");
        assert!(!wrong_tool(true, true, true), "the pickaxe Hands brought");
        assert!(!wrong_tool(true, false, false), "dirt needs no tool");
    }

    #[test]
    fn trades_are_capped_in_their_order() {
        assert_eq!(crate::payloads::capped(1..=10), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(crate::payloads::capped(vec![7, 8]), vec![7, 8]);
    }
}
