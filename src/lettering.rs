use ab_glyph::{Font, FontRef, Glyph, GlyphId, point};
use harfrust::{Direction, ShaperData, UnicodeBuffer};
use unicode_bidi::BidiInfo;

const ARABIC: &[u8] = include_bytes!("../assets/fonts/NotoSansArabic.ttf");

// Keep each directional run in logical order for shaping. Bidi supplies the
// visual order of runs, including left-to-right numbers inside Arabic labels.
pub fn layout(
    text: &str,
    latin: &'static [u8],
    size: f32,
    tracking: f32,
    max_width: f32,
) -> (Vec<(FontRef<'static>, Glyph)>, f32) {
    let bidi = BidiInfo::new(text, None);
    let mut glyphs = Vec::new();
    let mut pen = 0.;
    for para in &bidi.paragraphs {
        let (levels, runs) = bidi.visual_runs(para, para.range.clone());
        for run in runs {
            let rtl = levels[run.start].is_rtl();
            let value = &text[run];
            let arabic = value.chars().any(|c| matches!(c, '\u{0600}'..='\u{08ff}'));
            let bytes = if arabic { ARABIC } else { latin };
            let font = FontRef::try_from_slice(bytes).expect("bundled outline font");
            let face = harfrust::FontRef::new(bytes).expect("bundled shaping font");
            let data = ShaperData::new(&face);
            let shaper = data.shaper(&face).build();
            let mut buf = UnicodeBuffer::new();
            buf.push_str(value);
            buf.set_direction(if rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            buf.guess_segment_properties();
            let shaped = shaper.shape(buf, Default::default());
            let factor = size * 0.82 / shaper.units_per_em() as f32;
            let scale = factor * font.height_unscaled();
            for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                let origin = point(
                    pen + pos.x_offset as f32 * factor,
                    -pos.y_offset as f32 * factor,
                );
                glyphs.push((
                    font.clone(),
                    GlyphId(info.glyph_id as u16).with_scale_and_position(scale, origin),
                ));
                pen += pos.x_advance as f32 * factor;
                if !arabic && pos.x_advance != 0 {
                    pen += tracking;
                }
            }
        }
    }
    let fit = (max_width / pen.max(1.)).min(1.);
    for (_, glyph) in &mut glyphs {
        glyph.position.x = (glyph.position.x - pen / 2.) * fit;
        glyph.position.y *= fit;
        glyph.scale.x *= fit;
        glyph.scale.y *= fit;
    }
    (glyphs, fit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_arabic_uses_contextual_glyphs_and_preserves_digits() {
        let latin = include_bytes!("../assets/fonts/Montserrat-Regular.ttf");
        let (line, _) = layout("بب 123", latin, 80., 0., 600.);
        assert!(line.iter().all(|(_, g)| g.id.0 != 0));
        assert_eq!(line[0].1.id, line[0].0.glyph_id('1'));
        assert_ne!(
            line.last().unwrap().1.id,
            line.last().unwrap().0.glyph_id('ب')
        );
    }
}
