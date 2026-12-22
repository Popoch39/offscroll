//! Prints the frame data of every fighter: `cargo run -p content --example frame_data`.

use std::path::Path;
use std::process::ExitCode;

use sim::data::{EventKind, HitKind, HitboxDef, MoveDef, MoveKind, When};
use sim::knockback::{ShieldClass, shieldstun};

/// Frames the attacker acts before (or after, when negative) the defender, if the first active frame is blocked.
/// Aerials are counted as landing right after the hit.
fn shield_advantage(mv: &MoveDef, h: &HitboxDef) -> i32 {
    let class = match mv.kind {
        MoveKind::Smash => ShieldClass::Smash,
        MoveKind::Aerial => ShieldClass::Aerial,
        _ => ShieldClass::Normal,
    };
    let stun = i32::from(shieldstun(h.hit.damage, class, h.hit.shieldstun));
    let lag = if mv.kind == MoveKind::Aerial { mv.landing_lag } else { mv.total - h.frames.0 };
    stun - i32::from(lag)
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let content = match content::load(&root) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    for (def, look) in content.game.fighters.iter().zip(&content.fighters) {
        println!("\n{}, {} (weight {})", def.name, look.title, def.attributes.weight);
        println!(
            "{:<18} {:>5} {:>7} {:>6} {:>5} {:>6} {:>6} {:>5} {:>8} {:>7}",
            "move", "total", "active", "damage", "angle", "growth", "base", "land", "autoc.", "shield"
        );
        for mv in &def.moves {
            let rows: Vec<_> = mv.hitboxes.iter().collect();
            let land = if mv.landing_lag > 0 { mv.landing_lag.to_string() } else { "-".to_owned() };
            let auto = if mv.kind == MoveKind::Aerial {
                format!("{}/{}", mv.autocancel.0 - 1, mv.autocancel.1)
            } else {
                "-".to_owned()
            };
            if rows.is_empty() {
                let first = mv.events.iter().find(|e| {
                    matches!(
                        e.kind,
                        EventKind::Projectile { .. } | EventKind::Counter { .. } | EventKind::Reflect { .. }
                    )
                });
                let out = first.map_or("-".to_owned(), |e| e.frame.to_string());
                println!("{:<18} {:>5} {:>7} {:>46}", mv.name, mv.total, out, land);
            }
            for (i, h) in rows.iter().enumerate() {
                let name = if i == 0 { mv.name.as_str() } else { "" };
                let release = mv.events.iter().find(|e| matches!(e.kind, EventKind::Release)).map(|e| e.frame);
                let active = match release {
                    Some(frame) => format!("{frame}"),
                    None => {
                        let state = match h.when {
                            When::Any => "",
                            When::Ground => " g",
                            When::Air => " a",
                        };
                        format!("{}-{}{state}", h.frames.0, h.frames.1)
                    }
                };
                let on_shield = match (h.kind, mv.kind) {
                    (HitKind::Grab, _) | (_, MoveKind::Throw | MoveKind::Pummel) => "-".to_owned(),
                    _ => shield_advantage(mv, h).to_string(),
                };
                println!(
                    "{:<18} {:>5} {:>7} {:>6} {:>5} {:>6} {:>6} {:>5} {:>8} {:>7}",
                    name, mv.total, active, h.hit.damage, h.hit.angle, h.hit.growth, h.hit.base, land, auto, on_shield
                );
            }
        }
        for (i, p) in def.projectiles.iter().enumerate() {
            println!(
                "projectile {i:<7} {:>5} {:>7} {:>6} {:>5} {:>6} {:>6}",
                p.lifetime, p.delay, p.hit.damage, p.hit.angle, p.hit.growth, p.hit.base
            );
        }
    }
    ExitCode::SUCCESS
}
