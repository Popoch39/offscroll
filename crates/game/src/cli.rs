//! Command line.

use std::fmt;
use std::path::PathBuf;

pub const HELP: &str = "\
Usage: game [OPTIONS]

  --windowed                 Start in a window, whatever the settings say
  --match <options>          Start in a match. Comma separated, for example:
                             zibel,ghanta:cpu7,stage=raft,stocks=3,time=420,seed=1
                             (<fighter>[:cpu1..cpu9][:<palette>])
  --replay <file>            Play a recorded match and check it against its hashes
  --bench <seconds>          4 CPU fighters at 2560x1440 with every effect, then report frame times
  --bench-offscreen          Same without a window (20 seconds unless --bench gives a length)
  --screenshot <file.png>    Draw one scene without a window
  --scene <name>             Scene for --screenshot (--list-scenes prints them)
  --tick <n>                 Match tick for --screenshot (--match picks its fighters and stage)
  --size <width>x<height>    Picture size for --screenshot and the benchmarks (2560x1440)
  --list-scenes              Print the scene names
  --help                     Print this text
";

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub mode: Mode,
    pub windowed: bool,
    pub size: (u32, u32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Play,
    Match(MatchOptions),
    Replay(PathBuf),
    Bench { seconds: u32, offscreen: bool },
    Screenshot { path: PathBuf, scene: String, tick: Option<u32>, lineup: Option<MatchOptions> },
    ListScenes,
    Help,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchOptions {
    pub fighters: Vec<FighterOptions>,
    /// Name or number.
    pub stage: Option<String>,
    pub stocks: Option<u8>,
    pub time: Option<u16>,
    pub seed: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FighterOptions {
    /// Name or number.
    pub fighter: String,
    pub cpu: Option<u8>,
    pub palette: Option<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CliError(String);

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (--help lists the options)", self.0)
    }
}

impl std::error::Error for CliError {}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, CliError> {
    let mut args = args.into_iter();
    let mut options = Options { mode: Mode::Play, windowed: false, size: (2560, 1440) };
    let (mut seconds, mut offscreen) = (None, false);
    let (mut screenshot, mut scene, mut tick) = (None, None, None);
    let (mut lineup, mut modes) = (None, 0);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| CliError(format!("{arg} needs a value")));
        let mut mode = |mode| {
            options.mode = mode;
            modes += 1;
        };
        match arg.as_str() {
            "--windowed" => options.windowed = true,
            "--match" => lineup = Some(match_options(&value()?)?),
            "--replay" => mode(Mode::Replay(value()?.into())),
            "--bench" => seconds = Some(number(&arg, &value()?, 1..=3600)?),
            "--bench-offscreen" => offscreen = true,
            "--screenshot" => screenshot = Some(PathBuf::from(value()?)),
            "--scene" => scene = Some(value()?),
            "--tick" => tick = Some(number(&arg, &value()?, 0..=1_000_000)?),
            "--size" => options.size = size(&value()?)?,
            "--list-scenes" => mode(Mode::ListScenes),
            "--help" | "-h" => mode(Mode::Help),
            _ => return Err(CliError(format!("unknown option {arg}"))),
        }
    }
    if seconds.is_some() || offscreen {
        options.mode = Mode::Bench { seconds: seconds.unwrap_or(20), offscreen };
        modes += 1;
    }
    match (screenshot, scene) {
        (Some(path), Some(scene)) => {
            options.mode = Mode::Screenshot { path, scene, tick, lineup: lineup.take() };
            modes += 1;
        }
        (None, None) if tick.is_none() => {}
        _ => return Err(CliError("--screenshot and --scene go together".to_string())),
    }
    if let Some(lineup) = lineup {
        options.mode = Mode::Match(lineup);
        modes += 1;
    }
    if modes > 1 {
        return Err(CliError("these options cannot be combined".to_string()));
    }
    Ok(options)
}

fn number<T>(name: &str, text: &str, range: std::ops::RangeInclusive<T>) -> Result<T, CliError>
where
    T: std::str::FromStr + PartialOrd + fmt::Display,
{
    text.parse().ok().filter(|n| range.contains(n)).ok_or_else(|| {
        CliError(format!("{name} takes a number from {} to {}, not {text:?}", range.start(), range.end()))
    })
}

