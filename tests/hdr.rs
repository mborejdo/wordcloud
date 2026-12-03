//! Shiny words: `shine` levels from the list, and the Ultra HDR JPEG whose gain map lights
//! exactly those words.
#![cfg(feature = "hdr")]

use anyhow::Result;
use wordcloud::{Options, Source};

const LIST: &str = r##"
    [colours]
    accent = "#ff4f00"
    ink = "#f0f6fc"

    [[tier]]
    weight = 10
    colour = "accent"
    shine = 1.0
    words = ["Glow", { text = "Half", shine = 0.5 }]

    [[tier]]
    weight = 10
    words = ["Dull", { text = "Lit", shine = 2.0 }]
"##;

#[test]
fn levels_come_from_the_word_then_the_tier_and_are_clamped() -> Result<()> {
    let source: Source = LIST.parse()?;
    let shine = source.shine();
    assert_eq!(shine.get("Glow"), Some(&1.0));
    assert_eq!(shine.get("Half"), Some(&0.5));
    assert_eq!(shine.get("Lit"), Some(&1.0));
    assert_eq!(shine.get("Dull"), None);
    assert_eq!(source.lint(), Vec::<String>::new());
    Ok(())
}

#[test]
fn the_gain_map_lights_shining_words_only() -> Result<()> {
    let source: Source = LIST.parse()?;
    let options = Options {
        width: 400,
        height: 200,
        vertical: 0.0,
        ..Options::from_style(&source.style)
    };
    let cloud = wordcloud::generate(&source.words(), wordcloud::DEFAULT_FONT, &options, None)?;
    let jpeg = cloud.hdr(1.0, "#0d1117", true, 4.0, &source.shine())?;
    assert!(image::load_from_memory(&jpeg).is_ok());
    let at = |needle: &[u8]| jpeg.windows(needle.len()).position(|w| w == needle);
    let gm_start = at(b"hdrgm:GainMapMin").expect("gain map xmp");
    assert!(at(b"MPF\0").is_some());

    // The gain map is the second JPEG: find its SOI before the hdrgm XMP.
    let soi = jpeg[..gm_start]
        .windows(2)
        .rposition(|w| w == [0xFF, 0xD8])
        .expect("gain map SOI");
    let gm = image::load_from_memory(&jpeg[soi..])?.to_luma8();
    let png = image::load_from_memory(&cloud.png(1.0, Some("#000000"), true)?)?.to_rgba8();
    // Every lit pixel of the gain map sits on a drawn word, and something is lit.
    let mut lit = 0;
    for (x, y, p) in gm.enumerate_pixels() {
        if p[0] > 200 {
            lit += 1;
            let c = png.get_pixel(x, y);
            assert!(c[0] > 40 || c[1] > 40, "glow off a word at {x},{y}");
        }
    }
    assert!(lit > 100, "only {lit} lit pixels");
    Ok(())
}

#[test]
fn shine_pick_follows_the_seed_and_skips_fill_copies() -> Result<()> {
    let source: Source = LIST.parse()?;
    let options = Options {
        width: 400,
        height: 200,
        vertical: 0.0,
        ..Options::from_style(&source.style)
    };
    let cloud = wordcloud::generate(&source.words(), wordcloud::DEFAULT_FONT, &options, None)?;
    assert_eq!(
        cloud.pick(2, false, 7),
        cloud.pick(2, false, 7),
        "same seed, same pick"
    );
    assert_eq!(cloud.pick(2, false, 7).len(), 2);
    assert_eq!(
        cloud.pick(9, false, 7).len(),
        4,
        "at most every placed word once"
    );
    let seen: std::collections::BTreeSet<Vec<String>> =
        (0..20).map(|seed| cloud.pick(1, false, seed)).collect();
    assert!(seen.len() > 1, "different seeds pick different words");
    Ok(())
}
