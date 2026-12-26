use crate::{DiecutOptions, Dieline, MaterialPreset, Studio};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Construction {
    #[default]
    StraightTuck,
    OpenTop,
    Sleeve,
}

impl Construction {
    pub const ALL: [Self; 3] = [Self::StraightTuck, Self::OpenTop, Self::Sleeve];

    pub fn name(self) -> &'static str {
        match self {
            Self::StraightTuck => "Straight tuck end",
            Self::OpenTop => "Open-top carton",
            Self::Sleeve => "Sleeve",
        }
    }

    pub fn has_face(self, face: usize) -> bool {
        match face {
            0..=3 => true,
            4 => self == Self::StraightTuck,
            5 => self != Self::Sleeve,
            _ => false,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PrinterProfile {
    material: String,
    satin: bool,
    crease_allowance: f64,
    settings: DiecutOptions,
}

impl Studio {
    pub fn dieline(&self) -> Result<Dieline, String> {
        let [w, d, h] = self.production_dimensions();
        // A printer's signed correction to each panel pitch, not to the
        // finished carton or to its height. No universal board factor.
        let delta = self.crease_allowance;
        if !(-3.0..=3.0).contains(&delta) {
            return Err("Panel correction must be between -3 and 3 mm.".into());
        }
        Dieline::for_construction(
            w + delta,
            d + delta,
            h,
            self.diecut_options(),
            self.construction,
            delta,
        )
    }

    pub fn printer_profile(&self) -> Result<Vec<u8>, String> {
        self.dieline()?;
        serde_json::to_vec_pretty(&PrinterProfile {
            material: self.material.key().into(),
            satin: self.satin,
            crease_allowance: self.crease_allowance,
            settings: self.diecut_options(),
        })
        .map_err(|e| e.to_string())
    }

    pub fn load_printer_profile(&mut self, bytes: &[u8]) -> Result<(), String> {
        let profile: PrinterProfile = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let mut next = self.clone();
        next.material = MaterialPreset::from_key(&profile.material).ok_or("Unknown board")?;
        next.satin = profile.satin;
        next.crease_allowance = profile.crease_allowance;
        let options = profile.settings;
        next.stock_thickness = options.stock_thickness;
        next.bleed = options.bleed;
        next.safe_margin = options.safe_margin;
        next.flap_clearance = options.flap_clearance;
        next.corner_radius = options.corner_radius;
        next.glue_flap_width = options.glue_flap_width;
        next.dieline()?;
        *self = next;
        Ok(())
    }
}
