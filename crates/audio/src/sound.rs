//! The list of sounds.

/// Where a sound goes, and which volume applies to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bus {
    Effects,
    Interface,
}

/// Name, bus, priority (higher survives when voices run out), reverb send, variations.
macro_rules! sounds {
    ($($name:ident: $bus:ident $priority:literal $send:literal $takes:literal),* $(,)?) => {
        /// Everything that can be played outside the music.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum Sound { $($name),* }

        impl Sound {
            pub const ALL: &'static [Sound] = &[$(Sound::$name),*];

            pub fn name(self) -> &'static str {
                match self { $(Sound::$name => stringify!($name)),* }
            }

            pub(crate) fn bus(self) -> Bus {
                match self { $(Sound::$name => Bus::$bus),* }
            }

            pub(crate) fn priority(self) -> u8 {
                match self { $(Sound::$name => $priority),* }
            }

            pub(crate) fn send(self) -> f32 {
                match self { $(Sound::$name => $send),* }
            }

            /// Number of recorded variations.
            pub fn takes(self) -> usize {
                match self { $(Sound::$name => $takes),* }
            }
        }
    };
}
sounds! {
    // Bodies of a hit, by strength
    HitLight: Effects 5 0.10 4,
    HitMedium: Effects 6 0.12 4,
    HitHeavy: Effects 7 0.16 4,
    // Layers on top of the body
    Splat: Effects 5 0.08 5,
    Slash: Effects 6 0.14 4,
    Spark: Effects 6 0.10 4,
    Knell: Effects 9 0.60 2,
    Seal: Effects 7 0.25 2,
    Finish: Effects 9 0.30 2,
    // Defence
    Guard: Effects 5 0.10 4,
    Parry: Effects 9 0.30 2,
    Armor: Effects 6 0.15 3,
    Counter: Effects 8 0.30 2,
    Reflect: Effects 8 0.25 2,
    Clank: Effects 7 0.20 3,
    GuardBreak: Effects 9 0.35 2,
    Dodge: Effects 3 0.08 4,
    Tech: Effects 6 0.12 3,
    // Attacks
    WhooshLight: Effects 3 0.06 5,
    WhooshMedium: Effects 4 0.08 5,
    WhooshHeavy: Effects 5 0.12 4,
    Effort: Effects 2 0.05 4,
    Charge: Effects 5 0.12 2,
    Release: Effects 4 0.12 3,
    Shot: Effects 4 0.10 4,
    ShotSpark: Effects 4 0.10 3,
    ShotToll: Effects 4 0.25 3,
    Drip: Effects 2 0.10 4,
    // Movement
    Jump: Effects 2 0.05 4,
    AirJump: Effects 2 0.08 4,
    WallJump: Effects 3 0.10 3,
    Footstool: Effects 4 0.10 3,
    Land: Effects 2 0.05 4,
    LandHard: Effects 3 0.08 4,
    Dash: Effects 1 0.04 5,
    Skid: Effects 1 0.04 4,
    Bounce: Effects 5 0.14 4,
    LedgeGrab: Effects 4 0.10 3,
    Grab: Effects 6 0.08 3,
    GrabBreak: Effects 5 0.10 3,
    // Named by moves
    Cut: Effects 7 0.25 3,
    Puddle: Effects 5 0.12 3,
    Stomp: Effects 5 0.12 4,
    Gust: Effects 4 0.12 3,
    String: Effects 5 0.25 3,
    Paper: Effects 4 0.08 4,
    // The scribe
    ScribeEffort: Effects 3 0.08 5,
    ScribeShout: Effects 5 0.12 4,
    ScribeHurt: Effects 5 0.10 5,
    ScribeCry: Effects 7 0.18 3,
    ScribeFall: Effects 8 0.35 2,
    ScribeTaunt: Effects 6 0.20 1,
    ScribeDaze: Effects 5 0.12 1,
    ScribeStep: Effects 0 0.03 6,
    ScribeJump: Effects 2 0.06 4,
    ScribeAirJump: Effects 2 0.10 4,
    ScribeLand: Effects 2 0.05 4,
    ScribeLandHard: Effects 3 0.08 4,
    ScribeDash: Effects 1 0.04 5,
    ScribeSkid: Effects 1 0.04 4,
    ScribeDodge: Effects 3 0.10 4,
    ScribePaw: Effects 3 0.05 5,
    ScribeSwishLight: Effects 3 0.07 5,
    ScribeSwish: Effects 4 0.10 5,
    ScribeSwishHeavy: Effects 5 0.14 4,
    ScribePat: Effects 5 0.08 5,
    ScribeEdge: Effects 6 0.14 5,
    ScribeStroke: Effects 6 0.25 2,
    ScribeSealed: Effects 7 0.35 1,
    ScribeCharge: Effects 5 0.12 2,
    ScribeRelease: Effects 4 0.12 3,
    ScribeFlick: Effects 4 0.08 3,
    ScribeDart: Effects 4 0.12 4,
    ScribeSplash: Effects 3 0.08 4,
    ScribeVanish: Effects 6 0.15 2,
    ScribeLine: Effects 8 0.32 2,
    ScribeFlourish: Effects 6 0.18 3,
    ScribeSpill: Effects 5 0.12 3,
    ScribeFlurry: Effects 9 0.25 1,
    ScribeStamp: Effects 9 0.40 1,
    ScribePick: Interface 7 0.25 1,
    ScribeCheer: Interface 9 0.30 1,
    // The ferrywoman
    FerryEffort: Effects 3 0.08 5,
    FerryShout: Effects 5 0.14 4,
    FerryHurt: Effects 5 0.10 5,
    FerryCry: Effects 7 0.20 3,
    FerryFall: Effects 8 0.38 2,
    FerryTaunt: Effects 6 0.22 1,
    FerryDaze: Effects 5 0.12 1,
    FerryStep: Effects 0 0.05 6,
    FerryJump: Effects 2 0.06 4,
    FerryAirJump: Effects 2 0.08 4,
    FerryLand: Effects 2 0.06 4,
    FerryLandHard: Effects 3 0.12 4,
    FerryDash: Effects 1 0.05 5,
    FerrySkid: Effects 1 0.05 4,
    FerryDodge: Effects 3 0.08 4,
    FerryHeave: Effects 3 0.06 5,
    FerrySwingLight: Effects 3 0.08 4,
    FerrySwing: Effects 4 0.10 5,
    FerrySwingHeavy: Effects 5 0.14 4,
    FerryBlow: Effects 6 0.12 5,
    FerryClang: Effects 6 0.26 4,
    FerryCharge: Effects 5 0.12 2,
    FerryRelease: Effects 4 0.10 3,
    FerryCast: Effects 5 0.14 3,
    FerryReel: Effects 5 0.10 2,
    FerryHurl: Effects 6 0.20 3,
    FerryPlant: Effects 6 0.16 3,
    FerrySlam: Effects 7 0.28 3,
    FerrySpike: Effects 7 0.30 3,
    FerryEcho: Effects 4 0.30 3,
    FerryTemple: Effects 9 0.45 1,
    FerryPick: Interface 7 0.28 1,
    FerryCheer: Interface 9 0.35 1,

    // The stag king
    KingEffort: Effects 3 0.08 5,
    KingShout: Effects 5 0.14 4,
    KingHurt: Effects 5 0.10 5,
    KingCry: Effects 7 0.20 3,
    KingFall: Effects 8 0.38 2,
    KingTaunt: Effects 6 0.22 1,
    KingDaze: Effects 5 0.12 1,
    KingStep: Effects 0 0.05 6,
    KingJump: Effects 2 0.06 4,
    KingAirJump: Effects 2 0.08 4,
    KingLand: Effects 2 0.06 4,
    KingLandHard: Effects 3 0.12 4,
    KingDash: Effects 1 0.05 5,
    KingSkid: Effects 1 0.05 4,
    KingDodge: Effects 3 0.08 4,
    KingHeave: Effects 3 0.06 5,
    KingSwingLight: Effects 3 0.08 4,
    KingSwing: Effects 4 0.10 5,
    KingSwingHeavy: Effects 5 0.14 4,
    KingBlow: Effects 6 0.12 5,
    KingEdge: Effects 6 0.14 4,
    KingCleave: Effects 7 0.20 4,
    KingCharge: Effects 5 0.12 1,
    KingRelease: Effects 4 0.10 3,
    KingBellow: Effects 7 0.28 3,
    KingScrape: Effects 4 0.10 3,
    KingGallop: Effects 5 0.12 3,
    KingRise: Effects 5 0.16 3,
    KingRoots: Effects 6 0.22 3,
    KingSlam: Effects 6 0.16 3,
    KingBroken: Effects 9 0.45 1,
    KingPick: Interface 7 0.28 1,
    KingCheer: Interface 9 0.35 1,
    // Match
    KoSide: Effects 9 0.30 2,
    KoBottom: Effects 9 0.30 2,
    KoTop: Effects 9 0.30 2,
    KoStar: Effects 9 0.45 2,
    KoScreen: Effects 9 0.25 2,
    Respawn: Effects 7 0.35 2,
    Count: Effects 9 0.25 1,
    Go: Effects 9 0.30 1,
    SuddenDeath: Effects 9 0.35 1,
    GameEnd: Effects 9 0.40 1,
    FinalSmash: Effects 9 0.40 1,
    // Menus
    MenuMove: Interface 5 0.04 4,
    MenuConfirm: Interface 7 0.18 2,
    MenuBack: Interface 6 0.10 2,
    MenuStart: Interface 9 0.35 1,
}

