//! Tests for group membership of definitions.

/// Membership extends from assigned definitions to all definitions of the
/// same bundle they use, including recursive types and request responses, but
/// not into dependencies.
#[test]
fn membership_extends_to_used_definitions() {
    let compiled = sidex_testing::compile_dir("tests/fixtures/groups");
    let mut groups: Vec<String> = compiled
        .ir
        .user_defs()
        .map(|def| format!("{}: {}", def.name.as_str(), def.groups.join(", ")))
        .collect();
    groups.sort();
    assert_eq!(
        groups,
        [
            "Category: admin, device",
            "Device: admin",
            "DeviceId: admin, device",
            "Event: device",
            "EventKind: device",
            "GetCatalog: admin, device",
            "ListDevices: admin",
            "Page: admin",
            "Payload: device",
            "PublishEvents: device",
            "PublishEventsOutput: device",
            "Timestamp: ",
            "Unused: ",
        ]
    );
}
