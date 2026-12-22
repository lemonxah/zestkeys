#[test]
fn presets() {
    zestkeys_shell::audit::audit::<zestkeys_strings::Strings>(&[60, 64, 67], &[48, 55, 60, 64, 67, 72], 2.0);
}
