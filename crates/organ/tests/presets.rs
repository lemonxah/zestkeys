#[test]
fn presets() {
    zestkeys_shell::audit::audit::<zestkeys_organ::Organ>(&[60, 64, 67], &[48, 55, 60, 64, 67, 72], 1.5);
}
