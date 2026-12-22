//! Loads and checks game data, and bakes hitboxes and hurtboxes for the simulation.

mod fighter;
mod hash;
mod schema;
mod stage;
mod timeline;

use std::fmt;
use std::path::{Path, PathBuf};

use draw::Atlas;
use rig::{ClipId, Pose, Rig};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use schema::FighterFile;
pub use stage::{Depth, Mist, Sprite, StageLook};
pub use timeline::Timeline;

pub const PALETTES: usize = 8;

/// Everything a match needs, read-only. Fighters and stages keep the order of `data/roster.ron`.
#[derive(Debug)]
pub struct Content {
    pub game: sim::GameData,
    /// Fingerprint of `game`. Two players can only fight if theirs are equal.
    pub hash: u64,
    pub atlas: Atlas,
    /// Indexed like `GameData::fighters`.
    pub fighters: Vec<FighterLook>,
    /// Indexed like `GameData::stages`.
    pub stages: Vec<StageLook>,
}

#[derive(Debug)]
pub struct FighterLook {
    pub rig: Rig,
    /// Indexed like `FighterDef::animations`.
    pub clips: Vec<ClipId>,
    /// Clip tick shown on each frame, indexed like `clips`.
    pub timelines: Vec<Timeline>,
    pub palettes: Vec<Palette>,
    pub title: String,
    pub portrait: Portrait,
    /// Names behind `sim::Event::Cue`.
    pub cues: Vec<String>,
}

impl FighterLook {
    /// The picture of a simulation pose. Hitboxes and hurtboxes were baked through this same function.
    pub fn sample(&self, pose: sim::state::Pose, out: &mut Pose) {
        let tick = self.timelines[pose.anim].tick(pose.frame);
        self.rig.sample(self.clips[pose.anim], tick, out);
    }
}

/// The painted part shown on a damage plate, around the centre of the plate, Y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portrait {
    pub part: draw::PartId,
    pub at: [f32; 2],
    pub angle: f32,
    pub scale: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub name: String,
    pub pigment: draw::Pigment,
}

/// What `sim::data::ProjectileDef::look` stands for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[repr(u8)]
pub enum ProjectileLook {
    /// A flicked drop of ink, stretched along its flight.
    Dart,
    /// A puddle on the ground.
    Blot,
    /// The second ring of a bell hit: invisible at first, then a growing circle.
    Echo,
}

impl ProjectileLook {
    pub const ALL: [ProjectileLook; 3] = [ProjectileLook::Dart, ProjectileLook::Blot, ProjectileLook::Echo];

    pub fn from_id(id: u8) -> Option<ProjectileLook> {
        Self::ALL.get(usize::from(id)).copied()
    }
}

/// What is wrong, in which file, and where in that file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub file: PathBuf,
    /// Path of the field, such as `moves.Jab.hits[0].frames`. Empty when the whole file is at fault.
    pub field: String,
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.file.display())?;
        if !self.field.is_empty() {
            write!(f, "{}: ", self.field)?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// Builds errors for one file.
#[derive(Clone, Copy, Debug)]
struct Report<'a>(&'a Path);

impl Report<'_> {
    fn error(self, field: impl Into<String>, message: impl Into<String>) -> Error {
        Error { file: self.0.to_owned(), field: field.into(), message: message.into() }
    }

    fn check(self, ok: bool, field: impl Into<String>, message: impl Into<String>) -> Result<(), Error> {
        if ok { Ok(()) } else { Err(self.error(field, message)) }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Roster {
    fighters: Vec<String>,
    stages: Vec<String>,
}

/// Reads `data/` and `assets/` under `root`.
pub fn load(root: &Path) -> Result<Content, Error> {
    let (roster, roster_path): (Roster, _) = parse(root.join("data/roster.ron"))?;
    let report = Report(&roster_path);
    report.check(!roster.fighters.is_empty(), "fighters", "no fighter")?;
    report.check(!roster.stages.is_empty(), "stages", "no stage")?;

    let atlas_path = root.join("assets/atlas.ron");
    let atlas = Atlas::parse(&read(&atlas_path)?).map_err(|e| Report(&atlas_path).error("", e))?;

    let mut content = Content {
        game: sim::GameData::default(),
        hash: 0,
        atlas,
        fighters: Vec::with_capacity(roster.fighters.len()),
        stages: Vec::with_capacity(roster.stages.len()),
    };
    for id in &roster.fighters {
        let (file, path) = parse(root.join(format!("data/fighters/{id}.ron")))?;
        let rig = load_rig(root, &file, Report(&path))?;
        rig.check(&content.atlas).map_err(|e| Report(&atlas_path).error("parts", e))?;
        let (def, look) = fighter::build(file, rig, &content.atlas, Report(&path))?;
        content.game.fighters.push(def);
        content.fighters.push(look);
    }
    for id in &roster.stages {
        let (file, path) = parse(root.join(format!("data/stages/{id}.ron")))?;
        let (def, look) = stage::build(file, &content.atlas, Report(&path))?;
        content.game.stages.push(def);
        content.stages.push(look);
    }
    content.hash = hash::hash(&content.game);
    Ok(content)
}

fn load_rig(root: &Path, file: &FighterFile, report: Report) -> Result<Rig, Error> {
    let mut rig: Option<Rig> = None;
    for name in &file.clips {
        let path = root.join(format!("data/clips/{name}.ron"));
        let text = read(&path)?;
        let added = match &mut rig {
            Some(rig) => rig.extend(&text),
            None => Rig::parse(&text).map(|first| rig = Some(first)),
        };
        added.map_err(|e| Report(&path).error("", e))?;
    }
    rig.ok_or_else(|| report.error("clips", "no clip file"))
}

fn read(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|e| Report(path).error("", e.to_string()))
}

fn parse<T: DeserializeOwned>(path: PathBuf) -> Result<(T, PathBuf), Error> {
    let text = read(&path)?;
    let options = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    match options.from_str(&text) {
        Ok(value) => Ok((value, path)),
        Err(e) => Err(Report(&path).error(format!("line {}", e.span.start.line), e.code.to_string())),
    }
}
