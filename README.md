# ZestKeys

A family of instrument plugins written in Rust. Everything is computed from models while you play. There are no samples.

| Plugin | What it is |
| --- | --- |
| ZestKeys Piano | Modelled grand piano: felt hammers, coupled strings, soundboard, movable microphones |
| ZestKeys Organ | Pipe organ with 36 stops over three manuals and pedal |
| ZestKeys Guitar | Steel, nylon and electric guitar with pickups, amplifier and cabinet |
| ZestKeys Strings | Bowed and plucked violin, viola, cello and double bass, solo or section |
| ZestKeys Drums | Modelled drum kit on the General MIDI layout |
| ZestKeys Pad | Layered evolving pads |
| ZestKeys Synth | Virtual analogue polysynth with arpeggiator and effects |
| ZestKeys C64 | Cycle-level sound chip emulation (6581 and 8580), up to four chips |

Each one is built as a CLAP plugin, a VST3 plugin and a standalone program.

## Build

```sh
cargo xtask bundle -p zestkeys-piano --release
cargo build --release --workspace --bins
```

Bundles are written to `target/bundled`. Copy the `.clap` files to `~/.clap` and the `.vst3` folders to `~/.vst3`.

## Playing

The standalone programs connect to every hardware MIDI input and to the first stereo output when they start. They are ordinary JACK clients, so you can rewire them in any PipeWire patchbay. Set `ZESTKEYS_NO_CONNECT=1` to start without any connections.

## Stage view

Stage view shows floating notes above an 88-key keyboard. Move the mouse to see its buttons:

- **Colour**: instrument, pitch, velocity, two hands or 8-bit
- **Backdrop**: stars, black or your own image
- **OBS mode**: off, transparent, or a green, blue or magenta key colour
- **Speed** and **Keyboard** shown or hidden

For a transparent overlay in OBS, set OBS mode to transparent and add the standalone window with *Window Capture (Xcomposite)*.
