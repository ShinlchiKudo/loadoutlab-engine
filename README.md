# Loadout Lab Engine

A small 3D engine in Rust for single-player card games.

> **Status:** early development. The concept is finished and the first version is being built; nothing is usable yet.

## What it is

Loadout Lab Engine shows card games in 2.5D: real 3D models of the table, the cards, the chips and the dealer, seen from one fixed camera at the player's seat. It is built on [`winit`](https://github.com/rust-windowing/winit) for the window and [`wgpu`](https://github.com/gfx-rs/wgpu) for the graphics; everything above them is written from scratch.

The first game on the engine is [Blackjack](https://github.com/ShinlchiKudo/blackjack-rust). Solitaire and other card games will follow.

## How it works

The engine knows no game rules. Every game brings its own rules library, and the engine talks to it in three steps:

1. Ask the rules what they are waiting for (`phase()`).
2. Send the player's choice (`apply(action)`).
3. Show the events that come back, one after the other, as animations.

That way the same rules run in a simple text version in the console and in the 3D version on the engine.

## Planned for version 1

- A window and frame loop on Linux and Windows
- 3D drawing with one fixed camera, light and depth
- Models and textures loaded from files (glTF)
- Short animations in a queue, which a key or click can skip
- Keyboard and mouse input, with keys that can be changed
- Buttons, menus and text in English and German (Fluent language files)
- A settings file (TOML)

Later: animated characters, sound and music, controller support and Steam features.

## Building

You need Rust (stable, edition 2024) and a current graphics driver (on Linux with Vulkan support).

```sh
cargo build
cargo test
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
