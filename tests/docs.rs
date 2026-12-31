//! Every complete YAML config shown in the tracked docs must load.
use std::path::Path;

#[test]
fn doc_yaml_configs_load() {
    let mut checked = 0;
    for (name, text) in [
        ("README.md", include_str!("../README.md")),
        ("docs/product.md", include_str!("../docs/product.md")),
    ] {
        for block in text.split("```yaml\n").skip(1) {
            let yaml = block.split("\n```").next().unwrap();
            // Fragments (a lone section) are not configs.
            if !(yaml.contains("\nagents:") && yaml.contains("\nrun:")) {
                continue;
            }
            if let Err(e) = slaterun::config::parse(yaml, Path::new("examples")) {
                panic!("{name}: {e:#}");
            }
            checked += 1;
        }
    }
    assert!(checked > 0, "no config found in the docs");
}
