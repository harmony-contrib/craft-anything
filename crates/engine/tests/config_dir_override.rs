//! Process-wide settings directory overrides need a dedicated test process.
use craft_anything_engine::settings::{config_dir, set_config_dir, set_config_dir_override};

#[test]
fn hosts_can_replace_and_clear_their_directory_and_a_locked_profile_takes_precedence() {
    let default = config_dir();
    let dir = tempfile::tempdir().unwrap();
    let host = dir.path().join("embedded");
    let profile = dir.path().join("nightly");
    set_config_dir(Some(host.clone()));
    assert_eq!(config_dir(), host);
    set_config_dir(None);
    assert_eq!(config_dir(), default);
    set_config_dir(Some(host.clone()));
    set_config_dir_override(profile.clone()).unwrap();
    assert_eq!(config_dir(), profile);
    assert_eq!(set_config_dir_override(host.clone()), Err(host.clone()));
    set_config_dir(Some(host));
    assert_eq!(config_dir(), profile);
    set_config_dir(None);
    assert_eq!(config_dir(), profile);
}
