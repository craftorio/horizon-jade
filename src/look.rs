//! The look of a block that is in its state (Craftorio fork). A mod's block may look different in each value of a property,
//! as a statue of many animals. Two conventions, for any mod:
//!
//! - A translation `block.<ns>.<path>.<property>.<value>` is the name of the block in that state. Its icon is the block's item
//!   with that property in `minecraft:block_state`.
//! - The block tag `c:upper_halves` marks a block that is only the upper half of the one below: the box is about that one.

use mod_api::{BlockState, ClientHost, Compound, HostBlockStates, ItemKey, ItemStack, Tag};
#[allow(unused_imports)]
use mod_api::prelude::*;

const UPPER_HALF: &str = "c:upper_halves";

/// The block that the box is about, and its place: for an upper half, the block below.
pub fn whole(host: &dyn ClientHost, pos: [i32; 3], state: BlockState) -> ([i32; 3], BlockState) {
    let below = || {
        host.block_in_tag(state.block(), UPPER_HALF).filter(|upper| *upper)?;
        let level = host.local_player()?.level(host)?;
        let pos = [pos[0], pos[1] - 1, pos[2]];
        Some((pos, level.block_state(host, pos)?))
    };
    below().unwrap_or((pos, state))
}

/// The translation key of a block's name in one value of a property.
fn key(id: &str, property: &str, value: &str) -> String {
    format!("block.{}.{property}.{value}", id.replace(':', "."))
}

/// The name of a block in its state, and the property and value that give it.
pub fn name(host: &dyn ClientHost, id: &str, state: BlockState) -> Option<(String, [String; 2])> {
    let states = host.block_states();
    states.definition(state.block())?.into_iter().find_map(|property| {
        let value = state.property(&states, &property.name).ok()??.to_owned();
        let name = host.translate(&key(id, &property.name, &value))?;
        Some((name, [property.name.to_string(), value]))
    })
}

/// The icon of a block: its item, with the property that gives the block its look.
pub fn icon(item: ItemKey, look: Option<&[String; 2]>) -> ItemStack {
    let mut stack = ItemStack::of(item);
    if let Some([property, value]) = look {
        let mut state = Compound::new();
        state.insert(property.as_str().into(), Tag::String(value.as_str().into()));
        let mut all = Compound::new();
        all.insert("minecraft:block_state".into(), Tag::Compound(state));
        // an item that takes no such component keeps its usual icon
        let _ = stack.apply_components(&all);
    }
    stack
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_state_has_its_own_name() {
        assert_eq!(super::key("mymod:statue", "animal", "pig"), "block.mymod.statue.animal.pig");
    }
}
