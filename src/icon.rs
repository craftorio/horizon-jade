//! A block's icon, as the original Jade picks it (`BlockAccessorClientHandler.getIcon`): the item that
//! pick-block takes, else the block's item, then the providers' overrides (`CropProgressProvider`: wheat
//! shows wheat, beetroots a beetroot).
//!
//! The mod API has the block's item (`Block.asItem`) but not its pick-block item. A block with no item
//! of its own (a crop, a potted plant, a modded bush with `"item": false`) has air there and had no
//! icon. For those the icon is found by name: the item that plants the block (`item_block`), else the
//! first item that exists among the names a crop's seed or produce usually has.
//!
//! Craftorio fork: an item counts only when it has an item model (`assets/<ns>/items/<path>.json`), so the icon is
//! never the missing-texture square. A mod block that stands in for a vanilla one (Lootr's `lootr_chest`) shows the
//! item of the block it replaces (`minecraft:chest`). With none of these, no icon is drawn.
use crate::kit::lang::item_key;
use mod_api::{BlockKey, ClientHost, Identifier, ItemKey, PackType};
use std::collections::HashMap;
use std::sync::Mutex;

/// Jade's `CropProgressProvider` icons: the produce, not the seed.
fn override_of(id: &str) -> Option<&'static str> {
    match id {
        "minecraft:wheat" => Some("minecraft:wheat"),
        "minecraft:beetroots" => Some("minecraft:beetroot"),
        _ => None,
    }
}

/// Words that a block's name has around its plant's name: `budding_tomatoes`, `potted_poppy`,
/// `coffee_bush_top`, `attached_melon_stem`, `kelp_plant`.
const PREFIXES: &[&str] = &[
    "budding_",
    "potted_",
    "attached_",
    "small_",
    "tall_",
    "wall_",
];
const SUFFIXES: &[&str] = &[
    "_top", "_bush", "_crop", "_stem", "_plant", "_sapling", "_vine", "_vines",
];
/// The item names a plant's item usually has, in the order tried: its seed first, as pick-block
/// takes, then its produce.
const ITEM_FORMS: &[&str] = &["{}_seeds", "{}_seed", "{}_beans", "{}", "{}_bucket"];

/// `tomatoes` → `tomato`, `cabbages` → `cabbage`, `berries` → `berry`; None when it is not plural.
fn singular(word: &str) -> Option<String> {
    if let Some(stem) = word.strip_suffix("ies") {
        return Some(format!("{stem}y"));
    }
    if let Some(stem) = word.strip_suffix("oes") {
        return Some(format!("{stem}o"));
    }
    let stem = word.strip_suffix('s')?;
    (!stem.ends_with('s')).then(|| stem.to_owned())
}

/// The plant names in a block's path, the whole path first: `budding_tomatoes` gives
/// `budding_tomatoes`, `budding_tomato`, `tomatoes`, `tomato`.
fn stems(path: &str) -> Vec<String> {
    let mut bare = vec![path.to_owned()];
    let mut i = 0;
    while i < bare.len() {
        let word = bare[i].clone();
        for p in PREFIXES {
            if let Some(rest) = word.strip_prefix(p).filter(|r| !r.is_empty()) {
                bare.push(rest.to_owned());
            }
        }
        for s in SUFFIXES {
            if let Some(rest) = word.strip_suffix(s).filter(|r| !r.is_empty()) {
                bare.push(rest.to_owned());
            }
        }
        i += 1;
    }
    let mut out: Vec<String> = Vec::new();
    for word in bare {
        let single = singular(&word);
        for w in std::iter::once(word).chain(single) {
            if !out.contains(&w) {
                out.push(w);
            }
        }
    }
    out
}

/// The item ids that may be the icon of block `id` (`ns:path`), best first.
pub fn candidates(id: &str) -> Vec<String> {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let mut out = Vec::new();
    for stem in stems(path) {
        for form in ITEM_FORMS {
            let item = format!("{ns}:{}", form.replace("{}", &stem));
            if !out.contains(&item) {
                out.push(item);
            }
        }
    }
    out
}

/// The vanilla items that a mod block standing in for a vanilla one may show, best first: the path without its
/// first word, each shorter tail, and each with `_box`. `lootr:lootr_trapped_chest` gives `minecraft:trapped_chest`,
/// `minecraft:trapped_chest_box`, `minecraft:chest` and `minecraft:chest_box`; `lootr:lootr_shulker` gives
/// `minecraft:shulker_box`.
pub fn replaced(id: &str) -> Vec<String> {
    let Some((_, path)) = id.split_once(':') else {
        return Vec::new();
    };
    let words: Vec<&str> = path.split('_').collect();
    let mut out = Vec::new();
    for start in 1..words.len() {
        let tail = words[start..].join("_");
        out.push(format!("minecraft:{tail}"));
        out.push(format!("minecraft:{tail}_box"));
    }
    out
}

/// Whether the item models of the client's resources can be read: they can when vanilla's stone is found. When they
/// cannot, every item counts as having a model, as before.
const PROBE: &str = "minecraft:stone";

/// Whether item `id` has an item model, by id, read once.
static MODELS: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

