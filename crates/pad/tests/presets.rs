#[test]
fn presets() {
    zestkeys_shell::audit::audit::<zestkeys_pad::Pad>(&[60, 64, 67], &[48, 55, 60, 64, 67, 72], 6.0);
}
