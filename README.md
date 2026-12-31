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

- A window and frame loop on Windows and Linux (on Linux, fullscreen is tested only in the resolution of the screen)
- 3D drawing with one fixed camera, depth and textures (PNG)
- Rounded discs with a recessed face and a closed base
- Transparent artwork and text on 3D surfaces using the loaded font
- Light: one lamp over the table, soft shadows, and surfaces that shine like gold or stay matte like cloth
- Edge smoothing (MSAA 2×, 4× or 8×, as far as the graphics card can do it, or TAA; on NVIDIA RTX cards also DLAA and DLSS, see below), which a game can change while it runs
- Screen picking on horizontal planes so each game can test its own shapes
- A loading screen: a small window with a picture and a bar while a game loads in the background
- A window with a chosen size, or fullscreen with a chosen resolution, which a game can change while it runs
- VSync on or off, and a limit for the frame rate
- A settings file (TOML), and the language of the player's computer
- Text on the screen, on plates with round corners, at the same spot in every window size
- Texts from language files (Fluent), so a game can be translated
- Keyboard input that follows the keyboard layout, including the arrow keys
- The mouse: where it is, left clicks, whether the button is held, and which label or plate lies under it, so they can be buttons or sliders
- Videos with sound (WebM with VP9 and Opus) over the whole window, for example an intro, and the volume of everything
- Fading the whole window to black and back
- Movement: things move and turn over time, softly starting and stopping, on a straight line or in an arc, one movement after the other

Still to come:

- Models loaded from files (glTF)

Later: animated characters, single sounds and music, controller support and Steam features.

## Building

You need Rust (stable, edition 2024) and a current graphics driver (on Linux with Vulkan support). On Linux the sound also needs the files of ALSA for building: `sudo apt install libasound2-dev pkg-config` on Ubuntu and Debian, `alsa-lib-devel` on Fedora, `alsa-lib` on Arch.

```sh
cargo build
cargo test
```

## DLAA and DLSS on NVIDIA cards

DLAA and DLSS are extra kinds of edge smoothing for RTX cards. With DLAA a neural network from NVIDIA mixes the frames in full size. With DLSS the 3D picture is drawn smaller, and the network makes it big again. They aren't built unless you ask for them with the feature `dlss`; everything else works without it. They need Vulkan and were only tested on Windows. The engine doesn't contain anything from NVIDIA, so whoever builds with it needs:

- [NVIDIA's DLSS SDK](https://github.com/NVIDIA/DLSS), tag `v310.9.16`, under NVIDIA's own license. Set `DLSS_SDK` to its folder
- the [Vulkan SDK](https://vulkan.lunarg.com/sdk/home). Its installer sets `VULKAN_SDK`
- [LLVM](https://github.com/llvm/llvm-project/releases). Set `LIBCLANG_PATH` to its `bin` folder
- `nvngx_dlss.dll` from `lib/Windows_x86_64/rel` of the SDK next to the finished program

Whoever ships a game with that file has to follow NVIDIA's license; among other things it asks for NVIDIA's logo at the start and in the credits.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Changelog

### Unreleased

- `Game::loading_screen` shows a small window with a picture and a bar while the game loads (`LoadingScreen`, `Bar`). It has a default, no loading screen. The big window only opens once the first frame is drawn
- `Game::start` runs in a thread now. So everything in a game has to be `Send`, and `Game` asks for that
- `Engine::play_video` plays a short WebM file (VP9 and Opus) with its sound over the whole window, `Engine::video_plays` tells whether it is still on, and `Engine::stop_video` ends it early. Building on Linux needs the files of ALSA now, see Building
- `Engine::set_volume` says how loud everything is
- `Engine::blackout` makes the whole window black, partly or completely, so a game can fade in and out
- `Smoothing::Dlaa` and `Smoothing::Dlss` smooth the edges with NVIDIA's network, only with the feature `dlss`. `Engine::set_dlss_quality` says how small DLSS draws the 3D picture (`DlssQuality`), and `Game::id` is the number NVIDIA wants for every game. It has a default, so other games don't change
- `Smoothing::Taa` smooths the edges with the frames before (TAA). For that the engine has to find moving things again: `Object::thing` names the thing an object belongs to (`Thing`, for example `("card", 17)`). Existing `Object` literals need `thing: None`
- `Engine::set_smoothing` smooths the edges of everything at the table (`Smoothing`: off, or MSAA with 2, 4 or 8 samples per pixel), and `Engine::smoothings` tells which kinds the graphics card can do. It is off until a game turns it on
- `Light::shadow` lets things throw soft shadows (`Shadow`). `Shadow::NONE`, the default, draws none. Only the table and what is on it get shadows, so a floor and walls around it cost little time
- `Engine::set_light` sets one lamp and the light of the room (`Light`), and `Engine::set_shine` says how the lamp mirrors in a texture (`Shine`). Without them images look as they are. The sides of `cuboid` and `rounded_disc` are no longer painted darker; the light does that now
- `Engine::pictures` holds images on the screen, drawn over the plates and under the labels (`Picture`)
- `Plate::shades` gives a plate a gradient in its upper and one in its lower half. Existing `Plate` literals need `shades: None`
- A game can load several fonts: `Engine::load_font` returns a `FontId` and adds the font instead of replacing the first one, and `Label::font` chooses it. Existing `Label` literals need `font: FontId::default()`
- `Engine::window_corners` tells where the real corners of the window are, in the units of the labels
- `Engine::mesh` builds a shape from a game's own corners (`Vertex`) and triangles
- `Engine::load_tiles` loads an image that repeats beyond its edges, like cloth or wood
- `Engine::set_vsync` switches VSync on and off, and `Engine::set_frame_rate` limits the frames per second. VSync is on until a game says otherwise; before, it depended on the graphics driver
- `Game::window` is new: it says how the window opens (`WindowMode`, a size, or fullscreen with a resolution for the 3D picture; texts always stay sharp). It has a default, a window of 1280 × 720, so other games don't change. `Engine::set_window` changes the window later, and `Engine::screen` tells how big the screen is, in pixels and in points
- `SettingsFile` reads and writes a small TOML file, and `system_language` tells the language of the player's computer
- `Engine::mouse_held` tells whether the left mouse button is held
- `Engine::plates` holds colored rectangles with round corners, drawn under the labels; `Engine::plate_at` tells which one lies at a point
- `Key::ArrowUp` and `Key::ArrowDown` are now reported to games. Update exhaustive matches on `Key` to handle them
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
