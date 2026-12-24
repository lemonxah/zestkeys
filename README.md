<p align="center"><img src="images/zestkeys-logo.png" width="360" alt="ZestKeys, modelled instruments for Linux"></p>
<p align="center">Eleven instruments that calculate their sound while you play. No samples.<br>CLAP, VST3 and standalone, for Linux. Written in Rust.</p>
<p align="center"><a href="https://zestworx.com/zestkeys"><b>Hear them and play them in your browser</b></a></p>
<p align="center"><a href="#the-instruments">Instruments</a> · <a href="#install">Install</a> · <a href="#connect-a-keyboard">Connect a keyboard</a> · <a href="#stage-view">Stage view</a> · <a href="#how-the-piano-works">How it works</a> · <a href="#build">Build</a></p>

![ZestKeys Piano](images/shots/piano.png)

Every note comes from a model: a felt hammer meeting coupled strings, wind in a pipe, a finger sliding along a wound string, a voice shaping vowels. That keeps each instrument to about 14 MB, and lets it react to what you do instead of picking a recording.

## Quick start

1. Plug in a MIDI keyboard.
2. Open **ZestKeys** and press **Instruments** to pick one.
3. Choose a preset from the list at the top, and play.

## The instruments

| | What it models | Presets |
| --- | --- | ---: |
| **Piano** | A grand piano: hammers, unison strings, soundboard, duplex scale, movable microphones | 7 |
| **Organ** | A pipe organ with 36 stops, and a drawbar organ with a rotary speaker | 29 |
| **Guitar** | Steel, nylon and electric, with a real fretting hand, strumming and an amplifier | 20 |
| **Bass** | Four or five strings, fingers, pick or slap, fretted or fretless | 13 |
| **Strings** | Violin, viola, cello and double bass, solo or in sections | 11 |
| **Winds** | Flute, piccolo, clarinets, oboe, bassoon and four saxophones, solo or up to four players | 19 |
| **Drums** | A full kit on the General MIDI layout | 7 |
| **Pad** | Six slow layers that keep moving | 56 |
| **Scat** | A singer who goes *doo* when you play softly and *DAT!* when you don't | 14 |
| **Synth** | An analogue polysynth with an arpeggiator and effects | 60 |
| **C64** | Up to four SID chips, 6581 or 8580, emulated cycle by cycle | 20 |

Each one has its own plugin, its own program and its own menu entry. Install one or all of them.

**ZestKeys** itself is all of them in one window. Press **Instruments** and pick another: the sound and the controls change in place, and your keyboard stays connected. It opens on the instrument you played last.

![Choosing an instrument](images/shots/suite.png)

<table>
<tr><td><img src="images/shots/organ.png" alt="Organ"></td><td><img src="images/shots/guitar.png" alt="Guitar"></td></tr>
<tr><td><img src="images/shots/bass.png" alt="Bass"></td><td><img src="images/shots/strings.png" alt="Strings"></td></tr>
<tr><td><img src="images/shots/drums.png" alt="Drums"></td><td><img src="images/shots/pad.png" alt="Pad"></td></tr>
<tr><td><img src="images/shots/scat.png" alt="Scat"></td><td><img src="images/shots/synth.png" alt="Synth"></td></tr>
<tr><td><img src="images/shots/c64.png" alt="C64"></td><td><img src="images/shots/winds.png" alt="Winds"></td></tr>
</table>

## Stage view

Every instrument can turn into a full-window display of floating notes over an 88-key keyboard, made for recording videos and streaming.

![Stage view](images/shots/stage.png)

Press **Stage view**, then move the mouse to see its buttons.

- **Colour** notes by instrument, pitch, velocity, hand, or in 8-bit colours.
- **Backdrop**: stars, plain black, or your own picture.
- **OBS mode**: off, transparent, or a green, blue or magenta key colour.
- Change the **speed**, or hide the **keyboard**.

![Stage view over a picture](images/shots/backdrop.png)

**As an overlay in OBS:** start the standalone program, set OBS mode to *transparent*, and add its window with *Window Capture (Xcomposite)*. If your compositor blurs transparent windows, turn blur off for this one. If transparency does not work on your setup, choose green and add a *Chroma Key* filter.

## Install

