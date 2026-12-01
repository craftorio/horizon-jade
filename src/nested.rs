//! A block that keeps itself as an item (Craftorio fork). A placed backpack (Sophisticated Backpacks and
//! our Craftorio Backpacks) is a block entity with one slot, and that slot holds the backpack's own item;
//! the backpack's contents ride in that item. Jade showed the backpack's icon as its contents. As the
//! original Jade does with Sophisticated's own provider, the box shows what is inside it.
//!
//! The item's contents are read from the two places mods keep them:
//! - `minecraft:custom_data` → `inventory` → `Items` (Sophisticated Core: `{Slot, id, count}`);
//! - `minecraft:container` (vanilla shulker boxes: `[{slot, item: {id, count}}]`).
use mod_api::{Compound, Tag};

fn get<'a>(data: &'a Compound, key: &str) -> Option<&'a Tag> {
    data.get(&key.into())
}

fn compound<'a>(data: &'a Compound, key: &str) -> Option<&'a Compound> {
    match get(data, key)? {
        Tag::Compound(c) => Some(c),
        _ => None,
    }
}

fn list<'a>(data: &'a Compound, key: &str) -> &'a [Tag] {
    match get(data, key) {
        Some(Tag::List(items)) => items,
        _ => &[],
    }
}

fn compounds(tags: &[Tag]) -> impl Iterator<Item = &Compound> {
    tags.iter().filter_map(|t| match t {
        Tag::Compound(c) => Some(c),
        _ => None,
    })
}

fn id_of(stack: &Compound) -> Option<String> {
    match get(stack, "id")? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// The stacks inside item stack `stack` (its NBT), in the `{id, count}` form of a container's `Items`.
fn inner_stacks(stack: &Compound) -> Vec<Tag> {
    let Some(components) = compound(stack, "components") else {
        return Vec::new();
    };
    let sophisticated = compound(components, "minecraft:custom_data")
        .and_then(|c| compound(c, "inventory"))
        .map(|inv| list(inv, "Items"))
        .unwrap_or(&[]);
    let vanilla =
        compounds(list(components, "minecraft:container")).filter_map(|e| compound(e, "item"));
    compounds(sophisticated)
        .chain(vanilla)
        .map(|c| Tag::Compound(c.clone()))
        .collect()
}

/// The block entity data `data` of block `block` (its id) with its own item opened: `Items` replaced by
/// the stacks inside that item. None when the block holds anything else.
pub fn opened(block: &str, data: &Compound) -> Option<Compound> {
    let [Tag::Compound(only)] = list(data, "Items") else {
        return None;
    };
    if id_of(only).as_deref() != Some(block) {
        return None;
    }
    let mut out = data.clone();
    out.insert("Items".into(), Tag::List(inner_stacks(only)));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(id: &str, count: i32) -> Compound {
        let mut c = Compound::new();
        c.insert("id".into(), Tag::String(id.into()));
        c.insert("count".into(), Tag::Int(count));
        c
    }

    fn with(key: &str, value: Tag) -> Compound {
        let mut c = Compound::new();
        c.insert(key.into(), value);
        c
    }

    fn holding(item: Compound) -> Compound {
        with("Items", Tag::List(vec![Tag::Compound(item)]))
    }

    #[test]
    fn a_placed_backpack_shows_what_is_inside_it() {
        let inside = Tag::List(vec![
            Tag::Compound(stack("minecraft:dirt", 300)),
            Tag::Compound(stack("minecraft:apple", 2)),
        ]);
        let custom = with("inventory", Tag::Compound(with("Items", inside)));
        let mut backpack = stack("craftorio_backpacks:backpack", 1);
        backpack.insert(
            "components".into(),
            Tag::Compound(with("minecraft:custom_data", Tag::Compound(custom))),
        );
        let data = opened("craftorio_backpacks:backpack", &holding(backpack)).unwrap();
        assert_eq!(list(&data, "Items").len(), 2);
    }

    #[test]
    fn a_shulker_box_item_opens_too() {
        let entry = with("item", Tag::Compound(stack("minecraft:stone", 64)));
        let components = with("minecraft:container", Tag::List(vec![Tag::Compound(entry)]));
        let mut shulker = stack("minecraft:shulker_box", 1);
        shulker.insert("components".into(), Tag::Compound(components));
        let data = opened("minecraft:shulker_box", &holding(shulker)).unwrap();
        assert_eq!(
            id_of(compounds(list(&data, "Items")).next().unwrap()).as_deref(),
            Some("minecraft:stone")
        );
    }

    #[test]
    fn other_containers_stay_as_they_are() {
        let chest = holding(stack("minecraft:diamond", 3));
        assert!(
            opened("minecraft:chest", &chest).is_none(),
            "a chest with one other item"
        );
        let mut two = chest.clone();
        two.insert(
            "Items".into(),
            Tag::List(vec![
                Tag::Compound(stack("minecraft:chest", 1)),
                Tag::Compound(stack("minecraft:chest", 1)),
            ]),
        );
        assert!(opened("minecraft:chest", &two).is_none());
    }
}
