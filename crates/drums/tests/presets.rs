#[test]
fn presets() {
    zestkeys_shell::audit::audit::<zestkeys_drums::Drums>(&[36, 38, 42], &[36, 38, 42, 49], 1.0);
}