Packages are built for each release and attached to the [releases page](https://github.com/lemonxah/zestkeys/releases). ZestKeys is young: sounds, presets and settings can still change between versions.

| System | How |
| --- | --- |
| Debian 12, Ubuntu 22.04 and newer | `sudo apt install ./zestkeys_*-debian12_amd64.deb` |
| Debian 13, Ubuntu 24.04 and newer | `sudo apt install ./zestkeys_*-debian13_amd64.deb` |
| Fedora | `sudo dnf install ./zestkeys-*.rpm` |
| Arch | `makepkg -si` in `pkg/arch/zestkeys`, or `pkg/arch/zestkeys-git` for the latest code |
| Nix | `nix profile install github:lemonxah/zestkeys` |
| Anything else | The AppImage: one file with every instrument |
| Plain binaries | Unpack `zestkeys-*-linux-x86_64.tar.xz` and run programs from `bin`, or run `./install.sh` to install for your user |

The AppImage opens ZestKeys with every instrument in one window. `./zestkeys-*.AppImage piano` starts on one of them, and `--install` copies the plugins to `~/.clap` and `~/.vst3` for your DAW.

## Presets

Click the preset name for the full list. To keep your own settings, open the list, type a name at the bottom and press **Save preset**. Your presets appear in the same list, in every copy of that instrument. The cross next to one deletes it, after a second click.

They are small text files in `~/.config/zestkeys/presets`, so you can copy or share them.

## Play a MIDI file

Every instrument can play MIDI files, in the standalone programs and in your DAW. Press **Open MIDI file** under the keyboard. You can pause with the space bar, click the bar to jump, and change the speed. In a file with several parts, click **All parts** to choose the one this instrument plays. Drum parts go to the drum kit, and the other instruments leave them out.

A file on the command line starts playing at once: `zestkeys piano song.mid`.

## Connect a keyboard

The standalone programs connect to every MIDI device and to your main output on their own, including devices you plug in later. Press **MIDI inputs** at the top to switch a device off. Each program remembers the ones you switched off.

They are JACK clients, so with PipeWire they appear in any patchbay: qpwgraph, Helvum, ZestBay. If your patchbay only allows links it already knows, it may remove the automatic connection straight away. Connect your keyboard to the instrument there once, and it will be remembered.

Set `ZESTKEYS_NO_CONNECT=1` to start with nothing connected.

| Control | What it does |
| --- | --- |
| Pitch bend | Bends every instrument that can bend |
| Mod wheel | Vibrato, brightness, or the rotary speaker on the drawbar organ |
| Sustain | Every instrument that can hold a note, with half-pedalling on the piano. The pipe organ and drums ignore it |
| Sostenuto, soft | On the piano |

## Vibrato on the strings

Short notes are played straight. Hold a note for about a third of a second and the vibrato grows in, as a player would do it. **Depth**, **Rate** and **Delay** set how it sounds and how long it waits. To lead it yourself:

| You do | You hear |
| --- | --- |
| Push the mod wheel | Vibrato at once, as deep as the wheel. Back at zero, the note stays straight until its end |
| Press firmly into a held key | Extra vibrato, on keyboards with aftertouch |
| Turn off **On held notes** | No vibrato of its own, only the wheel and key pressure |

MIDI files work the same way: the mod wheel (CC 1) and channel pressure in the file lead the vibrato.

## Playing the guitar

The guitar works out where a hand would be. Two notes cannot sound on one string, a stretch no hand could make is refused, and letting go of a hammered note pulls back to the one below it. Turn off *Real fretboard* to make it take whatever you play.

| Mode | What happens |
| --- | --- |
| **Fingers** | Each key is a plucked note |
| **Lead** | One line. Overlap two notes to hammer on, pull off, or slide when they are far apart |
| **Strum chords** | Hold a chord and it becomes a guitar shape, strummed down, up, or alternating |
| **Rhythm patterns** | Hold a chord and the right hand keeps going: twelve patterns, tempo and swing |

In the two chord modes, the keys below low E play the right hand: **C** down, **D** up, **E** muted, **F** palm muted, **G** low strings, **A** high strings, **B** stop.

## Playing the winds

Key speed sets how hard you blow. The mod wheel and aftertouch add vibrato, the expression pedal shapes the breath, and a breath controller works too. With **Legato** on it plays one line, and overlapping notes change without a new tongue stroke. **Scoop** slides up into each note, and **Growl** is the player humming into the horn.

The flute is a jet of air swinging across the edge of the mouth hole. The clarinets are a reed on a cylinder, which is why they sound hollow. The oboe, bassoon and saxophones are a reed on a cone. All of them really oscillate, so they start, squeeze and breathe like the real thing. A small tuning loop listens to each note and keeps it in tune, as a player does.

## How the piano works

- **Hammers** are nonlinear felt springs, solved several times per sample while they touch the string. Harder blows compress the felt, so they sound brighter as well as louder.
- **Strings** are stiff, so their partials stretch upwards. Notes have one, two or three strings, slightly out of tune with each other, hit slightly unevenly, and joined at the bridge. That gives a quick first decay followed by a long singing one.
- **The bridge** joins all 88 notes. With the pedal down, every open string takes energy from it and gives it back, solved together on every sample. The equations are passive, so they cannot run away.
- **The start of a high note** builds up over a few milliseconds, as it does when a string sets the bridge and soundboard moving. **The end** rings on briefly, because a damper stops a string's sideways motion more slowly than its up and down motion.
- **The duplex scale** adds the short, undamped lengths of string behind the bridge.
- **The soundboard** has 512 modes. They decide how fast each partial fades and what each microphone hears.
- **The case**, meaning the rim, keybed and action, answers every blow with a short wooden knock made of 56 damped modes. It varies a little each time, so repeated notes do not sound like copies. The pedal has its own soft felt sound, with a **Pedal noise** knob.
- **Brightness** makes the treble more or less present, and changes how the felt answers soft playing.
- **Low strings** also stretch as they swing. That pulls on the bridge at frequencies between the normal partials, which is the growl of a bass note played hard.

The piano was adjusted against measurements of two Steinways: a model B from the freely available [University of Iowa recordings](https://theremin.music.uiowa.edu/MISpiano.html), and the public domain [Splendid Grand Piano](https://github.com/sfzinstruments/SplendidGrandPiano). Only numbers such as decay times and partial levels were used. No recording is included in or played by the plugin.

## Build

You need a recent stable Rust, plus the development files for JACK, ALSA, X11, XCB and xkbcommon.

```sh
./install.sh
```

This builds everything and installs it for your user. To build a package in a container instead, with Podman or Docker:

```sh
pkg/appimage/build-appimage.sh
pkg/deb/build-deb.sh debian:13
pkg/rpm/build-rpm.sh
```

`cargo test --release` plays every preset of every instrument and checks that none is silent, broken or too loud.

| Folder | Contents |
| --- | --- |
| `crates/engine` | The sound models. No plugin or interface code |
| `crates/shell` | Everything the instruments share: plugin wrapper, interface, stage view, standalone |
| `crates/piano`, `organ`, … | One small crate per instrument: its parameters, presets and layout |
| `crates/suite` | ZestKeys, every instrument in one window. The AppImage opens this |

### Releasing

```sh
just release --alpha
just release --beta
just release
```

Each one picks the next version, tags it and pushes. GitHub Actions then runs the tests, builds the packages and publishes them on the releases page, with alphas and betas marked as pre-releases. If a test or a package fails, nothing is published. Add a version such as `0.2.0` to start a new one, or `--dry-run` to only see which version comes next. Text in `pkg/notes/v<version>.md` becomes the release notes.

A stable release also goes to the [AUR](https://aur.archlinux.org/packages/zestkeys): `just release` waits for GitHub to publish it, then pushes the new `PKGBUILD`. Alphas and betas are left out. If the wait is interrupted, run `just aur` later. `just aur --build --no-push` builds the package without pushing.

Once the release is out, `just ppa` signs the source package and uploads it to the [Ubuntu PPA](https://launchpad.net/~lemonxah/+archive/ubuntu/tools), where Launchpad builds it for Ubuntu 24.04 and 26.04. Use `just ppa --rev 2` to upload the same version again. `pkg/deb/test-source-build.sh ubuntu:24.04` tries that build on your own computer first.

## Licence

[MIT](LICENSE)
