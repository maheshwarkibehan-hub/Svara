use super::*;
#[test]
fn automatic_typing_respects_the_trigger_and_destination() {
    use Delivery::*;
    let mut p = Prefs::default();
    assert_eq!(p.delivery(false, true, 2.0), Type);
    assert_eq!(p.delivery(true, true, 2.0), TypeAndEnter);
    assert_eq!(p.delivery(true, false, 2.0), Review);
    assert_eq!(p.delivery(false, false, 2.0), Review);
    assert_eq!(p.delivery(true, true, 1800.0), Review);
    assert_eq!(p.delivery(true, true, 0.0), Review);
    p.headset_type_only = true;
    assert_eq!(p.delivery(true, true, 2.0), Type);
    p.preview_only = true;
    p.shortcut_review = true;
    assert_eq!(p.delivery(true, true, 2.0), Review);
    assert_eq!(p.delivery(false, true, 2.0), Review);
}
#[test]
fn selection_diff_is_utf16_and_preserves_context() {
    let a = "कल 📁\nAnanya अभी";
    let b = "कल 📁\nAnaya अभी";
    let r = diff_range(a, b);
    assert_eq!(slice(a, r), "n");
    assert_eq!(slice("A\nनमस्ते", (2, 8)), "नमस्ते");
}
#[test]
fn dictionary_requires_whole_word() {
    let p = Prefs {
        pairs: "Ananya=Anaya\nफाइल=फ़ाइल".into(),
        ..Default::default()
    };
    assert_eq!(
        p.replace("Ananya, file abhi mat bhejna. Ananyas".into()),
        "Anaya, file abhi mat bhejna. Ananyas"
    );
}
#[test]
fn legible_palettes() {
    fn lum(c: u32) -> f64 {
        let f = |n: u32| {
            let v = ((c >> n) & 255) as f64 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
    }
    for dark in [true, false] {
        let t = draw::palette(dark, false);
        for (f, b) in [
            (t.ink, t.paper),
            (t.dim, t.nav),
            (t.brand, t.soft),
            (t.brand, t.paper),
            (t.live, t.paper),
        ] {
            let (a, b) = (lum(f), lum(b));
            assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
        }
    }
}

#[test]
fn examples_are_bilingual() {
    assert!(EXAMPLES[2].starts_with("कल 5 बजे Anaya"));
    assert!(EXAMPLES[4].contains("परियोजना"));
}
