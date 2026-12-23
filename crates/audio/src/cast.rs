//! Who sounds like what. This is the only place that knows fighters by name: a fighter without a set of its own gets
//! the shared sounds, pitched by its weight.

use sim::data::Slot;

use crate::sound::Sound;

/// A sound and the pitch it is played at.
type Pitched = (Sound, f32);

#[derive(Debug)]
pub(crate) struct Kit {
    /// Recorded for one body, so its weight must not change the pitch again.
    pub tailored: bool,
    pub voice: Option<Voice>,
    /// Clothes, at the start of every move, for a fighter without a voice.
    pub rustle: Option<Sound>,
    pub step: Option<Steps>,
    pub jump: Sound,
    pub air_jump: Sound,
    pub land: Sound,
    pub land_hard: Sound,
    pub dash: Sound,
    pub skid: Sound,
    pub dodge: Sound,
    /// Bare limbs through the air: light, medium, heavy.
    pub limbs: [Pitched; 3],
    /// The same with the weapon.
    pub weapon: [Pitched; 3],
    /// What a limb and an edge add to the body of a hit.
    pub blow: Sound,
    pub edge: Sound,
    /// What the edge adds instead to a strong blow.
    pub cleave: Option<Sound>,
    /// The same for a bell used as a hammer, held so it does not ring.
    pub clang: Sound,
    /// What a blow adds instead when it sends its victim down through the air.
    pub spike: Option<Sound>,
    /// The great bell tolls when a hit of this fighter will KO, and at no other time.
    pub knell: bool,
    /// What a projectile adds instead.
    pub shot_hit: Option<Sound>,
    pub charge: Sound,
    pub release: Sound,
    /// By projectile: when it leaves and when it ends. Past the end of the list, the shared sounds.
    pub shots: &'static [(Option<Sound>, Option<Sound>)],
    /// A projectile that waits where it was born and strikes later, with no event at its start: its rank and its
    /// sound, which swells until the strike.
    pub waiting: Option<(u8, Sound)>,
    /// Cues of the data file that this fighter plays in its own way.
    pub cues: &'static [(&'static str, Sound)],
    pub beats: &'static [Beat],
    /// A stroke of a `Mechanic::Signature`, and the last one.
    pub strokes: Option<(Sound, Sound)>,
    /// For menus: chosen, and victorious.
    pub pick: Sound,
    pub cheer: Sound,
}

#[derive(Debug)]
pub(crate) struct Voice {
    pub effort: Sound,
    pub shout: Sound,
    pub hurt: Sound,
    pub cry: Sound,
    pub fall: Sound,
    pub taunt: Sound,
    pub daze: Sound,
}

/// Feet touch the ground twice per turn of a walk or a run. The frames are those of the first contact.
#[derive(Debug)]
pub(crate) struct Steps {
    pub sound: Sound,
    pub walk: f32,
    pub run: f32,
}

/// A sound tied to the hitboxes of a move, so it follows them when the move is tuned.
#[derive(Debug)]
pub(crate) struct Beat {
    pub slot: Slot,
    pub when: When,
    pub sound: Sound,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum When {
    /// First active frame of this hit group.
    Opens(u8),
    /// Frame after the last active one.
    Closes(u8),
}

pub(crate) fn kit(fighter: &str) -> &'static Kit {
    match fighter {
        "Zibel" => &SCRIBE,
        "Ghanta" => &FERRY,
        "Brame" => &KING,
        _ => &SHARED,
    }
}

const WHOOSHES: [Pitched; 3] = [(Sound::WhooshLight, 1.0), (Sound::WhooshMedium, 1.0), (Sound::WhooshHeavy, 1.0)];

static SHARED: Kit = Kit {
    tailored: false,
    voice: None,
    rustle: Some(Sound::Effort),
    step: None,
    jump: Sound::Jump,
    air_jump: Sound::AirJump,
    land: Sound::Land,
    land_hard: Sound::LandHard,
    dash: Sound::Dash,
    skid: Sound::Skid,
    dodge: Sound::Dodge,
    limbs: WHOOSHES,
    weapon: WHOOSHES,
    blow: Sound::Splat,
    edge: Sound::Slash,
    cleave: None,
    clang: Sound::Splat,
    spike: None,
    knell: false,
    shot_hit: None,
    charge: Sound::Charge,
    release: Sound::Release,
    shots: &[],
    waiting: None,
    cues: &[],
    beats: &[],
    strokes: None,
    pick: Sound::MenuConfirm,
    cheer: Sound::MenuStart,
};

