#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayWindowOptions {
    pub width: f64,
    pub height: f64,
    pub decorated: bool,
    pub always_on_top: bool,
    pub shadow: bool,
    pub visible: bool,
    pub resizable: bool,
    pub maximizable: bool,
    pub transparent_on_supported_platforms: bool,
}

pub fn overlay_window_options() -> OverlayWindowOptions {
    OverlayWindowOptions {
        width: 360.0,
        height: 250.0,
        decorated: false,
        always_on_top: true,
        shadow: false,
        visible: false,
        resizable: false,
        maximizable: false,
        transparent_on_supported_platforms: !cfg!(target_os = "macos"),
    }
}

#[cfg(test)]
mod tests {
    use super::overlay_window_options;

    #[test]
    fn overlay_window_is_not_resizable() {
        let options = overlay_window_options();

        assert_eq!(options.width, 360.0);
        assert_eq!(options.height, 250.0);
        assert!(!options.resizable);
        assert!(!options.decorated);
        assert!(options.always_on_top);
        assert!(!options.shadow);
        assert!(!options.visible);
        assert!(!options.maximizable);
    }
}
