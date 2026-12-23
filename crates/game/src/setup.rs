//! Turns the command line into a match, and loads what every mode needs.

use crate::app::Shared;
use crate::bout::{Driver, Plan};
use crate::cli::MatchOptions;
use crate::devices::Source;
use crate::lobby::PALETTES;
use crate::paths;
use crate::settings::PLAYERS;
use content::Content;
use input::KeyboardSeat;
use render::AtlasImage;
use sim::{Entrant, Rules};

pub fn load() -> Result<(Content, AtlasImage), String> {
    let root = paths::content_root().ok_or("cannot find the data and assets folders next to the game")?;
    let content = content::load(&root).map_err(|e| e.to_string())?;
    let image = AtlasImage::load(&content.atlas, &root.join("assets")).map_err(|e| e.to_string())?;
    Ok((content, image))
}

/// A number, or a title whatever its case.
fn find<'a>(name: &str, titles: impl Iterator<Item = &'a str> + Clone, what: &str) -> Result<u8, String> {
    let lower = name.to_lowercase();
    // "raft" is enough for "Drifting Raft", as long as nothing else has that word.
    let mut partial = titles.clone().enumerate().filter(|(_, t)| !name.is_empty() && t.to_lowercase().contains(&lower));
    let only = partial.next().filter(|_| partial.next().is_none()).map(|(i, _)| i);
    let known = titles.clone().position(|t| t.eq_ignore_ascii_case(name)).or(only);
    let number = name.parse().ok().filter(|n| *n < titles.clone().count());
    known.or(number).map(|i| i as u8).ok_or_else(|| {
        let all: Vec<&str> = titles.collect();
        format!("unknown {what} {name}: there are {}", all.join(", "))
    })
}

/// A number for each pigment, the same for every fighter that has it.
pub fn pigments(content: &Content) -> Vec<[u8; PALETTES as usize]> {
    let mut seen: Vec<draw::Pigment> = Vec::new();
    let mut number = |pigment| {
        seen.iter().position(|p| *p == pigment).unwrap_or_else(|| {
            seen.push(pigment);
            seen.len() - 1
        }) as u8
    };
    let fighters = content.fighters.iter();
    fighters.map(|f| std::array::from_fn(|i| f.palettes.get(i).map_or(u8::MAX, |p| number(p.pigment)))).collect()
}

/// Nearest palette whose pigment none of the earlier players has.
fn unused_palette(pigments: &[[u8; PALETTES as usize]], plan: &Plan, fighter: u8) -> u8 {
    let mine = &pigments[usize::from(fighter)];
    let used = |p: u8| {
        plan.setup.entrants.iter().zip(plan.palettes).any(|(e, palette)| {
            e.is_some_and(|e| pigments[usize::from(e.fighter)][usize::from(palette % PALETTES)] == mine[usize::from(p)])
        })
    };
    (0..PALETTES).find(|p| !used(*p)).unwrap_or(0)
}

/// Players without a CPU level get the controllers in order, then the keyboard.
pub fn plan(options: &MatchOptions, shared: &Shared) -> Result<Plan, String> {
    let Shared { content, devices, .. } = shared;
    let pigments = pigments(content);
    let mut plan = Plan::empty();
    let mut sources =
        devices.pads.iter().map(|p| Source::Pad(p.id)).chain([Source::Keys(KeyboardSeat::Alone)]).collect::<Vec<_>>();
    sources.reverse();
    for (i, f) in options.fighters.iter().enumerate().take(PLAYERS) {
        let fighter = find(&f.fighter, content.game.fighters.iter().map(|f| f.name.as_str()), "fighter")?;
        let (driver, controls) = match f.cpu {
            Some(level) => (Driver::Cpu(level), Default::default()),
            None => {
                let source = sources.pop().ok_or("there are more players than controllers: add :cpu5 to a fighter")?;
                (Driver::Human { source, profile: i }, shared.controls(source, i))
            }
        };
        plan.drivers[i] = Some(driver);
        plan.palettes[i] = f.palette.unwrap_or_else(|| unused_palette(&pigments, &plan, fighter));
        plan.setup.entrants[i] = Some(Entrant { fighter, controls });
    }
    if let Some(stage) = &options.stage {
        plan.setup.stage = find(stage, content.game.stages.iter().map(|s| s.name.as_str()), "stage")?;
    }
    let default = Rules::default();
    plan.setup.rules = Rules {
        players: options.fighters.len().min(PLAYERS) as u8,
        stocks: options.stocks.unwrap_or(default.stocks),
        time: options.time.unwrap_or(default.time),
        ..default
    };
    plan.setup.seed = options.seed;
    Ok(plan)
}

/// Four strong CPUs that never run out of stocks.
pub fn bench_plan(content: &Content) -> Plan {
    let pigments = pigments(content);
    let mut plan = Plan::empty();
    for i in 0..PLAYERS {
        let fighter = (i % content.fighters.len().max(1)) as u8;
        plan.palettes[i] = unused_palette(&pigments, &plan, fighter);
        plan.setup.entrants[i] = Some(Entrant { fighter, controls: Default::default() });
        plan.drivers[i] = Some(Driver::Cpu(9));
    }
    plan.setup.rules = Rules { players: PLAYERS as u8, stocks: 99, time: 0, final_smash: true, ..Rules::default() };
    plan.setup.seed = 7;
    plan
}

#[cfg(test)]
mod tests {
    use super::find;

    #[test]
    fn names_and_numbers_are_found() {
        let titles = ["Zibel", "Ghanta", "Brame"];
        let find = |name| find(name, titles.iter().copied(), "fighter");
        assert_eq!((find("ghanta"), find("0")), (Ok(1), Ok(0)));
        assert_eq!((find("ghan"), find("bra")), (Ok(1), Ok(2)));
        // Every name matches: no guess.
        assert!(find("").is_err() && find("3").unwrap_err().contains("Zibel, Ghanta, Brame"));
    }
}
