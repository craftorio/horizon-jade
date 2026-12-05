//! The tooltip of an entity: its name, hearts and what the server says about it.
use crate::client::{Tooltip, Trade, item_key, mod_line};
use crate::lock;
use crate::payloads::ENTITY_INFO;
use crate::settings::{self as s, Role};
use crate::text::*;
#[allow(unused_imports)]
use mod_api::prelude::*;
use mod_api::{ClientHost, EntityRef};

pub fn look(host: &dyn ClientHost, entity: EntityRef) -> Option<Tooltip> {
    let name = entity.name(host).unwrap_or_default();
    let title = name.clone();
    let mut lines = vec![(name, Role::Title)];
    let mut items = Vec::new();
    let mut trades = Vec::new();
    let mut hearts = None;
    let info = lock(&ENTITY_INFO);
    if let Some(info) = info.as_ref().filter(|i| i.id.0 as u32 == entity.id()) {
        let mut push =
            |key: &str, args: &[&str], role: Role| lines.push((tr(host, key, args), role));
        if s::on(host, s::HEALTH)
            && let (Some(health), Some(max)) = (info.health, info.max_health)
        {
            hearts = Some((health, max));
        }
        if s::on(host, s::OWNER)
            && let Some(owner) = &info.owner
        {
            push("jade.owner", &[owner], Role::Info);
        }
        if s::on(host, s::MOUNTS) {
            if let Some(speed) = info.speed {
                push("jade.speed", &[&number(speed)], Role::Info);
            }
            if let Some(jump) = info.jump {
                push("jade.jump", &[&number(jump)], Role::Info);
            }
            if let Some(strength) = info.strength {
                push("jade.strength", &[&strength.to_string()], Role::Info);
            }
        }
        if s::on(host, s::ANIMALS) {
            match info.age {
                Some(age) if age < 0 => push("jade.grows_up", &[&duration(-age)], Role::Info),
                Some(age) if age > 0 => push("jade.breed_cooldown", &[&duration(age)], Role::Info),
                _ => {}
            }
            if info.in_love.is_some() {
                push("jade.in_love", &[], Role::Love);
            }
            if let Some(egg) = info.egg.filter(|t| *t > 0) {
                push("jade.next_egg", &[&duration(egg)], Role::Info);
            }
        }
        if s::on(host, s::VILLAGERS) {
            if let Some(profession) = &info.profession {
                let (ns, job) = profession
                    .split_once(':')
                    .unwrap_or(("minecraft", profession));
                let job = translated(host, &format!("entity.{ns}.villager.{job}"), job);
                let level = info
                    .villager_level
                    .map(|l| translated(host, &format!("merchant.level.{l}"), &l.to_string()))
                    .unwrap_or_default();
                // A villager with a job is already named after it: say the job once.
                if job == title {
                    push("jade.villager_level", &[&level], Role::Info);
                } else {
                    push("jade.villager", &[&job, &level], Role::Info);
                }
            }
            if let Some(time) = info.conversion {
                push("jade.curing", &[&duration(time)], Role::Good);
            }
        }
        if s::on(host, s::TRADES) {
            let key = |i: &crate::payloads::ItemCount| Some((item_key(host, &i.id)?, i.count));
            trades = info
                .trades
                .iter()
                .filter_map(|t| {
                    Some(Trade {
                        costs: t.costs.iter().map(key).collect::<Option<_>>()?,
                        result: key(&t.result)?,
                        out: t.out,
                    })
                })
                .collect();
        }
        if let Some(fuse) = info.fuse {
            push("jade.fuse", &[&number(fuse as f32 / 20.0)], Role::Bad);
        }
        if s::on(host, s::EFFECTS) {
            for effect in &info.effects {
                let name = id_name(host, "effect", &effect.id);
                let time = if effect.duration < 0 {
                    "\u{221E}".to_owned()
                } else {
                    duration(effect.duration)
                };
                let text = format!("{name} {} ({time})", roman(effect.amplifier));
                lines.push((text, Role::Info));
            }
        }
        if let Some(item) = &info.item
            && let Some(key) = item_key(host, &item.id)
        {
            items.push((key, item.count));
        }
        if s::on(host, s::MOD_NAME)
            && let Some((namespace, _)) = info.kind.split_once(':')
            && mod_line(namespace)
        {
            lines.push((words(namespace), Role::Mod));
        }
    }
    if lines.len() == 1 && lines[0].0.is_empty() && items.is_empty() {
        return None;
    }
    Some(Tooltip {
        icon: None,
        lines,
        hearts,
        items,
        more: 0,
        trades,
        bar: None,
    })
}