impl Sound {
    /// How far the pitch wanders from one play to the next. Bells and strings stay in tune with the music.
    pub(crate) fn looseness(self) -> f32 {
        match self {
            Sound::Knell | Sound::Seal | Sound::Parry => 0.002,
            Sound::Counter | Sound::Reflect | Sound::Respawn => 0.004,
            Sound::ShotToll | Sound::Cut | Sound::String | Sound::KoStar | Sound::GuardBreak => 0.006,
            Sound::Count | Sound::Go | Sound::SuddenDeath | Sound::GameEnd | Sound::FinalSmash => 0.0,
            Sound::MenuConfirm | Sound::MenuBack | Sound::MenuStart => 0.0,
            Sound::ScribeStroke | Sound::ScribeSealed | Sound::ScribeStamp | Sound::ScribeFlurry => 0.0,
            Sound::ScribeLine | Sound::ScribeFlourish | Sound::ScribeTaunt | Sound::ScribePick => 0.0,
            Sound::ScribeCheer | Sound::FerryTemple | Sound::FerryPick | Sound::FerryCheer => 0.0,
            // Bodies vary enough from take to take. More would change who is speaking.
            Sound::ScribeEffort | Sound::ScribeShout | Sound::ScribeHurt | Sound::ScribeCry | Sound::ScribeFall => 0.02,
            Sound::FerryEffort | Sound::FerryShout | Sound::FerryHurt | Sound::FerryCry | Sound::FerryFall => 0.02,
            Sound::FerryTaunt | Sound::FerryEcho | Sound::FerrySlam | Sound::FerrySpike | Sound::FerryClang => 0.002,
            Sound::KingBroken | Sound::KingCharge | Sound::KingPick | Sound::KingCheer => 0.0,
            Sound::KingRise | Sound::KingRoots | Sound::KingRelease | Sound::KingSwingHeavy => 0.002,
            Sound::KingEffort | Sound::KingShout | Sound::KingHurt | Sound::KingCry | Sound::KingFall => 0.02,
            Sound::KingTaunt | Sound::KingBellow => 0.002,
            _ => 0.035,
        }
    }

