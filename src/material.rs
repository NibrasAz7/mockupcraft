#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MaterialPreset {
    #[default]
    SbsWhite,
    KraftNatural,
    RecycledGrey,
    PremiumBlack,
    MicrofluteKraft,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialSpec {
    pub name: &'static str,
    pub thickness: f64,
    pub surface: [u8; 3],
    /// Strength of visible fibre/grain texture, from 0 to 1.
    pub texture: f32,
    /// How strongly uncoated board mutes printed colour, from 0 to 1.
    pub absorbency: f32,
    /// Surface gloss tendency, from 0 to 1. Used only as the preset's starting finish.
    pub gloss: f32,
    pub flap_clearance: f64,
    pub corner_radius: f64,
}

impl MaterialPreset {
    pub const ALL: [Self; 5] = [
        Self::SbsWhite,
        Self::KraftNatural,
        Self::RecycledGrey,
        Self::PremiumBlack,
        Self::MicrofluteKraft,
    ];

    pub fn spec(self) -> MaterialSpec {
        match self {
            Self::SbsWhite => MaterialSpec {
                name: "SBS whiteboard",
                thickness: 0.35,
                surface: [252, 249, 241],
                texture: 0.06,
                absorbency: 0.0,
                gloss: 0.65,
                flap_clearance: 0.75,
                corner_radius: 0.8,
            },
            Self::KraftNatural => MaterialSpec {
                name: "Natural kraft",
                thickness: 0.45,
                surface: [181, 135, 86],
                texture: 0.34,
                absorbency: 0.48,
                gloss: 0.15,
                flap_clearance: 0.9,
                corner_radius: 1.0,
            },
            Self::RecycledGrey => MaterialSpec {
                name: "Recycled greyboard",
                thickness: 0.40,
                surface: [202, 197, 184],
                texture: 0.25,
                absorbency: 0.34,
                gloss: 0.25,
                flap_clearance: 0.85,
                corner_radius: 0.9,
            },
            Self::PremiumBlack => MaterialSpec {
                name: "Premium black board",
                thickness: 0.50,
                surface: [37, 40, 43],
                texture: 0.15,
                absorbency: 0.20,
                gloss: 0.55,
                flap_clearance: 0.9,
                corner_radius: 1.0,
            },
            Self::MicrofluteKraft => MaterialSpec {
                name: "Microflute kraft",
                thickness: 1.20,
                surface: [166, 116, 70],
                texture: 0.50,
                absorbency: 0.50,
                gloss: 0.10,
                flap_clearance: 1.6,
                corner_radius: 1.5,
            },
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::SbsWhite => "sbs-white",
            Self::KraftNatural => "kraft-natural",
            Self::RecycledGrey => "recycled-grey",
            Self::PremiumBlack => "premium-black",
            Self::MicrofluteKraft => "microflute-kraft",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.key() == key)
    }
}
