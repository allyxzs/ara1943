use ara1943::grafico::grafico_svg;
use ara1943::nucleo::{demo_input, parse_input, plan_seeds, SeedsInput};
use ara1943::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_packet_keeps_and_shares() {
    let r = plan_seeds(&demo_input()).unwrap();
    assert_eq!(r.adjusted_germination_pct, 88.0);
    assert_eq!(r.viable_seeds, 211); // floor(240 * 0.88)
    assert_eq!(r.sow_seeds, 17); // ceil(12 / 0.88 * 1.2)
    assert_eq!(r.verdict, "keep and share");
    assert!(r.warnings.contains(&"great_taste".to_string()));
    assert!(r.warnings.contains(&"share_surplus".to_string()));
}

#[test]
fn ageing_halves_germination_past_shelf_life() {
    // Lettuce shelf life is 3 years; at 5 years germination quarters.
    let r = plan_seeds(&SeedsInput {
        variety: "lettuce".to_string(), seeds_saved: 400.0,
        germination_pct: 80.0, taste_score: 7.0,
        plants_wanted: 10.0, years_stored: 5.0,
    }).unwrap();
    assert_eq!(r.adjusted_germination_pct, 20.0);
    assert_eq!(r.verdict, "refresh the lot");
    assert!(r.warnings.contains(&"old_seed".to_string()));
    assert!(r.warnings.contains(&"low_germination".to_string()));
}

#[test]
fn validation_and_parse_and_grafico() {
    assert!(plan_seeds(&SeedsInput {
        variety: "kale".to_string(), seeds_saved: 10.0, germination_pct: 90.0,
        taste_score: 8.0, plants_wanted: 5.0, years_stored: 0.0,
    }).is_err());
    let parsed = parse_input(
        "{\"variety\":\"pea\",\"seeds_saved\":100,\"germination_pct\":90,\"taste_score\":8,\"plants_wanted\":20,\"years_stored\":1}",
    ).unwrap();
    assert_eq!(parsed.variety, "pea");
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("squash"));
}

fn i18n_keys(segment: &str) -> BTreeSet<String> {
    // Collect "key": tokens (keys are [a-z0-9_]+) from one language object.
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut tok = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                tok.push(bytes[j]);
                j += 1;
            }
            let rest: String = bytes[j + 1..].iter().take(2).collect();
            if rest.starts_with(':')
                && !tok.is_empty()
                && tok.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                keys.insert(tok);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn trilingual_page_and_readmes() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap()
        .split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"pt\":").next().unwrap();
    let after_pt = raw.split("\"pt\":").nth(1).unwrap();
    let pt = after_pt.split("\"es\":").next().unwrap();
    let es = after_pt.split("\"es\":").nth(1).unwrap();
    let (mut ken, kpt, kes) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    ken.remove("en"); // the language key itself opens the EN segment
    assert!(ken.len() > 20, "en keys: {}", ken.len());
    assert_eq!(ken, kpt);
    assert_eq!(ken, kes);
    for needle in ["localStorage", "ara1943-lang", "data-lang=\"en\"",
                   "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "page missing {}", needle);
    }
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} does not link {}", name, other);
        }
    }
}