fn size(text: &str) -> Result<(u32, u32), CliError> {
    let (w, h) = text.split_once('x').ok_or_else(|| CliError(format!("{text:?} is not a size like 2560x1440")))?;
    Ok((number("width", w, 320..=8192)?, number("height", h, 180..=8192)?))
}

fn match_options(text: &str) -> Result<MatchOptions, CliError> {
    let mut m = MatchOptions { fighters: Vec::new(), stage: None, stocks: None, time: None, seed: 1 };
    for item in text.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        match item.split_once('=') {
            Some(("stage", v)) => m.stage = Some(v.to_string()),
            Some(("stocks", v)) => m.stocks = Some(number("stocks", v, 1..=99)?),
            Some(("time", v)) => m.time = Some(number("time", v, 0..=5940)?),
            Some(("seed", v)) => m.seed = number("seed", v, 0..=u64::MAX)?,
            Some((key, _)) => return Err(CliError(format!("unknown match option {key:?}"))),
            None => m.fighters.push(fighter_options(item)?),
        }
    }
    if !(1..=sim::MAX_FIGHTERS).contains(&m.fighters.len()) {
        return Err(CliError(format!("a match takes 1 to {} fighters", sim::MAX_FIGHTERS)));
    }
    Ok(m)
}

fn fighter_options(item: &str) -> Result<FighterOptions, CliError> {
    let mut parts = item.split(':');
    let mut f = FighterOptions { fighter: parts.next().unwrap_or_default().to_string(), cpu: None, palette: None };
    for part in parts {
        if let Some(level) = part.strip_prefix("cpu") {
            f.cpu = Some(if level.is_empty() { 5 } else { number("cpu level", level, 1..=9)? });
        } else if part != "p" {
            f.palette = Some(number("palette", part, 0..=7)?);
        }
    }
    Ok(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Options, CliError> {
        parse(line.split_whitespace().map(str::to_string))
    }

    #[test]
    fn starts_the_game_without_arguments() {
        assert_eq!(read("").unwrap().mode, Mode::Play);
    }

    #[test]
    fn reads_every_mode() {
        assert_eq!(read("--bench 30").unwrap().mode, Mode::Bench { seconds: 30, offscreen: false });
        assert_eq!(read("--bench-offscreen").unwrap().mode, Mode::Bench { seconds: 20, offscreen: true });
        assert_eq!(read("--bench-offscreen --bench 5").unwrap().mode, Mode::Bench { seconds: 5, offscreen: true });
        assert_eq!(read("--replay a.inkr --windowed").unwrap().mode, Mode::Replay("a.inkr".into()));
        let shot = read("--screenshot a.png --scene match --tick 300 --size 1280x720").unwrap();
        assert_eq!(shot.size, (1280, 720));
        assert_eq!(
            shot.mode,
            Mode::Screenshot { path: "a.png".into(), scene: "match".to_string(), tick: Some(300), lineup: None }
        );
        let shot = read("--match zibel:cpu3,ghanta --screenshot a.png --scene pause").unwrap();
        assert!(matches!(shot.mode, Mode::Screenshot { lineup: Some(m), .. } if m.fighters.len() == 2));
    }

    #[test]
    fn reads_match_options() {
        let Mode::Match(m) = read("--match zibel:2,ghanta:cpu7:3,1:cpu,stage=0,stocks=2,time=0,seed=9").unwrap().mode
        else {
            panic!("not a match")
        };
        assert_eq!(m.fighters.len(), 3);
        assert_eq!(m.fighters[0], FighterOptions { fighter: "zibel".to_string(), cpu: None, palette: Some(2) });
        assert_eq!(m.fighters[1], FighterOptions { fighter: "ghanta".to_string(), cpu: Some(7), palette: Some(3) });
        assert_eq!((m.fighters[2].cpu, m.stocks, m.time, m.seed), (Some(5), Some(2), Some(0), 9));
        assert_eq!(m.stage.as_deref(), Some("0"));
    }

    #[test]
    fn refuses_nonsense() {
        for line in [
            "--fly",
            "--bench",
            "--bench soon",
            "--bench 0",
            "--size 12",
            "--scene title",
            "--tick 4",
            "--match stage=0",
            "--match a,b,c,d,e",
            "--match a:cpu12",
            "--match a,speed=9",
            "--bench 5 --replay x",
        ] {
            assert!(read(line).is_err(), "accepted {line:?}");
        }
    }
}