fn model_file(host: &dyn ClientHost, id: &str) -> bool {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    Identifier::parse(&format!("{ns}:items/{path}.json"))
        .ok()
        .and_then(|file| host.resource(PackType::ClientResources, &file))
        .is_some()
}

/// Whether `item` has an item model: a missing one draws the missing-texture square.
fn has_model(host: &dyn ClientHost, item: ItemKey) -> bool {
    let id = item.id(host);
    let mut models = MODELS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let models = models.get_or_insert_with(HashMap::new);
    if !*models
        .entry(PROBE.to_owned())
        .or_insert_with(|| model_file(host, PROBE))
    {
        return true;
    }
    *models
        .entry(id.clone())
        .or_insert_with(|| model_file(host, &id))
}

/// Item `id` when it exists and has a model.
fn drawable(host: &dyn ClientHost, id: &str) -> Option<ItemKey> {
    item_key(host, id).filter(|item| has_model(host, *item))
}

/// The icon of `block` (id `id`), or None when no item fits.
pub fn block_icon(host: &dyn ClientHost, block: BlockKey, id: &str) -> Option<ItemKey> {
    if let Some(item) = override_of(id).and_then(|i| drawable(host, i)) {
        return Some(item);
    }
    let air = item_key(host, "minecraft:air");
    if let Some(item) = host
        .block_item(block)
        .filter(|i| Some(*i) != air && has_model(host, *i))
    {
        return Some(item);
    }
    let found: Vec<ItemKey> = candidates(id)
        .iter()
        .filter_map(|c| drawable(host, c))
        .collect();
    // The item that plants this very block (`tomato_seeds` for `budding_tomatoes`), else the first.
    let planted = found
        .iter()
        .find(|item| host.item_block(**item) == Some(block))
        .or(found.first())
        .copied();
    planted.or_else(|| replaced(id).iter().find_map(|c| drawable(host, c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plurals_become_one() {
        assert_eq!(singular("tomatoes").as_deref(), Some("tomato"));
        assert_eq!(singular("cabbages").as_deref(), Some("cabbage"));
        assert_eq!(singular("berries").as_deref(), Some("berry"));
        assert_eq!(singular("grass"), None);
        assert_eq!(singular("rice"), None);
    }

    #[test]
    fn a_budding_crop_finds_its_seed_first() {
        let c = candidates("gourmets_delight:budding_tomatoes");
        let seeds = c
            .iter()
            .position(|i| i == "gourmets_delight:tomato_seeds")
            .unwrap();
        let tomato = c
            .iter()
            .position(|i| i == "gourmets_delight:tomato")
            .unwrap();
        assert!(seeds < tomato);
        assert!(
            candidates("gourmets_delight:tomatoes")
                .contains(&"gourmets_delight:tomato_seeds".into())
        );
        assert!(candidates("gourmets_delight:onions").contains(&"gourmets_delight:onion".into()));
        assert!(
            candidates("gourmets_delight:cabbages")
                .contains(&"gourmets_delight:cabbage_seeds".into())
        );
        assert!(
            candidates("gourmets_delight:rice_panicles")
                .contains(&"gourmets_delight:rice_panicle".into())
        );
    }

    #[test]
    fn bushes_and_pots_find_their_plant() {
        let coffee = candidates("gourmets_respite:coffee_bush_top");
        let beans = coffee
            .iter()
            .position(|i| i == "gourmets_respite:coffee_beans")
            .unwrap();
        let drink = coffee
            .iter()
            .position(|i| i == "gourmets_respite:coffee")
            .unwrap();
        assert!(beans < drink, "the beans, not the drink");
        assert!(
            candidates("gourmets_respite:small_tea_bush")
                .contains(&"gourmets_respite:tea_seeds".into())
        );
        assert!(candidates("minecraft:potted_poppy").contains(&"minecraft:poppy".into()));
        assert!(
            candidates("minecraft:attached_melon_stem").contains(&"minecraft:melon_seeds".into())
        );
        assert!(candidates("minecraft:water").contains(&"minecraft:water_bucket".into()));
    }

    #[test]
    fn a_stand_in_block_finds_the_block_it_replaces() {
        let chest = replaced("lootr:lootr_chest");
        assert_eq!(chest.first().map(String::as_str), Some("minecraft:chest"));
        let trapped = replaced("lootr:lootr_trapped_chest");
        assert_eq!(trapped[0], "minecraft:trapped_chest");
        assert!(trapped.contains(&"minecraft:chest".into()));
        assert!(replaced("lootr:lootr_shulker").contains(&"minecraft:shulker_box".into()));
        assert_eq!(replaced("lootr:lootr_barrel")[0], "minecraft:barrel");
        assert!(replaced("mymod:single").is_empty());
        assert!(replaced("plain").is_empty());
    }

    #[test]
    fn jade_shows_the_produce_of_wheat_and_beetroots() {
        assert_eq!(override_of("minecraft:wheat"), Some("minecraft:wheat"));
        assert_eq!(
            override_of("minecraft:beetroots"),
            Some("minecraft:beetroot")
        );
        assert_eq!(override_of("minecraft:carrots"), None);
    }
}