static SCRIBE: Kit = Kit {
    tailored: true,
    voice: Some(Voice {
        effort: Sound::ScribeEffort,
        shout: Sound::ScribeShout,
        hurt: Sound::ScribeHurt,
        cry: Sound::ScribeCry,
        fall: Sound::ScribeFall,
        taunt: Sound::ScribeTaunt,
        daze: Sound::ScribeDaze,
    }),
    rustle: None,
    step: Some(Steps { sound: Sound::ScribeStep, walk: 2.25, run: 3.0 }),
    jump: Sound::ScribeJump,
    air_jump: Sound::ScribeAirJump,
    land: Sound::ScribeLand,
    land_hard: Sound::ScribeLandHard,
    dash: Sound::ScribeDash,
    skid: Sound::ScribeSkid,
    dodge: Sound::ScribeDodge,
    limbs: [(Sound::ScribePaw, 1.0), (Sound::ScribePaw, 0.88), (Sound::ScribePaw, 0.76)],
    weapon: [(Sound::ScribeSwishLight, 1.0), (Sound::ScribeSwish, 1.0), (Sound::ScribeSwishHeavy, 1.0)],
    blow: Sound::ScribePat,
    edge: Sound::ScribeEdge,
    cleave: None,
    clang: Sound::ScribePat,
    spike: None,
    knell: false,
    shot_hit: Some(Sound::ScribeSplash),
    charge: Sound::ScribeCharge,
    release: Sound::ScribeRelease,
    shots: &[(Some(Sound::ScribeDart), Some(Sound::ScribeSplash))],
    waiting: None,
    cues: &[
        ("flick", Sound::ScribeFlick),
        ("vanish", Sound::ScribeVanish),
        ("cut", Sound::ScribeLine),
        ("spin", Sound::ScribeFlourish),
        ("spill", Sound::ScribeSpill),
        ("final", Sound::ScribeFlurry),
    ],
    beats: &[
        Beat { slot: Slot::SpecialUp, when: When::Opens(1), sound: Sound::ScribeSwishHeavy },
        Beat { slot: Slot::FinalSmash, when: When::Opens(1), sound: Sound::ScribeStamp },
    ],
    strokes: Some((Sound::ScribeStroke, Sound::ScribeSealed)),
    pick: Sound::ScribePick,
    cheer: Sound::ScribeCheer,
};

static FERRY: Kit = Kit {
    tailored: true,
    voice: Some(Voice {
        effort: Sound::FerryEffort,
        shout: Sound::FerryShout,
        hurt: Sound::FerryHurt,
        cry: Sound::FerryCry,
        fall: Sound::FerryFall,
        taunt: Sound::FerryTaunt,
        daze: Sound::FerryDaze,
    }),
    rustle: None,
    step: Some(Steps { sound: Sound::FerryStep, walk: 2.25, run: 3.0 }),
    jump: Sound::FerryJump,
    air_jump: Sound::FerryAirJump,
    land: Sound::FerryLand,
    land_hard: Sound::FerryLandHard,
    dash: Sound::FerryDash,
    skid: Sound::FerrySkid,
    dodge: Sound::FerryDodge,
    limbs: [(Sound::FerryHeave, 1.2), (Sound::FerryHeave, 1.0), (Sound::FerryHeave, 0.82)],
    weapon: [(Sound::FerrySwingLight, 1.0), (Sound::FerrySwing, 1.0), (Sound::FerrySwingHeavy, 1.0)],
    blow: Sound::FerryBlow,
    edge: Sound::FerryBlow,
    cleave: None,
    clang: Sound::FerryClang,
    spike: Some(Sound::FerrySpike),
    knell: true,
    shot_hit: Some(Sound::ShotToll),
    charge: Sound::FerryCharge,
    release: Sound::FerryRelease,
    // The echo swells by itself, and both fade by themselves.
    shots: &[(None, None), (Some(Sound::ShotToll), None)],
    waiting: Some((0, Sound::FerryEcho)),
    cues: &[
        ("cast", Sound::FerryCast),
        ("reel", Sound::FerryReel),
        ("whirl", Sound::FerrySwingHeavy),
        ("hurl", Sound::FerryHurl),
        ("plant", Sound::FerryPlant),
        ("toll", Sound::FerryPlant),
        ("slam", Sound::FerrySlam),
        ("final", Sound::FerryTemple),
    ],
    beats: &[Beat { slot: Slot::SpecialSide, when: When::Closes(0), sound: Sound::FerryReel }],
    strokes: None,
    pick: Sound::FerryPick,
    cheer: Sound::FerryCheer,
};

static KING: Kit = Kit {
    tailored: true,
    voice: Some(Voice {
        effort: Sound::KingEffort,
        shout: Sound::KingShout,
        hurt: Sound::KingHurt,
        cry: Sound::KingCry,
        fall: Sound::KingFall,
        taunt: Sound::KingTaunt,
        daze: Sound::KingDaze,
    }),
    rustle: None,
    step: Some(Steps { sound: Sound::KingStep, walk: 2.25, run: 3.0 }),
    jump: Sound::KingJump,
    air_jump: Sound::KingAirJump,
    land: Sound::KingLand,
    land_hard: Sound::KingLandHard,
    dash: Sound::KingDash,
    skid: Sound::KingSkid,
    dodge: Sound::KingDodge,
    limbs: [(Sound::KingHeave, 1.2), (Sound::KingHeave, 1.0), (Sound::KingHeave, 0.84)],
    weapon: [(Sound::KingSwingLight, 1.0), (Sound::KingSwing, 1.0), (Sound::KingSwingHeavy, 1.0)],
    blow: Sound::KingBlow,
    edge: Sound::KingEdge,
    cleave: Some(Sound::KingCleave),
    clang: Sound::KingBlow,
    spike: None,
    knell: false,
    shot_hit: None,
    charge: Sound::KingCharge,
    release: Sound::KingRelease,
    shots: &[],
    waiting: None,
    cues: &[
        ("bellow", Sound::KingBellow),
        ("scrape", Sound::KingScrape),
        ("charge", Sound::KingGallop),
        ("tear", Sound::KingRise),
        ("spin", Sound::KingSwingHeavy),
        ("crack", Sound::KingRoots),
        ("slam", Sound::KingSlam),
        ("final", Sound::KingBroken),
    ],
    beats: &[Beat { slot: Slot::FinalSmash, when: When::Opens(1), sound: Sound::KingEdge }],
    strokes: None,
    pick: Sound::KingPick,
    cheer: Sound::KingCheer,
};
