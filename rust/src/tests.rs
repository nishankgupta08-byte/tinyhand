use crate::config::Config;

#[test]
fn defaults_are_sane() {
    let config = Config::default();
    assert!(config.enabled);
    assert!(config.sound_enabled);
    assert_eq!(config.pointer_style, "lavender");
    assert_eq!(config.pointer_scale, 1.0);
    assert_eq!(config.pen_width, 3.0);
}

#[test]
fn config_round_trips_json() {
    let config = Config {
        pointer_style: "laser".into(),
        pointer_scale: 1.4,
        pen_width: 5.0,
        ..Config::default()
    };
    let json = serde_json::to_string(&config).expect("serialize config");
    let restored: Config = serde_json::from_str(&json).expect("deserialize config");
    assert_eq!(restored.pointer_style, "laser");
    assert_eq!(restored.pointer_scale, 1.4);
    assert_eq!(restored.pen_width, 5.0);
}

#[test]
fn invalid_settings_are_normalized() {
    let mut config = Config {
        pointer_style: "not-a-style".into(),
        pointer_scale: f32::NAN,
        pen_width: f32::INFINITY,
        ..Config::default()
    };
    config.normalize();
    assert_eq!(config.pointer_style, "lavender");
    assert_eq!(config.pointer_scale, 1.0);
    assert_eq!(config.pen_width, 3.0);
}

#[test]
fn out_of_range_settings_are_clamped() {
    let mut config = Config {
        pointer_scale: 9.0,
        pen_width: 0.1,
        ..Config::default()
    };
    config.normalize();
    assert_eq!(config.pointer_scale, 2.5);
    assert_eq!(config.pen_width, 1.0);
}
