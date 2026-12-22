#[test]
fn presets() {
    zestkeys_shell::audit::audit::<zestkeys_synth::Synth>(&[57, 60, 64], &[48, 55, 60, 64, 67, 72], 2.0);
}
