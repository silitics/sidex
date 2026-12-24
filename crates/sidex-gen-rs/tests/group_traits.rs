//! Tests for the `group_traits` and `group_trait_names` settings.

use sidex_gen_rs::RustGenerator;
use sidex_gen_rs::config::Config;

/// Only selected groups get a trait, and every member with a generated Rust
/// type implements it, generic definitions for all type arguments. Aliases
/// do not implement it.
#[test]
fn members_implement_selected_group_traits() {
    let out = generate(&config(&["device"], &[])).unwrap();
    assert!(out.contains("pub trait DeviceGroupMarker { }"), "{out}");
    assert!(!out.contains("AdminGroupMarker"), "{out}");
    let implementors: Vec<&str> = out
        .split("super :: DeviceGroupMarker for ")
        .skip(1)
        .map(|rest| rest.split(" {").next().unwrap())
        .collect();
    assert_eq!(
        implementors,
        ["Page < T >", "Event < >", "PublishEvents < >"]
    );
    assert!(out.contains("impl < T > super :: DeviceGroupMarker for Page < T >"));
}

/// `group_trait_names` replaces the default trait name.
#[test]
fn trait_names_can_be_overridden() {
    let out = generate(&config(&["device"], &[("device", "DeviceApi")])).unwrap();
    assert!(out.contains("pub trait DeviceApi { }"), "{out}");
    assert!(
        out.contains("super :: DeviceApi for PublishEvents"),
        "{out}"
    );
    assert!(!out.contains("DeviceGroupMarker"), "{out}");
}

/// Selecting an undeclared group or naming the trait of an unselected group is
/// an error.
#[test]
fn rejects_invalid_settings() {
    assert_eq!(
        generate(&config(&["mobile"], &[])).unwrap_err(),
        "Rust setting `group_traits` names group `mobile`, which bundle `groups_fixture` does \
         not declare."
    );
    assert_eq!(
        generate(&config(&["device"], &[("admin", "AdminApi")])).unwrap_err(),
        "Rust setting `group_trait_names` names group `admin`, which `group_traits` does not \
         select."
    );
}

fn config(group_traits: &[&str], group_trait_names: &[(&str, &str)]) -> Config {
    let names = group_trait_names.iter();
    Config {
        group_traits: group_traits.iter().map(ToString::to_string).collect(),
        group_trait_names: names
            .map(|(group, name)| (group.to_string(), name.to_string()))
            .collect(),
        ..Config::default()
    }
}

/// Generates code with a single space between tokens, or returns the error message.
fn generate(config: &Config) -> Result<String, String> {
    let files = sidex_testing::compile_dir("tests/groups_fixture")
        .generate(&RustGenerator::new(), config)?;
    let tokens: Vec<&str> = files["mod.rs"].split_whitespace().collect();
    Ok(tokens.join(" "))
}