    /// How far a sound steps back when many fighters are on stage: a power of the share left to each.
    pub(crate) fn yields(self) -> f32 {
        match self {
            // What decides a match stays at full strength.
            _ if self.priority() >= 9 => 0.0,
            Sound::HitLight | Sound::HitMedium | Sound::HitHeavy => 0.5,
            // What a bell sends ahead comes often and adds up.
            Sound::ShotToll | Sound::FerryEcho => 2.0,
            _ => 1.5,
        }
    }

    /// Finds the sound of a cue written in data: what the move does, or the name of a sound, ignoring case and
    /// underscores.
    pub fn named(name: &str) -> Option<Sound> {
        match name {
            "flick" | "cast" | "reel" => return Some(Sound::Release),
            "vanish" | "spill" => return Some(Sound::Puddle),
            "spin" | "hurl" | "whirl" => return Some(Sound::Gust),
            "slam" | "plant" | "toll" | "crack" => return Some(Sound::Stomp),
            "scrape" | "charge" | "tear" => return Some(Sound::Gust),
            "bellow" => return Some(Sound::Reflect),
            "final" => return Some(Sound::Go),
            _ => {}
        }
        let plain = |s: &str| s.chars().filter(|c| *c != '_').map(|c| c.to_ascii_lowercase()).collect::<String>();
        let wanted = plain(name);
        Sound::ALL.iter().copied().find(|s| plain(s.name()) == wanted)
    }
}
