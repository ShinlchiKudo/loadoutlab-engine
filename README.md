# Loadout Lab Engine

A small 3D engine in Rust for single-player card games.

> **Status:** early development. The first version is being built feature by feature, and the graphic version of [Blackjack](https://github.com/ShinlchiKudo/blackjack-rust) already runs on it. The API still changes with every feature.

## What it is

Loadout Lab Engine shows card games in 2.5D: real 3D models of the table, the cards, the chips and the dealer, seen from one fixed camera at the player's seat. It is built on [`winit`](https://github.com/rust-windowing/winit) for the window and [`wgpu`](https://github.com/gfx-rs/wgpu) for the graphics; everything above them is written from scratch.

The first game on the engine is [Blackjack](https://github.com/ShinlchiKudo/blackjack-rust). Solitaire and other card games will follow.

## How it works

The engine knows no game rules. Every game brings its own rules library, and the engine talks to it in three steps:

1. Ask the rules what they are waiting for (`phase()`).
2. Send the player's choice (`apply(action)`).
3. Show the events that come back, one after the other, as animations.

That way the same rules run in a simple text version in the console and in the 3D version on the engine.

## Version 1

Works today:

- A window and frame loop (on Linux; Windows isn't tested yet)
- 3D drawing with one fixed camera, depth and textures (PNG)
- Rounded discs with a recessed face and a closed base
- Transparent artwork and text on 3D surfaces using the loaded font
- Screen picking on horizontal planes so each game can test its own shapes
- Text on the screen, on plates with round corners, at the same spot in every window size
- Texts from language files (Fluent), so a game can be translated
- Keyboard input that follows the keyboard layout, including the Left and Right arrow keys
- The mouse: where it is, left clicks, and which label lies under it, so labels can be buttons
- Movement: things move and turn over time, softly starting and stopping, on a straight line or in an arc, one movement after the other

Still to come:

- Light, and models loaded from files (glTF)
- A settings file (TOML), with keys that can be changed and the language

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

## Changelog

### Unreleased

- `Engine::point_at_height` converts screen coordinates into a visible point on a horizontal plane
- `Engine::load_decal` blends transparent artwork over solid surfaces and `Engine::solid_texture` creates a single-color texture
- Text textures blend over solid surfaces so partially covered pixels soften the edges of letters
- Ordinary meshes sample slightly finer texture detail when viewed at a distance

### 2026-12-21: Rounded discs and text on 3D objects

- `Engine::rounded_disc` builds a reusable shape with a rounded rim and a shallow recess
- `Engine::text_texture` turns a short line into a texture and returns its aspect ratio
- `Key::ArrowLeft` and `Key::ArrowRight` are now reported to games. Update exhaustive matches on `Key` to handle them

### 2026-12-20: The mouse

- `Game::clicked` is new: the engine calls it for a left click, with the position in label units. It has a default that does nothing, so games without the mouse don't change
- `Engine::mouse` tells where the mouse is, in label units (`None` outside the window)
- `Engine::label_at` tells which label lies at a point, so a label can be a button
- `Engine::label_size` gives a label's width and height, so labels can stand in a column

### 2026-12-19: Movement

- `Pose`: where a thing is and how it is turned; `matrix()` gives the transform for an `Object`
- `Move`: a movement to a pose in a number of seconds, on a straight line or `lifted` into an arc
- `Mover`: plays the movements of one thing one after the other; `update` lets time pass, `finish` jumps to the end
- `ease_in_out`: soft start and stop, used by every movement

### 2026-12-19: Text, time and language files

- Labels: text on the screen in a font the game loads, on plates with round corners; they scale with the window
- `Engine::screen_position` tells where a point at the table appears on the screen, so a label can stand next to a card
- `Game::update` is new and required: the engine calls it before every frame with the seconds since the last one
- `Texts` loads all texts of a game from a language file (Fluent, `.ftl`)
- The space bar is reported as a key, and `Engine::close` ends the program
