%global debug_package %{nil}
%{!?cargo_target:%global cargo_target target}

Name:           zestkeys
Version:        0.1.0~alpha
Release:        1%{?dist}
Summary:        Physically modelled instruments

License:        MIT
URL:            https://github.com/lemonxah/zestkeys
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  rust >= 1.92
BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  pkg-config
BuildRequires:  alsa-lib-devel
BuildRequires:  pipewire-jack-audio-connection-kit-devel
BuildRequires:  wayland-devel
BuildRequires:  dbus-devel
BuildRequires:  libxkbcommon-devel

Requires:       libX11
Requires:       libX11-xcb
Requires:       libxcb
Requires:       libXcursor
Requires:       libxkbcommon
Requires:       libxkbcommon-x11
Requires:       mesa-libEGL
Requires:       libglvnd-glx
Requires:       vulkan-loader
Recommends:     pipewire-jack-audio-connection-kit-libs
Recommends:     xdg-desktop-portal

%description
Piano, organ, guitar, bass, strings, winds, drums, pad, scat singer, synthesizer and SID chip as CLAP
and VST3 plugins and as standalone programs. Every sound is computed while
you play. No samples are used.

%prep
%autosetup

%build
export CARGO_TARGET_DIR=%{cargo_target}
export RUSTFLAGS="${RUSTFLAGS/-Cdebuginfo=2/-Cdebuginfo=0}"
cargo build --workspace --release --locked

%install
pkg/stage.sh %{buildroot}%{_prefix} %{cargo_target}/release

%files
%license LICENSE
%{_bindir}/zestkeys*
%{_prefix}/lib/clap/ZestKeys*
%{_prefix}/lib/vst3/ZestKeys*
%{_datadir}/applications/zestkeys*.desktop
%{_datadir}/icons/hicolor/scalable/apps/zestkeys.svg
%{_datadir}/icons/hicolor/256x256/apps/zestkeys.png
