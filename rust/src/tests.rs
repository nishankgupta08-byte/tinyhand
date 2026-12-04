#[cfg(test)]
mod tests {
    use crate::config::Config;

    #[test]
    fn defaults_are_sane() {
        let config = Config::default();
        assert!(config.enabled);
        assert!(config.sound_enabled);
        assert_eq!(config.pointer_style, "lavender");
        assert_eq!(config.pointer_scale, 1.0);
    }

    #[test]
    fn config_round_trips_json() {
        let config = Config { pointer_style: "laser".into(), pointer_scale: 1.4, ..Config::default() };
        let json = serde_json::to_string(&config).expect("serialize config");
        let restored: Config = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(restored.pointer_style, "laser");
        assert_eq!(restored.pointer_scale, 1.4);
    }
}
