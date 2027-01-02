# Loadout Lab Engine – Concept

Dec 29, 2026 · Florian Schörgenhuber

Features 1 to 6 of version 1 are built (Dec 25, 2026) and published in Blackjack `v0.4.0-alpha`. Feature 7, the look, has begun: the half-round table and the new view from the seat are built (Dec 26, 2026); the developer looked at them in the window and is happy so far. Feature 4, part 2 has no open question anymore: the messages “Double!” and “Split!” are gone. Its steps: The engine reports Left and Right (4.2.1). The engine builds rounded discs (4.2.2). The five chips show the current bets with smoother lettering (4.2.3c). The stitched gold oval is in place on black Jacquard cloth (4.2.4). Chip selection (4.2.5) now includes interruptible selection animations (4.2.6). The developer checked the chips in regular play on Windows and was happy with them (Dec 24, 2026). The chosen chip now flies to the betting spot and all five return (4.2.7), checked in regular play on Dec 25, 2026. The messages at the table are tidied up (4.2.8), checked in a short regular game the same day. The dealer pays out chips (4.2.9). Doubles and splits have their own chips, and the whole bet stands next to the oval (4.2.10). Both checked the same day, splits in a test version with prepared cards. After that "Push!" got a new place and more time, and the news about a new table now disappears after 5 seconds; both checked as well. The all-in and insurance now have a gold and a purple chip (4.2.11); the developer checked this in a test version with prepared cards and was happy with it. 4.2.11 is finished. Feature 5, the main menu, is finished (Dec 25, 2026): the table seen from the outside with five buttons, and the picture glides to the seat. The developer checked it in a test version and was happy with it. Feature 6, the settings, is finished (Dec 25, 2026): a list with language, speed, window, resolution and keys, German texts, and a settings file. After a first look the developer asked for a menu at the table (Esc) and for the choice of the resolution in fullscreen; the developer checked both in a second test version and was happy with them. After playing `v0.4.0-alpha` the developer wrote down notes; the changes from them are built (Dec 26, 2026) and published in Blackjack `v0.4.1-alpha`: VSync and the frame rate as settings, and a tidier table in Blackjack. The developer played them on the laptop and was happy with them. The casino lamp, its soft shadows and the edge smoothing with MSAA are built, too (Dec 28, 2026). The developer played the whole new look on Windows the same day and was happy with it; it is published in Blackjack `v0.5.0-alpha` (Dec 29, 2026). TAA is built as well (Dec 29, 2026); the developer looked at it in the window on the PC and is happy with it. It is published in Blackjack `v0.6.0-alpha` (Dec 29, 2026), together with the loading screen, videos with sound and the volume. DLAA and DLSS are built, too, but no download has them yet.

Every point in this concept is marked **Decided** (agreed, build it this way), **Open** (still to choose; a proposal may be given), **Wish** (from the look wishes of Dec 19, 2026) or **Replaced** (an older decision that no longer holds).

## Status

| Date | Step | What was built | Commits |
| --- | --- | --- | --- |
| Jan 2, 2027 | Feature 7: the dealer, step 3 of 8 | Only Blackjack changed: after a round the dealer collects the cards with her right hand and pushes them into the holder (`collecting.rs`). Built completely by the assistant, no new library. All 321 tests pass on the Windows PC (62 engine, 67 library, 192 graphic version), both projects also with the feature `dlss`. Checked in pictures from a scratch copy; the developer looked at it in the window the same day, and it stays like this for now. | Blackjack `4cdcc54` |
| Jan 2, 2027 | Feature 7: the dealer, step 2 of 8 | Engine: `bend_arm` (`arm.rs`) says how the two bones of an arm lie when its hand is at a place. Blackjack: the dealer takes every card out of the shoe with her left hand and turns it over there, and turns over the hole card with her right hand (`dealer/hands.rs`). Built completely by the assistant, no new library. All 307 tests pass on the Windows PC (62 engine, 67 library, 178 graphic version), both projects also with the feature `dlss`. Checked in pictures from a scratch copy; the developer looked at it in the window the same day, and it stays like this. | Engine `b59f856`, Blackjack `a2ddf7a` |
| Jan 2, 2027 | Feature 7: the dealer, step 1 of 8 | Blackjack: the still placeholder behind the table, a lady made of round shapes in code (`dealer.rs`, `dealer/clay.rs`). The main menu has its new view from farther back, and the picture of the hall is higher. Engine: shadows reach four fifths of the way up to the lamp instead of half, dark lines fade where a surface turns away from the lamp, and the coarse shadow map is made much faster, so the game needs less time per frame than before the dealer came. Nothing changed in the API. Built completely by the assistant. All 296 tests pass on the Windows PC (58 engine, 67 library, 171 graphic version), both projects also with the feature `dlss`. Checked in pictures from a scratch copy; the developer looked at it in the window the same day, and it stays like this. | Engine `48510ec`, Blackjack `dde35a5` |
| Jan 2, 2027 | Feature 7: the dealer, planned | Only documentation: how the dealer looks, how she moves, where the model comes from and the building plan (see Look and camera). The developer chose from drafts that were drawn in a scratch copy of the game. No code changed. | – |
| Dec 31, 2026 | Feature 7: the room | Blackjack: a casino hall out of focus as one wide picture on a round wall, and a dark red carpet under the table (`room.rs`). The main menu looks a bit higher, so the hall shows behind the title. The developer made both pictures and handed the building over to the assistant. Engine: soft shadows are only calculated for the table and what is on it, not for a floor or a wall around it (`shadow.wgsl`); nothing changed in the API. All 285 tests pass on the Windows PC (58 engine, 67 library, 160 graphic version), Blackjack also with the feature `dlss`. The developer looked at the room in the window with DLAA, and it stays like this. | Engine `b6c41b6`, Blackjack `d552037` |
| Dec 31, 2026 | Feature 7: the dealer's chip tray | Blackjack: a wooden tray with one row for each of the seven colors. Winnings come out of it, lost bets fly into it, and the rows grow and shrink with them. The developer wrote `chip_tray.rs` (step 1), the assistant connected it and built the ways of the chips (step 2). An old mistake was corrected along the way: the dealer's total counted the hidden card after a surrender or a bust. The engine didn't change. All 281 tests pass on the Windows PC (58 engine, 67 library, 156 graphic version), Blackjack also with the feature `dlss`. The developer looked at the tray in the window with DLAA and is happy with it; the corrected total was looked at in pictures. | Blackjack `488640f`, `12faf82` |
| Dec 31, 2026 | Feature 7: the shuffling made anew | Blackjack: the two halves fall into each other card by card and much slower, the whole shuffling takes about six seconds. The first second can't be skipped, so the click that leads on to the next round no longer swallows it. Built by the assistant; the engine didn't change. All 262 tests pass on the Windows PC (58 engine, 66 library, 138 graphic version), with and without the feature `dlss`. Looked at in pictures without a window; the developer looked at it in the window in a test version, and it stays like this (Dec 31, 2026). | Blackjack `b895515` |
| Dec 30, 2026 | Feature 7: the transparent shoe, step 3 of 3 | Blackjack: the shuffling. When the cut card was reached, all cards come together in the middle of the table, fall into each other twice, get the cut card and go back into the shoe from above, in about 4 seconds. At a new game and on the way to the main menu the used cards glide from the holder into the shoe. Built completely by the assistant; the engine didn't change. All 262 tests pass on the Windows PC (58 engine, 66 library, 138 graphic version), Blackjack also with the feature `dlss`. Looked at in pictures without a window. The developer tried it in the window in a test version on Dec 31, 2026 and couldn't see a real shuffling, so it was made anew. | engine `5776f4d`, Blackjack `7ede1fe` |
| Dec 30, 2026 | Feature 7: the transparent shoe, step 2 of 3 | Engine: a `Move` can pass other poses on its way without slowing down (`Move::through`). Blackjack: cards slide out through the gap below the front wall and in a curve to their places; the shoe and the holder show the real numbers, the holder is empty at the start; the cards of the main menu go back into the shoe. The developer wrote the four blocks in both projects, the assistant connected them and wrote the tests. All 256 tests pass on the Windows PC (58 engine, 66 library, 132 graphic version), Blackjack also with the feature `dlss`. Looked at in pictures from a scratch copy; the developer played with it in the window on the PC (Dec 31, 2026). | engine `5776f4d`, Blackjack `7ede1fe` |
| Dec 30, 2026 | Feature 7: the transparent shoe, step 1 of 3 | Engine: glass. `Engine::glass_texture` makes it, `fs_glass` in mesh.wgsl draws it after the solid things and the prints (`Layer`): what is behind it shines through, and the lamp mirrors in it in full. Blackjack: the dealing shoe and the holder for the used cards (`dealing_shoe.rs`), still with fixed numbers of cards; the cards come out of the opening. The developer wrote the shader, `glass_texture` and the new file, the assistant corrected five slips and connected everything. All 250 tests pass on the Windows PC (57 engine, 66 library, 127 graphic version), Blackjack also with the feature `dlss`. Looked at in pictures from a scratch copy; the developer looked at it in the window on the PC and likes it. | engine `5776f4d`, Blackjack `7ede1fe` |
| Dec 29, 2026 | Feature 7: the loading screen | Engine: a game loads in a thread now, and `Game::loading_screen` shows a small window with a picture and a bar until then (`loading.rs`). The big window stays hidden until its first frame is drawn, so nobody sees an empty white window anymore. Blackjack: the picture by the developer with a golden bar (`loading.rs`). Built by the assistant. All 242 tests pass on the Windows PC with and without the feature `dlss` (57 engine, 66 library, 119 graphic version). The real windows were tried on an invisible desktop of the PC: fullscreen and window, closing it while it loads, a missing picture, a crash while loading, NVIDIA's file missing. The developer looked at it in the window on the PC and is happy with it. It didn't run on Linux yet. | engine `266672d`, Blackjack `4ea1082` |
| Dec 29, 2026 | Feature 7: the start of the game | Engine: `Engine::play_video` plays a WebM file with its sound (`webm.rs`, `video.rs`, `sound.rs`, `projector.rs`, `video.wgsl`), `Engine::set_volume` says how loud everything is, and `Engine::blackout` makes the window black. Blackjack: the intro before the main menu, NVIDIA's part without its logo, and the row “Volume”. Built by the assistant. All 235 tests pass on the Windows PC with and without the feature `dlss` (51 engine, 66 library, 118 graphic version). Checked in pictures and in real time from a scratch copy, the sound only silently. The developer looked at it in the window on the PC and is happy with it, and had no remarks about the sound. Nothing of it ran on Linux yet. | engine `266672d`, Blackjack `4ea1082` |
| Dec 29, 2026 | Feature 7: DLAA and DLSS, the technique of step 5 | Engine: `Smoothing::Dlaa` and `Smoothing::Dlss` let NVIDIA's network mix the frames (`dlss.rs`, only with the cargo feature `dlss`), and `Engine::set_dlss_quality` says how small DLSS draws the table. Blackjack: both in the settings, and the row “DLSS quality”. The developer wrote `dlss.rs`, the switch for the quality and the setting in the file; the assistant wrote the rest. All 219 tests pass on the Windows PC with and without the feature (39 engine, 66 library, 114 graphic version). Checked in pictures from a scratch copy. The developer looked at both in the window: everything works, and DLAA is the favorite. The start picture and the credits are missing. | engine `a541618`, Blackjack `067f650` |
| Dec 29, 2026 | Feature 7: TAA, step 4 | Engine: `Smoothing::Taa` mixes several frames (`taa.rs`, `taa.wgsl`, `fs_moving` in mesh.wgsl), and `Object::thing` lets the engine find moving things again (`Thing`). Blackjack: cards, chips and the sign have such a name, and the settings offer TAA. Built by the assistant. All 216 tests pass on the Windows PC (39 engine, 66 library, 111 graphic version). Checked in pictures from a scratch copy with Vulkan and DirectX 12: without TAA every picture is exactly the same as before. The developer looked at it in the window on the PC and is happy with it. It isn't measured on the laptop yet. | engine `f6553af`, Blackjack `9ce0653` |
| Dec 28, 2026 | The new look on Windows | The developer played Blackjack on the Windows PC in a release build (NVIDIA RTX 3080) and was happy with everything. The last settings were fullscreen in the resolution of the screen, MSAA 8×, VSync off and no frame rate limit. The game closed without a crash note. The time per frame wasn't measured, and whether a frame rate limit was tried isn't recorded. Only comments changed. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 28, 2026 | Feature 7: edge smoothing, step 3 | Engine: a game chooses the edge smoothing with `Engine::set_smoothing`: “Off” or MSAA 2×, 4× and 8× (`Smoothing`); `Engine::smoothings` tells what the graphics card can do (`smoothing.rs`, `fs_smooth` in mesh.wgsl). Blackjack: the row “Edge smoothing” in the settings. The developer wrote the new file and the shader, the assistant corrected a few slips, wrote the settings of Blackjack and connected everything. All 206 tests pass; pictures from a scratch copy match the planned ones exactly in all four kinds. The developer looked at it in the window on Windows and was happy with it. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 28, 2026 | Feature 7: shadows, step 2 | Engine: a light can throw soft shadows (`Shadow`, a part of `Light`). The lamp draws a map of heights, and the shader looks there what is in the way (`shadow.rs`, `shadow.wgsl`, `tops.wgsl`). Blackjack: the shadows of the casino lamp (`light.rs`). The developer wrote the new code, the assistant corrected a few slips and connected it. All 199 tests pass; pictures from a scratch copy match the planned one. The developer played with them in the window. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 27, 2026 | Feature 7: light, step 1 | Engine: a game sets one lamp with `Engine::set_light` and how it mirrors in a texture with `Engine::set_shine` (`light.rs`, `light.wgsl`); every corner gets the direction its surface faces (`mesh.rs`). The painted brightness is gone. Blackjack: the casino lamp and the shine of gold, wood and chips (`light.rs`). The developer wrote the new code, the assistant corrected a few slips and connected it. All 197 tests pass; pictures from a scratch copy match the planned one exactly. The developer looked at it in the window and is happy with it. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 27, 2026 | Licenses of the artwork, plan for the installer | Only documentation: Blackjack's artwork is now MIT OR Apache-2.0 like the code, except the Loadout Lab logo. The way to a signed Windows installer was discussed and is written down in the Blackjack concept. No code changed. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 27, 2026 | Feature 7: the displays around the table | Engine: `Engine::pictures` draws images over the plates and under the labels (`picture.rs`), `Plate::shades` gives a plate two gradients, labels can use a second font (`Label::font`, `load_font` returns a `FontId`), `Engine::window_corners` tells the real corners of the window. Blackjack: the bet on a small wooden sign (`sign.rs`), table and money without a plate at the top left, everything at the edges fixed to the real window, raised green and red buttons that go down (`hud/raised.rs`), a small table as the button “Tables”. Both projects pass all 193 tests (66 library, 104 graphic version, 23 engine). The developer looked at it in the window and finds that everything works quite well for now. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 26, 2026 | Feature 7: the table and the camera | Engine: `Engine::mesh` builds a shape from the game's own corners and triangles (`Vertex` is public now), `Engine::load_tiles` loads an image that repeats. Blackjack: the half-round table with felt, leather rim, wooden frame and golden print (`furniture.rs`), the new view from the seat, the stats box at the top right beside the shoe, chips that slide over the rim, no more “Double!” and “Split!”. Both projects pass all 183 tests (66 library, 96 graphic version, 21 engine). The developer looked at it in the window and is happy so far; the way of the chips over the rim gets a closer look at the next test. | engine `6d6ad9e`, Blackjack `2fce696` |
| Dec 26, 2026 | Notes from playing | Engine: `Engine::set_vsync` and `Engine::set_frame_rate`; VSync is now chosen explicitly, and a limit plans the frames ahead (`pace.rs`, 3 tests). Blackjack: rows VSync and FPS in the settings; “Tables” at the bottom right, the stats box under the shoe, money with $ or €; the gold and the purple chip lie on the player's side, and the gold one is chosen like the five (see Notes from playing in the Blackjack concept). Both projects pass all 170 tests on the laptop. The developer had a first look there and found it very good; after it the raised special chips got a turn towards the player, “Choose your bet:” moved above the five chips, and the buttons lost their keys. The developer looked at that as well and was happy with it. Published in Blackjack `v0.4.1-alpha`. Windows isn't tested yet. | engine `c6edd71`, Blackjack `9f1603b` |
| Dec 26, 2026 | The finished download on Linux | The developer played the Linux download of `v0.4.0-alpha` on the laptop. The settings file shows German and fullscreen in the resolution of the screen, and there was no crash note. No code changed. The developer took notes while playing. | – |
| Dec 25, 2026 | Feature 6: the menu at the table and the resolution | Engine: `WindowMode::Fullscreen` has a resolution. The 3D picture is calculated in it and stretched over the screen, plates and labels stay sharp (`scene.rs`). `Engine::screen` tells the size of the screen in pixels and in points (before: `screen_size`). Blackjack: Esc at the table opens a menu with Resume, Settings, Stats and Quit; at the top right only “Tables” and the stats box are left; the settings have a row Resolution up to the one of the screen, and no row for the statistics. Both projects pass all 156 tests. The developer checked it in a test version and was happy with it. | engine `7ea7dbc`, Blackjack `3d782a0` |
| Dec 25, 2026 | Feature 6: the settings | Engine: reads and writes a settings file (`SettingsFile`, TOML), tells the language of the computer (`system_language`), opens the window as the game wants it (`Game::window`) and changes it later (`Engine::set_window`, window or fullscreen), tells the size of the screen and whether the mouse button is held, and draws plates of its own (`Engine::plates`) for rows and sliders. Blackjack: the list of the settings with Apply, from the table and from Options in the main menu; German texts (`de.ftl`); the speed slider; window, fullscreen and size; the page with the nine keys. Both projects pass all 151 tests. The developer looked at it in a test version (fullscreen works) and asked for two changes, see the row above. | engine `7ea7dbc`, Blackjack `3d782a0` |
| Dec 25, 2026 | Feature 5: the main menu | Engine: `Key::ArrowUp` and `Key::ArrowDown`, with a test. Blackjack: the main menu replaces the welcome back screen (Continue, New game, Options dimmed, Statistics, Quit); a second view of the table with a Blackjack and the five chips as decoration; the picture glides to the seat and back by calling `set_camera` in every frame, so the engine needed nothing else. Both projects pass all 128 tests. The developer checked it in a test version and was happy with it. | engine `7ea7dbc`, Blackjack `3d782a0` |
| Dec 25, 2026 | 4.2.11: all-in and insurance | Only Blackjack changed: the player can go all-in before any round, and two special chips lie ready at the dealer, gold for the all-in and purple for insurance. They use the engine's `Mover`, `point_at_height` and `text_texture`; the engine needed no change. Both projects pass all 117 tests. The developer was happy with it in two test versions; between them the Yes and No buttons lost their key names. | Blackjack `3d782a0` |
| Dec 25, 2026 | 4.2.10: doubles and splits | Only Blackjack changed: every hand has its own chip, a double a second one, and the whole bet of the round stands next to the oval. The chips use the engine's `Mover`; the engine needed no change. Both projects pass all 103 tests. The developer was happy with the doubles in regular play and with the splits in a test version. Afterwards "Push!" moved to the place of the bet and the news about a new table got a time limit, both checked as well. | Blackjack `3d782a0` |
| Dec 25, 2026 | 4.2.9: payouts | Only Blackjack changed: the dealer pays with a chip beside the bet, and all chips leave to the player or the dealer. They use the engine's `Mover` like the cards; the engine needed no change. Both projects pass all 97 tests. The developer was happy with it in regular play. | Blackjack `3d782a0` |
| Dec 25, 2026 | 4.2.8: messages at the table | Only Blackjack changed: shorter messages at the left edge above the hands, and the flying number alone shows a win or a loss. The engine needed no change. Both projects pass all 91 tests. The developer was happy with it in a short regular game; rare cases such as a push, splits and a new table are still to be seen. | Blackjack `3d782a0` |
| Dec 24, 2026 | 4.2.7: chip flight and return | Blackjack moves the chips with the existing poses and easing; the engine needed no change. Both projects passed cargo check and all 88 tests. The developer checked it in regular play on Dec 25 and was very happy with it. | Blackjack `45069e1` |
| Dec 24, 2026 | First run on Windows | Blackjack ran as a debug build on Windows 11 and closed cleanly. Both projects passed cargo check and all 84 tests there. The visual check of 4.2.6 in regular play is done. No code changed. | – |
| Dec 23, 2026 | 4.2.6: selection animation | Blackjack uses existing poses, easing and rounded discs. Each chip can change direction immediately. Selection is independent of round playback. | – |
| Dec 22, 2026 | 4.2.5: interactive chips | `Engine::point_at_height` projects label coordinates onto a horizontal plane within the camera range. `Engine::solid_texture` supplies colors for the chip rims. Blackjack handles hit areas and selection. Both projects passed cargo check and all 77 tests. | – |
| Dec 22, 2026 | 4.2.4: transparent artwork | `Engine::load_decal` uses the existing blending pass. Blackjack places the oval once above the cloth. Both projects passed cargo check and cargo test. | – |
| Dec 21, 2026 | 4.2.3c: lettering | Text textures blend after solid meshes with depth testing and no depth writes. Other meshes sample with a mip bias of −0.3. The preview shows smoother digits. Small card ranks remain hard to read at 768 × 432. | – |
| Dec 21, 2026 | 4.2.3b: text on meshes | `Engine::text_texture` returns a texture and its aspect ratio using the loaded font. Blackjack places dark brown values on the chips. The first screenshot shows jagged digits. The original shader discarded alpha below 0.5 and made the rest opaque. | `082e794` |
| Dec 21, 2026 | 4.2.2: rounded discs | `Engine::rounded_disc` builds a recessed face, rounded rim, sides and base. A unit test checks the closed surface. The outer rings sample at most 94% of the texture radius to avoid transparent edges. The developer reviewed the first preview and kept the 40 mm diameter. Four-digit values were reviewed in 4.2.3c. | – |
| Dec 21, 2026 | 4.2.1: arrow keys | The engine reports Left and Right. Blackjack reserves them for chip selection. | – |
| Dec 20, 2026 | Feature 4, part 1: the mouse | The engine reports the mouse (`Game::clicked`, `Engine::mouse`, `label_at`, `label_size`). Blackjack has buttons on every screen; each stands for the key written on it. The actions sit at the bottom left; the top right holds “(Esc) Settings”, “(T) Tables”, “(Q) Quit” and the stats box. A first settings screen and the quit question | engine `d811128`, Blackjack `cdb55c2` |
| Dec 19, 2026 | Feature 3: movement | Engine: `motion.rs` with `Pose`, `Move`, `Mover`, `ease_in_out` (6 unit tests). Blackjack: cards slide out of the shoe face down and flip at their places, the hole card stays down until the reveal, the double card lies sideways, split hands move apart, all cards slide to the discard pile at the next round, each hand’s result glides out of its bet | engine `1be0104`, Blackjack `92cc386` |
| Dec 19, 2026 | Look wishes taken in | See Wishes for the finished look; older points that differ are marked Replaced | – |
| Dec 19, 2026 | Feature 2, part 2: start, tables, statistics | Welcome back or name entry, the table choice (T) and the statistics (I); only the Blackjack repo changed | Blackjack `93bf1dd` |
| Dec 19, 2026 | Feature 2, part 1: whole rounds | Engine: labels (text on dark plates with round corners) over the 3D picture, `Game::update` before every frame, texts from Fluent files. Blackjack: whole rounds, the rule events shown one after the other, saving after every action, game over | engine `d24f6d9`, Blackjack `4db1ec7` |
| Dec 19, 2026 | Feature 1: cards on the table | Engine: textures with mipmaps, the `Game` trait, `Engine` with its list `objects`, back-face culling, keys that follow the keyboard layout. Blackjack: the graphic version as a second program; keys 1 to 5 place the bet and deal; camera view B; shoe right, discard pile left | – |
| Dec 18, 2026 | 3D foundation complete | Fixed camera at the player’s seat (world in meters), depth buffer, every thing is an `Object` with its own transform (sent as immediates). Light waits for the look. | – |
| Dec 17, 2026 | Shapes from Rust | `Vertex` and `Mesh` (vertex and index buffer); the shader `mesh.wgsl` reads the corners from the buffer | – |
| Dec 16, 2026 | Window and wgpu | A window (1280 × 720) opens and closes cleanly; wgpu 31 clears it every frame (VSync); the repo is on GitHub as `ShinlchiKudo/loadoutlab-engine` | – |
| Dec 16, 2026 | Preparation | Concept finished; repo set up (library, licenses, README); card images and font ready; laptop set up (Rust, Vulkan drivers and tools, Blender, RenderDoc); placeholder textures from Poly Haven | – |

## Goal and scope

A small engine in Rust for single-player card games with 2.5D graphics. Blackjack is the first game on it, Solitaire the second.

- **Decided:** own engine, written in Rust, in its own GitHub repo (Unreal Engine 5 was considered and not chosen); its name is Loadout Lab Engine, the repo and crate are called `loadoutlab-engine`, and it is open source under MIT OR Apache-2.0
- **Decided:** built on low-level libraries: `winit` for the window, `wgpu` for the graphics; everything above them is own code
- **Decided:** made for card games; Blackjack first, Solitaire next, more card games later
- **Decided:** single player only; no network, no real money
- **Decided:** 2.5D means real 3D models seen from one fixed camera that never moves during the game (like the modern Super Mario Bros. games); only between the main menu and the seat it glides; see Look and camera
- **Decided:** Windows and Linux; a Steam release is possible later
- **Decided:** keyboard (every action has a key, keys can be changed) and mouse (buttons for every action); since Dec 19, 2026 the mouse is the main way to play
- **Decided:** English and German; all texts come from language files
- **Decided:** sound effects and music are part of the game; see Sound and music
- **Decided:** a long-term project by one developer; no deadline

## Principles

The engine shows a card game; it never decides one. Rules live in each game's own library.

- **Decided:** the engine knows no game rules. Each game brings its own rules library (like `blackjack`) without any screen or keyboard code
- **Decided:** a front-end talks to the rules in three steps: ask `phase()`, send `apply(action)`, show the returned events in order
- **Decided:** the rules work out a whole step at once (for example the dealer's complete turn); the engine decides how fast to show it. The speed setting lives in the engine
- **Decided:** the console version of Blackjack stays as a test and debug front-end; the rules never depend on the engine
- **Decided (done):** the engine is a library; each game is a program that uses it. The engine runs the window and the frame loop and calls the game's code each frame
- **Decided:** the tools live in the engine, the choices in the game (for example: the engine moves things, the game decides where and how fast)
- **Open (proposal):** the engine grows with the games. Version 1 holds only what Blackjack needs; Solitaire adds what it needs when it starts
- **Open (proposal):** the three-step talk (phase, action, events) becomes a shared pattern for every game, but not a shared Rust trait until the second game shows what really is the same

## Repos and code structure

- **Decided:** The engine has its own version sequence. A game release does not change the engine version. The engine is at `0.1.0` for the Blackjack `v0.3.0-alpha`, `v0.4.0-alpha`, `v0.4.1-alpha` and `v0.5.0-alpha` builds.

The engine is one repo; every game is its own repo that pulls the engine in as a git dependency. Engine: `./loadoutlab-engine`, on GitHub as `ShinlchiKudo/loadoutlab-engine`. Blackjack: `./BlackJack_Rust`, on GitHub as `ShinlchiKudo/blackjack-rust`.

```
Engine repo (loadoutlab-engine): window and frame loop, drawing, animation, input, UI, text and languages, settings
        ^ git dependency                                   ^ git dependency
Blackjack repo                                             Solitaire repo (later)
  Graphic game --uses--> Rules library <--uses-- Console game    own rules library, own graphic game
  (window version)       blackjack                (test and debug)
                         (no screen code)
```

The graphic game and the console game both drive the same rules library; only the graphic game knows the engine. The rules library `blackjack` (phases, actions, events, queries, save files) lives in the Blackjack repo.

- **Decided:** the engine gets its own GitHub repo; every game is its own repo
- **Decided:** a game uses the engine as a git dependency (branch `main`); locally the Blackjack repo’s `.cargo/config.toml` (not on GitHub) points it to the engine folder next to it
- **Decided:** the Blackjack repo is one Cargo package with the library `blackjack` (rules) and two programs: `blackjack` (`src/bin/blackjack/`, the graphic version; a plain `cargo run` starts it) and `blackjack-console` (`src/bin/blackjack-console/`)
- **Decided:** the engine has no program of its own; the graphic Blackjack runs it
- **Open (proposal):** a game pins the engine to a git tag (for example `v0.1.0`), so a change in the engine never breaks a game by surprise
- **Open (proposal):** the engine repo starts as one crate; it is split into several crates only when it grows
- **Open:** where the card types (`Card`, `Suit`, `Rank`, shoe) live once Solitaire starts. Proposal: a small crate `cards` without any graphics, so a rules library can use it without depending on the engine
- **Open:** where shared art lives (card faces, card back, fonts): in the engine repo, or in each game. Today all game art lives in the Blackjack repo; the engine knows no game art

## Engine parts

What each part must do is decided by what Blackjack needs. The crates in use are fixed; the others are only names to look at.

| Part | What it does | In version 1 | State (Dec 26, 2026) | Crates |
| --- | --- | --- | --- | --- |
| Window and frame loop | Opens the window (windowed or fullscreen, chosen resolution) on Windows and Linux, runs the frames, closes cleanly | Yes | Done on Windows. On Linux the window at 1280 × 720 is done, and fullscreen ran in the resolution of the screen (Dec 26, 2026); lower resolutions and the other window sizes aren't tested there yet. VSync and the frame rate limit are built (Dec 26, 2026); the developer used them on Linux. On Windows the game ran without VSync (Dec 28, 2026); a frame rate limit isn't tested there yet | `winit` 0.30 |
| 3D drawing | Draws 3D models from one fixed camera with light, shadows and textures; depth so nearer things cover farther ones | Yes | Done | `wgpu` 31, `glam` 0.34 |
| Models and textures | Loads the 3D models (table, cards, chips, shoe, room) and their images from files | Yes | Textures done; models are simple shapes in code. Loading a model from a file comes with step 4 of the dealer | `image` 0.25; `gltf` (1.4.1, MIT or Apache-2.0) is planned, asked for again before it is added |
| Animation | Moves, turns and fades objects over time; plays queued moves one after the other at the set speed; a move can follow a way of several poses | Yes | Done (`motion.rs`) | own code |
| Character animation | Moves the dealer: the game says where a hand is, and the engine works out the arm; later it bends a model with a skeleton | Later | The arm is done (`arm.rs`), the skeleton is planned (Jan 2, 2027, see Look and camera); the still placeholder stands in Blackjack since the same day | own code; `gltf` holds the model and its skeleton |
| Input | Keyboard (also the arrow keys and Space) and mouse (click, hover); keys can be changed | Yes | Done: all four arrow keys, left click, and whether the button is held. The game decides which key does what, so the keys can be changed there | comes with `winit` |
| Clicking in 3D | Finds which chip, card or table spot the mouse points at | Yes | Horizontal planes supported. Blackjack tests chips and the betting spot. | own code |
| UI | Buttons with hover and click, menus, sliders, a text field for the name, drawn on top of the 3D scene | Yes | Labels as buttons, hover and click done; plates for rows, lists, sliders and raised buttons (`plate.rs`), pictures (`picture.rs`) | own code |
| Text and languages | Draws text with a font; English and German from language files | Yes | Done, English and German | `fontdue` 0.9, `fluent-bundle` 0.16 (`glyphon` supports wgpu only up to 30) |
| Screens and menu | Main menu, name entry, table, table choice, statistics, settings, quit question, game over | Yes | Done | own code |
| Settings | Resolution, window mode, volumes, keys, language, speed; saved in a file | Yes | Done, of the volumes only the overall one; the other two come with music and game sounds (`settings.rs`) | `toml` 1, `sys-locale` 0.3 |
| Audio | Sound effects and music; volume sliders for overall, music and game sounds | Later; the sound of the intro came first | The sound of a video and the overall volume are done (Dec 29, 2026; `sound.rs`); single sounds and music are missing | `kira` 0.12 |
| Video | Plays a short film with sound over the whole window, for the intro of a game | Not planned at first; came with the start of Blackjack | Done (Dec 29, 2026; see Sound and music); not tried on Linux yet | `vp9dec` 0.2.0, `opus-pure` 0.2.7, `matroska-demuxer` 0.8.3 |
| Controller | Gamepad, Steam Deck | Open | – | `gilrs` |
| Steam | Achievements, Steam Cloud for the save files | Later | – | `steamworks` |

- **Decided:** every part listed as "Yes" is needed for version 1, because Blackjack's concept asks for it
- **Decided:** character animation and audio come right after version 1
- **Decided (Dec 29, 2026):** the engine really plays the intro of a game, as a video with its sound. A row of single pictures as a stopgap was turned down. So the first piece of the audio comes earlier than the rest
- **Open:** controller and Steam Deck support

## How a game plugs into the engine

The game is the glue: it turns the player's input into rule actions and the rule events into movement and text. The engine only plays and draws them.

One turn on the graphic version, from click to picture:

1. The engine reads the keyboard and the mouse and tells the game (`key_pressed`, `clicked`)
2. The game checks `phase()` and queries like `can_double()`; a matching input becomes an action
3. The game sends `apply(action)` to the rules and gets the list of events back
4. The game turns each event into moves (a card slides to the hand, a number glides out of the bet) and messages
5. The engine draws every frame; `update(seconds)` lets the game advance its moves at the set speed
6. When nothing moves any more, the game asks `phase()` again and shows the matching buttons; back to step 1

- **Decided:** the rules return events; the front-end shows them in order
- **Decided:** a refused action changes nothing; the game shows a message, for example "You can't double now!"
- **Decided:** a game plugs in through the trait `Game`: `start(engine)` creates the game in a thread once the graphics card is open, and `loading_screen()` says what the player sees until then (nothing by default); `key_pressed(key, engine)` gets every key press; `clicked(position, engine)` gets every left click (in label units, a default that does nothing); `update(seconds, engine)` is called before every frame with the time since the last one
- **Decided:** the engine draws `engine.objects`, a list of `Object`s (mesh, texture and transform, only numbers), and `engine.labels`, the texts on plates; the game fills both with what the rules say lies on the table
- **Decided:** moves are short and snappy (slide 0.3 s, flip 0.15 s), so nobody has to wait; a key or a click beside the buttons finishes them at once. The speed setting only multiplies the seconds a game passes on
- **Decided:** the texts of the graphic version come from Fluent files in the game's repo, one per language (`assets/lang/en.ftl`); the code only asks for names. German is a second file (`assets/lang/de.ftl`) with the same names; a test compares both. The console version keeps its own English texts in `console/text.rs`

## Blackjack on the engine

The graphic Blackjack shows the same game as the console version; the screens and keys come from the Blackjack concept. The mouse is the main way to play, and every button also has a key.

| Screen | What it shows | Keys | State (Dec 26, 2026) |
| --- | --- | --- | --- |
| Main menu | "Welcome to the Casino"; with a save "Welcome back Flo! You have 2340 chips."; Continue (dimmed without a save), New game (leads to the name entry), Options (the settings), Statistics, Quit; beside the table seen from outside | mouse; Up and Down choose, Enter confirms | Done |
| Name entry | “What’s your name?” and the typed name, up to 16 characters; with a save the note that it will be replaced; the table still seen from outside | typing and Enter; Esc goes back to the main menu | Done |
| Table: betting | Money, the five bets and the gold chip, the stats box at the top right, the table choice at the bottom right | 1 to 5 immediately, or click a chip then the same chip or the betting spot, Left and Right to select, Space or Enter to bet; the gold chip is chosen the same way and asks before the all-in, A asks at once; T, I, Esc | Done: selection and bet placement animated. |
| Table: round | Dealer hand, player hands with totals, bets, the action buttons at the bottom left, the insurance question with the raised purple chip | H, S, D, R, P; Y or any key; after the result any key or click goes on | Done |
| Table choice | The opened tables as buttons, five per row, each with its number, the current table green, “Back” below | 1 to 9, 0 | Done |
| Statistics | Three labels side by side: names, this game, all time; from the main menu without a save only the names and all time | any key goes back | Done |
| Menu at the table | Resume, Settings, Stats, Quit; one below the other in the middle of the picture, without keys | Esc opens and closes it; mouse; Up and Down choose, Enter confirms | Done |
| Settings | Language, speed, window mode, resolution, VSync, FPS, keys (a page of their own), Apply; opened in the menu at the table or with Options in the main menu. A slider for the overall volume; the ones for music and game sounds come with them | mouse; Up and Down choose a row, Left and Right change it, Enter presses it, Esc goes back | Done |
| Quit question | “Main menu?” or “Desktop?”; in the middle of a round it says that the bet is lost | Quit in the menu at the table or Q opens it; M and D answer | Done; both save |
| Game over | Summary of the game, New game (same name) or Main menu | N, M | Done |

```
+------------------------------------------------------------------+
| Table 1                                             [Stats box]  |
| $1000                                                            |
|  [Discard]          [card] [face down]      [Shoe]               |
|              [$100] Dealer (10)                                  |
| [Messages]                                                       |
|   (P)                 (o) betting spot                           |
|   (G)               [card] [card] (15)                           |
|         (20)  (40)  (100)  (200)  (300)   bet chips on the table |
|  [Hit] [Stand] [Double]                                          |
|  [Surrender] [Split]                                    [Tables] |
+------------------------------------------------------------------+
```

The table screen, not to scale. Seen from the player's seat, the dealer's cards lie at the top between the discard pile and the shoe, the betting spot between the dealer and the player's cards; the money at the top left, the small stats box at the top right beside the shoe, the table choice at the bottom right, the five bet chips on the table, the actions at the bottom left. The gold chip for the all-in (G) and the purple one for insurance (P) lie ready at the left edge, on the player's side (since Dec 26, 2026). Messages and questions stand above them, right under the discard pile, the whole bet on a small sign left of the dealer's cards (since Dec 27, 2026). Only “Choose your bet:” stands in the middle, between the oval and the five chips; no cards lie there then.

- **Decided:** the dealer's second card lies face down until the dealer's turn
- **Decided:** all texts stand on dark, half see-through plates with round corners; the plates are the buttons. Exceptions since feature 7: the table and the money at the top left have no plate, and the buttons at the table look raised, green or red with a golden rim. A button stands for a key, and a click presses that key. No button shows its key (since Dec 26, 2026; before, only Yes, No, Tables and the buttons of the menus showed none). A lighter plate under the mouse; a click beside the buttons only finishes movement
- **Decided:** keys that aren’t possible right now stay in their place and are dimmed; pressing one says why (“You can’t split now!”)
- **Decided:** split hands lie side by side, centered in front of the player; the total and the bet of the active hand glow green, the other hands are dimmed. At the end every split hand shows its own result
- **Decided:** the dealer shows card by card with a planned pause of 0.7 seconds (currently the graphic game pauses for 0.2 seconds after the card moves and 0.7 seconds after selected messages). Any key shows the rest at once and does nothing else. After the playback the graphic game waits 0.5 seconds before the next round (3 seconds before 4.2.7), after a push until “Push!” had its time. Any key and any click skips the wait; there is no button for it anymore (Dec 26, 2026).
- **Decided:** Blackjack starts with five 40 mm bet chips in a shallow arc. The chosen chip makes a short flight to the betting spot with a slight turn while the other four slide over the padded rim to the player, out of the picture. When betting resumes, all five slide back together with a gentle bounce as the cards are collected. Blackjack controls the layout and timing. Hover gently lifts the chip. Manual selection raises the chip above its slot and spins it once. Each raised chip ends parallel to the screen; only the gold and the purple one at the left edge turn further towards the player (Dec 26, 2026). Automatic selection starts directly in the final pose.
- **Replaced:** the white hover outline and gold selection outline from 4.2.5.
- **Decided:** Blackjack handles selection, including the previous bet or the next lower affordable bet at the same table. Changing tables clears the selection. Click the selected chip or the stitched gold oval to place the bet. Only then do the rules check the amount. No double-click timer is needed. Blackjack adds 1 mm to the chip hit radius. Clicking bare cloth clears the selection.
- **Decided:** the stats box shows rounds and win rate, the biggest win and the win streak (this game)
- **Decided (Dec 25, 2026):** Esc at the table opens a menu with Resume, Settings, Stats and Quit; there is no extra button for it. Statistics, settings and the quit question lead back to this menu when they were opened there. T opens the table choice, I the big statistics, Q the quit question; the keys still work, but only the page “Keys” shows T, I and Q.
- **Decided (Dec 26, 2026):** “Tables” (without its key) stands at the bottom right. The stats box stands at the top right beside the shoe since the new view of feature 7: under the shoe it would cover the print on the cloth.
- **Decided (Dec 26, 2026, built Dec 27, 2026):** everything at the edges of the table screen keeps 16 units to the real edge of the window, whatever its shape. The menus stay in the middle.
- **Replaced (Dec 26, 2026):** Both stood at the top right, then the stats box under the shoe.
- **Decided (Dec 25, 2026):** Small details of the menu at the table: Esc or Resume goes back to the table; Resume is chosen each time it opens; Up and Down go around at the ends; Quit asks “Main menu?” or “Desktop?” as before. Nothing goes on at the table while the menu is open.
- **Decided (built Dec 27, 2026):** The button “Tables” is a small casino table. Before, this was a wish.
- **Decided:** the buttons of the questions also stand at the bottom left
- **Decided:** the name entry’s cursor doesn’t blink, since labels center every line and a blinking cursor would shift the name
- **Replaced (Dec 25, 2026):** Esc and the gear were to open the settings directly, without an Esc menu
- **Decided (Dec 25, 2026):** The five buttons of the main menu stand one below the other on the left, so the table stays visible on the right. Above them stand “Welcome to the Casino” and, with a save, the name and the chips.
- **Decided (Dec 25, 2026):** The keys Up and Down choose a button and Enter confirms it. The buttons show only their names, no keys.
- **Decided (Dec 25, 2026):** Options opens the settings (it stood dimmed until feature 6). Quit closes the game at once, because everything is saved already. Esc does nothing in the main menu.
- **Decided (Dec 25, 2026):** New game leads to the name entry. With a save it also says that the old save will be replaced; Esc leads back to the menu. The save is replaced only when a name is confirmed, as before.
- **Decided (Dec 25, 2026):** At game over there are New game (at once, with the same name) and Main menu. Before that every other key quit the game.
- **Decided (Dec 25, 2026):** Small details of the main menu: without a save the menu comes first as well, with Continue dimmed; Up and Down skip dimmed buttons and go around at the ends; the first possible button is chosen at the start; the mouse and the keys share one highlighted button; Statistics leads back to the menu and shows only “All time” without a save; the name entry shows the table from outside, and the picture moves only after the name is confirmed.
- **Decided (Dec 25, 2026):** The settings are one list: Language, Speed, Window, Resolution, VSync, FPS (both since Dec 26, 2026), Keys. Up and Down choose a row, Left and Right change its value, and the mouse works, too. Only the keys have a page of their own. The menu at the table and Options in the main menu open the same list.
- **Replaced (Dec 25, 2026):** The list also had a row for the statistics; they are in the menu at the table now.
- **Decided (Dec 25, 2026):** Changes count only after “Apply”; Esc drops them.
- **Decided (Dec 25, 2026):** The speed is a slider from 50 % to 300 %; 100 % is the speed from before the setting. It counts for the cards, the chips and the dealer's pauses. “Push!” and the news about new tables stay as long as before, so they can be read.
- **Decided (Dec 25, 2026):** The first start uses the language of the computer: German on a German one, otherwise English. The engine asks the small library `sys-locale` for it. In German, Hit, Stand, Double, Surrender, Split and All-in keep their English names, so the letters still fit; all other texts are German.
- **Decided (Dec 25, 2026):** Nine keys can be changed: Hit, Stand, Double, Surrender, Split, All-in, Tables, Statistics and Quit. Fixed are Esc, Enter and the arrows, 1 to 5 for the bets, and the answers to questions (Y, N, M, D). If a key is already taken, the two actions swap their keys, so every action always has one.
- **Decided (Dec 25, 2026):** Small details of the settings: “Apply” is dimmed until something has changed, and the list stays open after it; the changes on the key page count with the same “Apply”; a row of the key page waits for a letter, and Esc cancels; a button there brings back the default keys; Left and Right move the slider by 10 %; the camera, the chip selection and the menus don't follow the speed; the settings belong to the computer, so a new game keeps them.
- **Decided (Dec 25, 2026):** The settings lie in `settings.toml` next to the save. A missing or broken file means the default settings, and a single value that makes no sense means the default for that value. The console version stays English with its fixed keys.
- **Open:** Details that came up while building the settings: Y and N can't be chosen as keys, because they answer questions; German letters (Ä, Ö, Ü) can. In German, Y still says yes, and J counts as “any other key”, so as no.
- **Replaced:** bets were to be placed with 2D buttons first and with real 3D chips later; now the five bets lie as chips on the table in version 1 (feature 4, part 2), and the 2D bet keys go away then

## Look and camera

The player sits at the table opposite the dealer and sees it through their own eyes; at the table the camera never moves.

- **Decided:** real 3D models for the table, the cards, the chips and the shoe
- **Decided:** one fixed camera at the player's seat, looking across the table at the dealer; the player can't move or turn it
- **Decided:** the dealer is a person: an animated 3D character who deals, flips and collects; in version 1 a still placeholder figure, the animations come right after (planned in detail on Jan 2, 2027, see below)
- **Decided:** a simple casino room surrounds the table, slightly blurred, so the eye stays on the table and the room needs few models
- **Decided:** the style is colorful and stylized, inspired by the polished 3D look of modern Super Mario games. Use original artwork, rounded shapes, soft highlights and contact shadows to give objects depth. Keep the playing surface crisp, with clean edges and readable details even in smaller windows.
- **Wish:** During the graphics pass, check contact shadows under cards and chips, sharper dealer ranks and suit symbols, and subtle lighting that brings out the relief of the gold stitching.
- **Decided:** reference for the feel: the mobile game "Blackjack 17+4: Blackjackist" by KamaGames
- **Decided:** the cards of a hand lie slightly overlapping, as in a casino: each card a bit to the right and away from the player, so the corner with the value stays visible
- **Decided:** the shoe stands on the right (the dealer’s left), the discard pile on the left
- **Decided:** the shoe becomes a transparent dealing shoe, as in a casino; the cards slide out at its front bottom. It needs transparent drawing (blending), which comes with the look
- **Decided (Dec 30, 2026):** the shoe and the holder for the used cards, chosen by the developer:
  - Clear walls on a base of the dark wood of the table's rim, with a thin golden line. The shoe is turned by 30 degrees, so its opening points to the middle of the table. The holder has the same style and is open at the front.
  - Both show the real number of cards, 0.3 mm each: the stack in the shoe gets shorter, the used cards pile up. A yellow cut card sticks out where the shoe will be shuffled. The rules tell the three numbers and nothing else changes in them.
  - Replaced (Dec 30, 2026, the developer wants to see the shuffling): when the shoe is shuffled, the pile of used cards slides over the table into the shoe.
  - Shuffling, chosen after seeing step 1: the used cards and the rest from the shoe come together in the middle of the table, face down. Two stacks fall into each other card by card, two or three times. Then the cut card goes in, and the stack goes back into the shoe. All of it takes about 6 seconds and can be skipped like every movement, but not in the first second. It is only shown when the cut card was reached: at the start of a game the shoe is full and the holder empty. Two rounds.
  - Replaced (Dec 31, 2026, the developer couldn't see a real shuffling in the window): 4 seconds, packets of 4 cards, and a click could skip it from the start. **Decided (Dec 31, 2026):** out of three sketches (washing the cards on the table, riffle, both) the developer chose the riffle: as before, but much slower and card by card.
  - The holder is empty at the start and fills up with every round. Cards that are dealt slide out through the gap below the front pane, never through the glass.
  - The two cards of the main menu slide into the shoe when the game starts, because the holder is empty then.
  - The glass doesn't bend what is behind it and throws no shadow. The dealer's chip tray comes later.
  - It is built in three steps (agreed Dec 30, 2026; before that two, without the shuffling as a step of its own): 1. the glass, the shoe and the holder with fixed numbers, 2. the way through the gap, the real numbers and the empty holder, 3. the shuffling. The developer writes the new files and the big blocks, the assistant the rest. Step 1 is built (Dec 30, 2026, guide `CODEX Output/7 - Kartenschuh 1 - Glas und Schuh.md`), and seen in the window: the developer likes it. It costs about 0.06 ms per frame on the RTX 3080 at 2560 × 1440 and about 1.5 ms on the small AMD unit. Step 2 is built (Dec 30, 2026, guide `CODEX Output/7 - Kartenschuh 2 - Echte Karten.md`) and played in the window (Dec 31, 2026): dealt cards no longer fly through the front pane. Step 3 is built (Dec 30, 2026, completely by the assistant, as the developer wished), and the shuffling was made anew on Dec 31, 2026 (see above): the shuffling, and the used cards glide back into the shoe at a new game and when the player leaves for the main menu. While the cards are shuffled a frame takes about 0.6 ms longer on the RTX 3080 and about 5 ms longer on the small AMD unit, once 15 ms (39 ms without it), both at 2560 × 1440.
- **Decided (Dec 31, 2026):** the dealer's chip tray, chosen from four rendered drafts (wood with 7 or 10 rows, glass, standing stacks):
  - Dark wood with a golden line like the shoe. It stands at the back in the middle, between the holder and the shoe. The chips stand on edge in grooves, one row for each of the seven colors: white, red, green, blue, black, gold and purple.
  - Winnings come out of the row of their color, and lost bets fly into it. Before, both came and went over the upper edge of the picture.
  - The rows change with it: a chip longer for a lost one, a chip shorter for a paid one. A row never gets empty or too full.
  - The developer writes the new file and the big blocks from a guide, the assistant changes the existing lines. The developer handed step 2 over completely.
  - Measured in a draft: with every chip drawn on its own the full tray costs 0.4 ms per frame on the RTX 3080 and almost 10 ms on the small AMD unit. So the rows are to be made of ready rolls of 1, 2, 4, 8 and 16 chips, like the cards in the shoe.
  - At the start the rows are filled differently, about two thirds on average; this isn't saved. A row always has 4 to 24 chips and stays as it is at these limits. A lost double puts two chips in; a surrender puts the bet in and takes a chip with half of it out. The number is only there while a chip flies, chips in the tray have none.
  - When the player leaves the table in the middle of a round, the bet flies into the tray instead of up and away.
  - From the sixth card on the dealer's cards only go to the right and no longer back, because they would touch the tray.
  - It is built in two steps: 1. the tray with its rows, standing still, 2. the ways of the chips, and the rows that change. Step 1 is built (Dec 31, 2026): the developer wrote `chip_tray.rs`, the assistant connected it and wrote the tests; the developer has seen it in the window. Step 2 is built, too (Dec 31, 2026), completely by the assistant, as the developer wished; the developer has seen it in the window as well and is happy with it. The engine didn't change for either step.
  - The chips of a row are rolls of 1, 2, 4, 8 and 16 chips, each a single mesh of only the visible part. The tray costs about 0.1 ms on the RTX 3080 and 1 ms on the small AMD unit. It is drawn before the table, so what it hides costs almost nothing.
  - The golden line of the tray is only a front face. Its narrow upper side sparkled in single pixels.
- **Decided (Dec 31, 2026):** the room, chosen from three rendered drafts (dark with far lights, a small salon with wooden walls, a big casino hall):
  - A big casino hall out of focus: slot machines, other tables and lamps. It is one wide picture on a curved wall, already blurred, so the engine needs neither models nor a blur of its own.
  - A calm, dark red carpet with fine gold. From the seat the carpet is all that is seen of the room, as a strip at the top and in the corners, behind the money and the name of the table.
  - The main menu looks a bit higher than before, so more of the hall is seen behind the title.
  - The developer made both pictures from the assistant's prompts. The second version of the hall replaced the first one: all tables and columns in it stand on one line, so they stand on the carpet of the game.
  - In the draft the room cost 5 to 7 ms on the small AMD unit. Almost all of it went into shadows nobody saw: the wall is higher than the lamp, so the shader searched the shadow map for it, and the carpet filled the whole map. Since then the shader only does that for the table and what is on it (`LOWEST` and the part between `corner` and `size`). The picture is the same to the last pixel. Measured at 1080p with MSAA 4×: small AMD unit 20.5 to 21.8 ms in the main menu and 29.8 to 30.2 ms at the seat, RTX 3080 0.68 to 0.75 ms and 0.82 to 0.87 ms.
  - No window shows more of the wall than 1.7 m from the floor, and about 100 degrees in 16:9. So the assistant cut a flat strip out of the picture, 2 m high on the wall. Since the new view of the main menu (Jan 2, 2027) it is 2.6 m high.
  - The wall stands 5 m around the table, the picture goes over 100 degrees and is mirrored beyond that, so it also fits very wide windows. In 32:9 the slot machines at the right show that it is mirrored. The carpet repeats every 1.5 m without a seam and is darker under the table.
  - Built completely by the assistant (Dec 31, 2026), as the developer wished. The developer looked at it in the window with DLAA the same day, and it stays like this.
  - Known: from the dealer's eleventh card on, the cards would touch the shoe. A hand that long practically never happens.
- **Decided (Jan 2, 2027):** the dealer, chosen from rendered drafts. Steps 1 to 3 are built (see below), the rest isn't:
  - She is a woman in elegant evening wear: a black dress, long ivory satin gloves and golden jewelry, with her hair pinned up. The other drafts were an emerald dress with champagne gloves, a black dress with wine-red gloves, a vest with a bow tie, and before that a man in a vest with and without gloves.
  - She sits behind the chip tray, between the holder and the shoe, with her hands on the cloth beside the tray. At the seat only her hands, her forearms and her waist are in the picture, in every window shape: it ends about 9 cm above the table at z = -0.45, and at table height at z = -0.60.
  - The main menu shows all of her with her head. For that the camera goes back, to (0.38, 0.50, 0.85) looking at (-0.54, 0.25, -0.05); the title doesn't cover her there. In the draft it looked at x = -0.62, but then windows in 16:10 cut off her face. In 4:3 half of her face is still beside the picture. This view came with the placeholder (step 1), because the old one ended at her eyes.
  - Dealing: her hand pulls the card out of the shoe and pushes it off, and the card glides the rest of the way alone. So the arm never covers the bet, and the ways of the cards stay almost the same. Turned down: the hand takes the card all the way to its place.
  - Her hands follow the cards and chips. The game says where a hand is, and the engine works out where the elbow has to be (inverse kinematics). So no ready-made animations are needed, and the speed setting and skipping with a click work as before.
  - The model is made in Blender with MPFB, the MakeHuman extension. Its own parts are CC0, and so are the packs Gloves 01 (with long gloves), Dress 01 and Hair 01 (with buns). Other packs are CC-BY, so every part is checked before it is used. It isn't checked yet whether its skeleton has bones for every finger; that is tried out before step 4.
  - Turned down: Mixamo, because its files must not be passed on by themselves, and in a public repo they would be (read in a copy of Adobe's FAQ in its forum; Adobe's own page couldn't be opened). Bought characters have the same problem. Models made by an AI from a picture: with a free account of Meshy they belong to Meshy (CC BY), and fingers often stick together.
  - The dealer may cost about 3 ms per frame on the small AMD unit, measured after every step. A rough draft of her with 48,000 triangles cost 3.0 ms in today's main menu (21.8 to 24.8 ms) and 2.1 ms at the seat (30.3 to 32.4 ms), at 1080p with MSAA 4×. The draft of the man with 52,000 triangles cost 0.2 ms on the RTX 3080.
  - Measured with the finished step 1 (38,361 triangles, 1080p, MSAA 4×): she costs 3.1 ms in the main menu and 2.2 ms at the seat on the small AMD unit, and 0.1 ms on the RTX 3080. Almost all of it is the shadow pass and the shadows on her; her own triangles cost about 0.3 ms.
  - The whole picture got faster all the same: 13.8 ms in the main menu and 22.9 ms at the seat on the small AMD unit, before step 1 it was 21.8 and 30.3 ms. The coarse shadow map looked at every pixel of the fine one by itself and took about 8 ms there; now it reads four at once. The picture stayed the same. On the RTX 3080 it is 0.57 and 0.71 ms.
  - Solved in step 1: the shadow map ended half way up to the lamp, 47.5 cm above the table, so shadows on her shoulders and head would have had a hard edge. Now it reaches four fifths of the way, 76 cm. And the picture of the hall is cut higher, because the new view looks over the old upper edge.
  - Measured with step 2, at rest and with a hand at the shoe or over the tray: still 3.1 ms in the main menu and 2.1 to 2.5 ms at the seat on the small AMD unit (13.7 and 22.2 to 23.0 ms altogether), 0.57 and 0.72 ms altogether on the RTX 3080.
  - Measured with step 3 at the seat, while she collects the cards: 23.2 ms altogether on the small AMD unit (22.3 at rest) and 0.69 ms on the RTX 3080 (0.66).
  - Known: close up, the soft shadow below her necklace is a bit grainy.
- **Decided (Jan 2, 2027):** the building plan of the dealer. Steps 1 to 3 are built by the assistant (Jan 2, 2027); who writes the others is decided before each step:
  1. Done (Jan 2, 2027) and seen in the window. The placeholder: the lady made of round shapes in code, with a simple face, still, every part an object of its own so it can move later. With her come the new view of the main menu and the higher picture of the hall in Blackjack, and the shadows above 47.5 cm in the engine.
  2. Done (Jan 2, 2027) and seen in the window. Dealing and turning over: the engine works out the arm, Blackjack gives the ways of the hands. How it looks is in the Blackjack concept (The dealer).
     - The arm (`bend_arm`): the game gives the shoulder, the wrist, the lengths of both bones and the side the elbow points to, and the engine says how upper arm and forearm lie. A hand that is too far away stretches the arm and no more. The elbows at rest are exactly where the fixed ones of step 1 were.
     - Every part that moves has a name for the engine (`Object::thing`), so TAA, DLAA and DLSS know where it was before.
  3. Done (Jan 2, 2027) and seen in the window. Collecting the cards into the holder, only in Blackjack (see The dealer in its concept).
  4. The engine loads a model with a skeleton (`gltf`) and bends it, also for the shadows and for TAA, DLAA and DLSS, which have to know how every pixel moved.
  5. The real lady: the developer makes her in Blender, and she replaces the placeholder. The developer starts on her soon; the placeholder gets no more polish (Jan 2, 2027).
  6. Taking and paying chips.
  7. Shuffling.
  8. Breathing, blinking and looking at the player.
- **Wish (Jan 2, 2027), much later:** a more detailed character modeled after a real person who agreed to it. Decided for that case: this character is all rights reserved like the logo and may only be shared as part of the unchanged game, because MIT OR Apache-2.0 would let everyone copy and change how that person looks. The permission has to be in writing and name the game, its downloads and GitHub.
- **Replaced:** the camera was view B, “closer” (chosen from three rendered views). It moves a little further back and looks down more steeply, chosen with rendered views in feature 7 (built Dec 26, 2026, see Wishes for the finished look)
- **Replaced:** the player's chips were to lie as real stacks in front of them. Now they are a number at the top left, and only the five bet chips (and the bet in the betting spot) lie on the table
- **Note:** cards, chips and the table are simple shapes (a thin box, a flat cylinder, a curved table top); most of their look comes from their images (textures) and the light
- **Note:** the dealer needs a skeleton and animations (skeletal animation), and the engine must be able to play them; this is the biggest single part of the look
- **Decided:** The current chips and cards are good enough to continue feature 4.2. Revisit sharpness and edge quality during the graphics pass. Check still frames and moving cards for blur, jagged edges and flicker.
- **Open:** Compare sharper mipmaps (currently `FilterType::Triangle`, candidate `Lanczos3`), texture sampling (current mip bias −0.3), edge smoothing (MSAA), camera angle and card size. Judge the results at the player's seat and across the table.
- **Decided (Dec 25, 2026):** The main menu shows the table from the outside, a second camera view, chosen from rendered pictures: the eye at (0.35, 0.45, 0.6) looks at (-0.44, 0, 0.02); since Jan 2, 2027 it is farther back, so the dealer is in the picture (see above). The picture glides to the seat in about one second, and back the same way when the player leaves for the menu. A click or a key ends the movement at once. At the table the camera still never moves.
- **Decided (Dec 25, 2026):** In the main menu a Blackjack hand and the five bet chips lie on the table as decoration; they have nothing to do with the save. When the game starts, the cards slide back into the shoe (until step 2 of the transparent shoe to the discard pile), and the five chips stay as the bet chips.
- **Note:** The table has its wooden frame and its round side now, and the room is there, too. The view from the outside changed once more with the dealer (see above).
- **Replaced (Jan 2, 2027):** it was open where the dealer character and its animations come from. Now: MPFB for the model, and own code for the movements (see above)

### Wishes for the finished look

Input from Dec 19, 2026. It is inspiration, not a template: an own look with the own textures (felt and wood in `assets/textures/` of the Blackjack repo), nothing is copied. Two screenshots of the reference game show the mood (the table from the seat, the main menu scene); they stay outside the repos.

- **Wish:** the table is a real half-round Blackjack table: the straight side at the dealer, the round side at the player, a wooden frame, a padded rim around it, felt on top with printed lettering and a betting spot in front of the player
- **Wish:** the shoe is a transparent, slanted dealing shoe, the discard pile lies in a transparent holder (decided on Dec 30, 2026, see above); the dealer has a chip tray in front of them (decided on Dec 31, 2026, see above)
- **Wish:** the dealer sits behind the table, between the discard holder and the shoe, with the hands on the table (decided on Jan 2, 2027, see above)
- **Wish:** the game starts with a main menu over the table seen from the outside (built in feature 5)
- **Note:** the print on the felt can name the real rules: Blackjack pays 3 to 2, the dealer draws to 16 and stands on all 17s, insurance pays 2 to 1
- **Decided:** the camera moves back a little and looks down slightly more steeply, so the table’s shape can be seen. How much of the dealer is in the picture doesn’t matter; cards that are easy to read come first
- **Decided (Dec 26, 2026):** the new view from the seat, chosen from three rendered pictures: the eye at (0, 0.62, 0.52) looks at (0, 0, 0.02), about 51 degrees down. The whole table is in the picture. The player's cards are 66 % as wide on the screen as before, the dealer's 91 %, the chips 57 %. Built the same day.
- **Decided (Dec 26, 2026), confirmed with the building plan and built the same day:**
  - The felt is a half circle with a radius of 0.61 m around (0, 0, -0.32); its straight back edge lies at z = -0.36. Around the round side run a padded leather rim (about 6 cm wide, 2 cm high) and a wooden frame.
  - The rim gets the dark brown leather the developer chose, `assets/textures/table-fabric_leather.png`, 1024 × 1024 without a seam. It keeps its own dark brown; black was shown as well. Leather is matte: no strong highlight on the rim, also when the light is built.
  - The wooden frame gets the dark burl wood the developer made, `assets/textures/table-wood.png`, 1254 × 1254. It repeats without a visible edge. It replaced two woods from Poly Haven.
  - The gold print stays a plain gold color for now. The shine comes from light and reflection and belongs to the light and shadows part, with own values instead of a gold texture.
  - The rules are printed in gold along the rim, in English in both languages: “Blackjack pays 3 to 2”, “Dealer stands on all 17s”, “Insurance pays 2 to 1”.
  - The shapes are built in code. The engine gets free shapes made of corners and triangles, and textures that repeat. Loading models from Blender waits for the dealer.
  - The light comes from the engine now. `LEATHER_TINT` and `WOOD_TINT` in Blackjack's `furniture.rs` stay as the colors of the two dark images, because the chosen picture was drawn with them. Two things are still painted: the darker foot of the rim (compared with and without it under real shadows: it stays, the cushion looks flat without it) and the outside of the frame, which gets darker towards the floor.
- **Decided (Dec 27, 2026), light and shadows:** the mood is the “casino lamp”: slightly warm, brightest in the middle, darker towards the rim, clear soft shadows. The developer chose it from three moods drawn with a trial version outside the repos; the others were “soft and bright” and “strong”.
- **Decided (Dec 27, 2026):** The player chooses the edge smoothing in the settings. “Off” is always there, and only the kinds the graphics card can do are offered.
- **Open (Dec 27, 2026), details of light and edge smoothing:**
  - Proposal: one lamp above the table, a bit to the left on the dealer's side. Cards, chips, sign and shoe cast shadows, and a raised chip throws a softer one farther away. Gold shines, chips and wood a little, leather and cloth stay matte.
  - MSAA has the steps 2×, 4× and 8× (built Dec 28, 2026). 4× is the default; the developer agreed after the report and was happy with the edge smoothing in the window, too (Dec 28, 2026). MSAA smooths only the edges, so the artwork of cards and chips stays crisp, and wgpu tells which steps the card can do.
  - Measured with the trial version on the laptop (Intel Iris Xe, which can do all three steps) at 2560 × 1440: 2.4 ms per frame today; with light and shadows 7.8 ms without smoothing, 9.8 ms with 2×, 12.7 ms with 4×, 20.0 ms with 8×. At 1920 × 1080: 5.1 ms without, 8.2 ms with 4×.
- **Decided (Dec 27, 2026):** The kinds of edge smoothing are MSAA, TAA, DLAA and DLSS, next to “Off”. NVIDIA is named at the start of the game and in the credits, and its license is shipped with the game. The game won't be sold. The developer has a PC to test DLSS and DLAA on, and to build there if needed.
- **Decided (Dec 27, 2026):** The developer writes the new code of this part in big steps with a guide; afterwards the assistant edits the existing lines (shared mode). The steps, each with a result that can be seen:
  1. Light: every shape gets the directions its surfaces face (normals), the lamp and the shine; the painted stand-ins for light go away. Built Dec 27, 2026; the developer looked at it in the window and is happy with it. The light alone needs about 1.6 ms per frame at 2560 × 1440 on the laptop.
  2. Shadows: soft shadows of cards, chips, sign and shoe. Built Dec 28, 2026; the developer played with them in the window and had no wish for a change. The lamp is a second camera that draws a map of heights; the shader looks there whether something is in the way. The higher a thing is, the softer its shadow. A second, coarse map skips the places without shadows. Letters and prints throw none. Light and shadows together need about 5.7 ms per frame at 2560 × 1440 on the laptop (7.8 ms in the first trial version).
  3. MSAA, with the row in the settings. Built Dec 28, 2026; the developer looked at it in the window on Windows and was happy with it. How it works:
     - A new file `smoothing.rs` with the kinds (`Smoothing`), the question what the card can do, and the pictures with several samples per pixel. wgpu allows only 4× by itself; 2× and 8× need the feature `TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES`, and a card without it still offers “Off” and 4×.
     - The round corners of the cards are part of the image, not of the shape, so MSAA alone doesn't smooth them. A second shader function, `fs_smooth`, turns their alpha into samples (alpha to coverage).
     - A kind the card can't do becomes the next weaker one. Changing the kind takes about 1 ms, because only the recipes for drawing are made again.
     - Measured with the finished shadows on the laptop at 2560 × 1440: 5.7 ms per frame without smoothing, 7.9 ms with 2×, 11.0 ms with 4×, 18.0 ms with 8×. At 1920 × 1080: 3.8 ms without, 7.0 ms with 4×, 11.2 ms with 8×. Only 8× at the full resolution is a bit too slow for 60 frames per second. A second measurement of the built version at 2560 × 1440 was about 10 % slower in every kind, with the same result.
  4. TAA: how every pixel moved since the last frame, and the mix of several frames. Built Dec 29, 2026 by the assistant; the developer looked at it in the window on the PC and is happy with it. Decided the same day:
     - The assistant builds this step; the developer writes along again at DLSS and DLAA.
     - Moving cards and chips stay sharp and leave no trail; their edges may be a bit rougher while they move. What lies still gets completely smooth.
     - The picture is sharpened a little afterwards, so the numbers on cards and chips stay easy to read.
     - MSAA 4× stays the default at the first start, and TAA can be chosen in the settings.

     How it works:
     - The camera shifts by at most half a pixel in every frame, in 64 places that fill a pixel evenly (a Halton sequence).
     - Every object can name the thing it belongs to (`Object::thing`, for example `("card", 17)`). The game builds its objects again in every frame, and with the name the engine knows where each one was before. The parts of a thing are told apart by their order. Things that never move, and prints on something else, have none.
     - A second picture holds how far every pixel moved. DLSS and DLAA need the same, together with the depth and the shift of the camera.
     - Every pixel of the mix counts how many frames are in it. The faster something moves, the fewer count, so nothing stays behind where a card was. While something moves, a color that isn't in the new frame anymore is pulled to the nearest one that is.
     - When nothing has changed for 8 frames, all of them count the same, and after 72 the mix is done and stays as it is. Without that end the picture got darker within a minute, because the graphics card rounds every new frame down a tiny bit.
     - The two transforms of an object are sent as three rows each. So they fit into the 128 bytes of immediates every graphics card has.
     - Measured on the PC at 2560 × 1440. RTX 3080: 0.9 ms per frame without smoothing, 1.0 ms with MSAA 4×, 1.1 ms with TAA and 1.2 ms while something moves. The small AMD graphics unit in the processor: 33.0 ms without, 36.9 ms with MSAA 4×, 36.5 ms with TAA and 40.0 ms while something moves. Not measured on the laptop yet.
  5. DLSS and DLAA on the PC, with NVIDIA's logo and license. In progress.
     - DLAA is built (Dec 29, 2026). The developer played with it in the window on the PC: everything works, and DLAA is the favorite of all kinds. The developer wrote `dlss.rs` and the number of the game in Blackjack, the assistant corrected a few slips and connected it. All 216 tests pass with and without the feature `dlss`, and pictures from a scratch copy match the planned ones exactly. The start picture and the credits are still missing.
     - DLSS is built (Dec 29, 2026), and the developer looked at it in the window on the PC, too. Every kind looks good in its own way; TAA looks very good as well. The developer wrote the last functions of `dlss.rs`, `set_dlss_quality` and the setting in Blackjack from the guide; the assistant added the row in the menu, its texts and three tests. All 219 tests pass with and without the feature, and pictures match the planned ones exactly. NVIDIA says how small the table is drawn, and everything else follows from that. `Frame` tells the shader how much sharper images are read, because a smaller table would pick images that are too small.
     - Decided Dec 29, 2026: DLAA and DLSS are both built, although DLSS probably won't make this game faster: NVIDIA measured about 1 ms per frame for DLSS alone on an RTX 3080 Ti at 2560 × 1440, and the whole table takes about 1 ms on the developer's RTX 3080. DLAA is there for the better picture.
     - The row “Edge smoothing” offers DLAA and DLSS after TAA. With DLSS a second row appears for its quality. Without a card that can do it none of this is shown.
     - The start picture and the credits with NVIDIA's logo belong to this step and are built after the technique works. The assistant builds the credits.
     - Decided Dec 29, 2026, how the game starts: first NVIDIA's logo for about 2 seconds (only in builds with the feature `dlss`), then the Loadout Lab intro as a video with sound, then the main menu. Details are in the Blackjack concept, Start of the game. It is built the same day, but NVIDIA's part shows only its background so far.
     - NVIDIA's logo itself is still missing. It must not be redrawn, and no official download was found (looked for on Dec 29, 2026: NVIDIA's website, the DLSS SDK and its guide). So the file is asked for together with the approval. The license says that no answer within 10 business days means no. In NVIDIA's forum many developers report that the address in the license rejects mails; NVIDIA's moderator wrote on Dec 4, 2026 that they work on it, without a date. The other ways are the form at developer.nvidia.com/sw-notification, DLSS-Support@nvidia.com and that thread. Nobody there reported an approval so far (Dec 29, 2026). The text for the request and two samples are in `CODEX Output/NVIDIA-Anfrage`; the developer sends it.
     - For the credits: NVIDIA's guide (sections 4.2.3 and 9.6) also asks for the license texts of the third-party software inside `nvngx_dlss.dll`. If the game's files are signed one day, NVIDIA's own signature on that file has to stay (section 4.2.2).
     - Both are only built with the cargo feature `dlss`, which is off by default. So GitHub and the laptop need nothing from NVIDIA. Without it `no_dlss.rs` stands in for `dlss.rs`.
     - A game gives its number for NVIDIA with `Game::id`. Without a number, an RTX card, Vulkan or NVIDIA's file next to the game the card is opened the usual way, and DLAA and DLSS are missing in the list. If one of them was saved, it becomes TAA there.
     - TAA, DLAA and DLSS share what a frame needs (`Fresh` in taa.rs): colors, motion, depth and the shift of the camera.
     - An alpha with DLAA or DLSS is only published with the start picture, the credits and NVIDIA's approval. Commits and alphas without the feature are fine before.
     - Measured in a scratch copy on the RTX 3080 at 2560 × 1440 with a still table: 0.9 ms per frame without smoothing, 1.1 ms with TAA and 2.3 ms with DLAA. The edges of a moving card are smoother than with TAA. A still picture keeps changing by a tiny bit (at most 6 of 255), unlike with TAA.
     - DLSS measured the same way: 2.0 ms with “Quality” (1707 × 960 pixels), 1.9 ms with “Balanced” and 3.0 ms with “Performance”, where NVIDIA uses a bigger network. So DLSS doesn't make this game faster, and “Performance” is the slowest of them all.
     - Images are read sharper by −0.8 with TAA, and by what NVIDIA suggests with DLAA (−1.0) and DLSS (−1.58 to −2.0). Prints and letters are read sharper as well since then; before that they got blurry with DLSS and a little with TAA.
     - Known: Vulkan's own checks report `VUID-VkImageMemoryBarrier-oldLayout-01197` when “Performance” starts. The picture in question belongs to NVIDIA's library, not to the engine, and nothing is wrong on the screen.
     - The crate `dlss_wgpu` 7.0.0 and NVIDIA's DLSS SDK 310.9.16 may be used; the developer accepted NVIDIA's license. The SDK lies only on the PC, never in a repo.
- **Note (Dec 27, 2026), what the kinds after MSAA need:** TAA, DLAA, DLSS and FSR 3 all calculate from several frames. The engine has to tell for every pixel how it moved since the last frame (motion vectors) and shift the camera a little every frame. Both are there since TAA (Dec 29, 2026).
  - DLSS and DLAA: the crate `dlss_wgpu` 7.0.0 fits wgpu 31, but works only with Vulkan and needs an NVIDIA RTX card, so it can't be tested on the laptop. NVIDIA's library must be shipped with the game under its own license (not MIT/Apache), the NVIDIA logo must be shown on a splash screen and in the credits, and NVIDIA must be told before a commercial release.
  - FSR 3: the crate `wgpu-ffx` calls itself early and experimental and needs wgpu 29, so it doesn't fit yet.
- **Decided:** use black patterned cloth with a glossy gold print. The 60 × 110 mm oval with shaded gold stitching sits between the player’s cards and the dealer. All four printed suit symbols face the player. The oval stays unlit.
- **Replaced:** the earlier table top used golden cloth.
- **Decided:** the main menu holds Continue, New game, Options, Statistics and Quit; Continue uses the save and is dimmed without one
- **Wish:** the five bets lie on the table as chips. With the mouse a click chooses one (it rises) and a click on the selected chip or the betting spot places it. With the keyboard 1 to 5 stay as they are (one press places the bet); in addition Left and Right cycle through the chips and Space or Enter places the selected bet. The engine reports Left and Right (`Key` in `input.rs`). Built in 4.2.5
- **Wish:** the buttons for hit, stand, double, surrender and split are at the bottom left, without any extras like autosplit (built in feature 4, part 1)
- **Replaced:** Feature 3 animated only the result numbers. Feature 4, part 2 keeps those numbers and adds moving chips.
- **Decided:** Blackjack positions chips one behind the other for doubles and with their hands for splits, keeping the original betting oval. Chips slide to the player on wins and pushes, to the dealer on losses and surrender. Blackjack uses gold for the all-in and purple for insurance so it stands out from the white betting chip. Both special chips always lie ready on the player's side, at the left edge (decided Dec 26, 2026; before, at the dealer), and insurance gets no printed spot. Details are in the Blackjack concept, Notes from playing and Bet chip design.
- **Note:** the green number is the win alone (for example 100); the total gets the bet back at the same moment. A push shows no number
- **Wish, later (a lot of work):** the player gets hands that are only visible during an animation: they throw the chip into the betting spot and make the casino hand signals (tapping the table for hit, waving the flat hand for stand, and so on). It needs the same skeletal animation as the dealer, so it comes after the dealer

## Art

The card art for version 1 is done; the rest of version 1 uses simple placeholder shapes. Where the final art comes from is still open.

### Assets in version 1

All game assets live in the Blackjack repo under `assets/` (the engine knows no game art). Sources and licenses are in `assets/CREDITS.md`.

- `cards/`: 53 card images, 750 × 1050 PNG, transparent background, rounded corners; named like the code (`two_hearts.png` … `ace_spades.png`, `back.png`). Made by Florian from 11 parts generated with Nano Banana 3 (openly marked as AI art) and put together by `cards/build_cards.py`. Face cards in the logo look: king as ruler, queen as scientist, jack as soldier; new pictures with more realistic faces since Dec 29, 2026: the figure without a background, looking out of a gold frame at the top; the symbols have an engraved pattern since then
- `chips/`: seven transparent PNGs: five for the bet chips, `gold.png` for the all-in and `purple.png` for insurance. Blackjack draws five discs during betting. Click a chip twice or confirm a selection on the oval.
- `fonts/Fredoka-Variable.ttf`: the font (SIL Open Font License), used for the values on the cards
- `fonts/NotoSerifDisplay-Black.ttf`: a second font (SIL Open Font License), only for the money at the top left
- `fonts/Fredoka-Medium.ttf`: the same font in one fixed weight (500), used for all texts in the graphic version; `fontdue` can’t choose a weight from a variable font. Made with `fonttools varLib.instancer Fredoka-Variable.ttf wght=500 wdth=100 --update-name-table -o Fredoka-Medium.ttf`
- `textures/table-wood.png` (table frame) and `textures/table-fabric_leather.png` (padded rim), both made by the developer with ChatGPT, and `textures/gold-line.png` (a golden line with soft edges, made with a few lines of Python, for the print along the rim). `textures/table-fabric.jpg` (black patterned cloth, 1024 × 1553). Blackjack tiles a PNG copy of Floral Jacquard (Poly Haven, CC0) over the table.
- `lang/en.ftl` and `lang/de.ftl`: all texts of the graphic version in English and German
- Nothing else is downloaded: chips, table shape, shoe and a still dealer figure are simple shapes, built in code or in Blender
- Done (Dec 29, 2026): the faces of the face cards are more realistic
- **Decided (Dec 27, 2026):** all artwork made by the developer is MIT OR Apache-2.0 like the code. Only the Loadout Lab logo stays all rights reserved; in Blackjack it is on the card back and in the `logo_3d` files. Fonts and the cloth from Poly Haven keep their own licenses

- **Decided:** For feature 4, part 2, build the chip shapes in code with rounded edges, a slightly raised rim and a shallow recess in the center. Blackjack supplies the artwork and bet values.

### Sources to look at

Prices come from the shop listings found on Dec 15, 2026.

| Source | What it is | Cost | License |
| --- | --- | --- | --- |
| [Kenney Playing Cards Pack](https://kenney.nl/assets/playing-cards-pack) | 2D pixel-art cards, 270+ images | free | CC0 |
| [Poly Haven](https://polyhaven.com/license) | Textures (wood, cloth), lighting (HDRIs), 3D models | free | CC0 |
| [Mixamo (Adobe)](https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html) | Rigged 3D characters and animations; rigs own humanoid characters automatically | free with an Adobe ID | royalty free in commercial games, as long as the files are part of the game; not used, because the files would lie open in the repo |
| [MakeHuman / MPFB](https://static.makehumancommunity.org/assets/assetpacks.html) | Extension for Blender: people with a skeleton, made with sliders; packs with clothes, gloves and hair. Chosen for the dealer (Jan 2, 2027) | free | its own parts and some packs CC0, other packs CC-BY |
| [Ultimate 3D-Playing card asset pack (itch.io)](https://aarnituli.itch.io/card-game-asset-pack) | 3D cards with 52 faces, 2 backs, chips | from $3.50 | see page |
| [Poker Chips (CGTrader)](https://www.cgtrader.com/3d-models/sports/game/casino-chip-3d-model-green-poker-chip) | 3D chips in 5 colors | $4.99 | royalty free |
| [Poker Chips and Playing Cards Bundle (CGTrader)](https://www.cgtrader.com/3d-model-packs/poker-chips-and-playing-cards-bundle) | 3D card deck and chips | $10 | royalty free |
| [PBR Assets – Casino Tables (Unity Asset Store)](https://marketplace.unity.com/packages/3d/props/interior/pbr-assets-casino-tables-178748) | 3 tables, chips, cards, dice | $18 | Unity standard EULA; the page says not for gambling games |
| [Fab (Epic)](https://www.fab.com/cla) | Large marketplace for 3D assets | varies | Fab Standard License, usable in any engine |
| [Nano Banana 3 (Google)](https://blog.google/innovation-and-ai/models-and-research/gemini-models/nano-banana-3/) | AI images: card faces and backs, chip and table textures (2D only, no 3D models) | in the Gemini app | [Google claims no ownership](https://ai.google.dev/terms); AI art must be disclosed on Steam |

- **Decided:** a colorful, stylized look (see Look and camera); all art must fit this one style
- **Decided:** only art whose license allows selling the game on Steam
- **Note:** some casino packs exclude gambling games, even simulated ones
- **Decided (Dec 26, 2026):** the developer makes new textures with ChatGPT and Nano Banana 3. Nothing from Poliigon: its license doesn't allow the files in an open-source repo.
- **Open:** own work, bought packs, free packs, AI images, or a mix; the stylized look narrows the choice (realistic packs won't fit). The final table gets stylized, tileable textures (for example made with Nano Banana in the same style words as the cards) or plain colors, since the soft, glossy toy look comes mostly from shapes and light

## Sound and music

The game has sound effects and classical or jazz music; the settings have three volume sliders: overall, music and game sounds. Audio comes after version 1.

| Moment | Rule events | Slider | Source to look at |
| --- | --- | --- | --- |
| A card is dealt or drawn | Dealt, Hit, Doubled, DealerDraws | Game sounds | [Kenney Casino Audio](https://kenney.nl/assets/casino-audio) (CC0, 50 files) |
| A card flips | DealerReveals | Game sounds | Kenney Casino Audio |
| The shoe is shuffled | Reshuffled | Game sounds | Kenney Casino Audio |
| Chips are placed | BetPlaced, Doubled, InsuranceTaken | Game sounds | Kenney Casino Audio |
| Chips are paid out or taken | HandSettled, InsuranceWon, InsuranceLost | Game sounds | Kenney Casino Audio |
| A hand splits | Split | Game sounds | Kenney Casino Audio |
| A hand is finished | Stood, Bust, TwentyOne | Game sounds | open |
| Blackjack | BlackjackSettled | Game sounds | a short jingle; [Kenney Music Jingles](https://kenney.nl/assets/music-jingles) (CC0, 85 files) |
| Buttons and menus | (UI, no rule event) | Game sounds | [Kenney UI sounds](https://opengameart.org/node/12394) (CC0, 51 files) |
| Music | – | Music | Classical: public domain recordings from [Musopen](https://musopen.org/); jazz: open |

- **Decided:** sound effects and music; no casino murmur in the background
- **Decided:** every sound belongs to a moment the rules already report as an event, so the engine plays it together with the matching movement
- **Decided:** three volume sliders: overall, music, game sounds. The overall one comes first, together with the intro; the other two follow when there is music and there are game sounds (Dec 29, 2026)
- **Decided:** the music goes towards classical and/or jazz
- **Note:** old classical pieces are free, but most recordings of them are not; only recordings released for free use (like Musopen's) can go into the game
- **Open:** where jazz music comes from (free libraries, bought, commissioned)

### Video for the intro (Dec 29, 2026)

- **Decided:** the format is WebM with VP9 for the picture and Opus for the sound. Both are free to use. MP4 usually holds H.264 and AAC, which are patented
- **Decided:** `vp9dec` 0.2.0 (MIT) for the picture, `opus-pure` 0.2.7 (BSD-3-Clause) for the sound and `matroska-demuxer` 0.8.3 (Zlib, MIT or Apache-2.0) to unpack the file. All three are pure Rust. They are young, so their versions are pinned: a new one is only taken after a look at it
- **Decided:** `kira` 0.12 (MIT or Apache-2.0) sends the sound to the speakers. It can also do what music and game sounds will need later: several sounds at once, loops and fading. On Linux it needs a package for building (`libasound2-dev` on Ubuntu)
- **Decided:** the sound sets the pace. A picture that comes too late is skipped and the sound goes on, so both never drift apart. The pictures follow when they are more than 0.04 s off
- **Decided:** `Engine::play_video` keeps the whole file in memory, so it is meant for short videos. A thread unpacks the pictures up to 8 ahead of their time
- Tried out in a scratch copy with Blackjack's intro (2560 × 1440, 60 frames per second, 6 seconds): `vp9dec`, `rusty_vp9` and `vp9-mt` give exactly the same 360 pictures, and three of these pictures look the same in a browser. The colors are BT.709 with limited range. Both Opus decoders give the same sound; `opus-pure` needs 10 ms for all of it, `opus-decoder` 1.1 seconds
- Measured on the PC (Ryzen 9 9900X) with `vp9dec`: 2.3 ms per picture, the slowest 5.4 ms; with one processor core 6.3 ms, the slowest 14.8 ms. There are 16.7 ms for each. Without AVX2, as on very old processors, 7 of 360 pictures come too late. Not measured on the laptop yet
- Measured on the PC with the finished code in real time (2560 × 1440, 60 frames per second): all 360 pictures come exactly once, with the RTX 3080 (with and without sound) and with the small AMD graphics unit, where one was missing in an earlier run. The pictures are at most 17 ms behind the sound. The sound was tested with volume 0 only
- A computer that is much too slow can only go on at a complete picture, because the others hold just the difference to the one before. The intro has one about every 2 seconds. With an artificial brake of 30 ms per picture it stands still twice for 1 to 1.2 seconds, but still ends after 6 seconds
- The colors differ from the ones in the file by 0.2 of 255 on average, and by 0.6 at most

### Loading screen (Dec 29, 2026)

- The reason: the window was visible before anything was drawn. Windows showed it white, first in the size 800 × 600 and then over the whole screen, for as long as loading took
- Measured on the PC until the first frame: 1.1 s without NVIDIA (0.4 s for the graphics card, 0.8 s for the files) and 3.5 s with the feature `dlss` (2.7 s for the card, because NVIDIA's library starts then). Files over the network can take 3 s longer the first time
- **Decided:** a game can show a small window without a frame while it loads, with a picture and a bar. It is 1280 × 720 points big and takes at most 70 % of the screen. The game chooses the picture and how the bar looks
- **Decided:** nothing ever waits just so the loading screen can be seen. It goes as soon as the game is ready
- **Decided:** `softbuffer` 0.4 (MIT or Apache-2.0, from the makers of `winit`) puts the picture into the window, because the graphics card isn't open yet
- The bar counts the textures. Nobody tells how far opening the card is, so there it goes by the usual time, and slower and slower if it takes longer
- Loading runs in a thread, so everything in a game has to be `Send`. The sound starts on the main thread with the first frame
- When the player closes the loading screen, the program ends as soon as the thread is done, because opening the card can't be stopped halfway
- Between showing the small window and its first picture there are 1 to 3 ms. So a single empty frame is still possible there

## Version 1 and later

Version 1 is the smallest engine that runs the whole Blackjack game with simple placeholder art. Real art, sound and Steam come after.

**Version 1 – build order**

1. Done: a window opens on Linux, runs frames and closes cleanly
2. Done: the 3D foundation: wgpu, shader, meshes, the fixed camera at the player's seat, depth, a place (transform) for every object; light waits for the look
3. Done (Dec 19, 2026): feature 1, the cards on the table: the 53 card images as real cards with face and back, at the dealer’s and the player's places
4. Done (Dec 19, 2026): feature 2, one round of Blackjack. Part 1: whole rounds with the keys of the console version, insurance, Last chance, the question about a smaller table, game over and saving; chips, bets, totals and messages as text. Part 2 (only the Blackjack repo): the start with welcome back or name entry, the table choice (T) and the statistics (I)
5. Done (Dec 19, 2026): feature 3, movement: cards slide out of the shoe and flip at their places, the hole card flips at the reveal, cards are collected to the discard pile, the result numbers glide out of the bet; any key finishes the movement
6. Feature 4, the mouse and the new table screen, in two parts:
   - Part 1 (done Dec 20, 2026): the mouse in the engine, buttons on every screen, the new layout, the first settings screen and the quit question
   - Part 2 (built Dec 25, 2026; still open: whether “Double!” and “Split!” can go away): the five bets as 3D chips on the table (a click chooses one and it rises, a click on the selected chip or the betting spot places it; 1 to 5 place a bet at once; Left and Right cycle through the chips, Space or Enter confirms a selection). The engine provides horizontal plane intersections and reports the arrow keys. Blackjack handles hit testing, selection and wraparound. 4.2.7 is implemented without engine changes: the flight to the betting spot and the return of all five chips (details in the Blackjack concept, Bet chip design). The developer has checked it in regular play. 4.2.8, tidying up the messages at the table, is implemented in the Blackjack repo only and checked in a short regular game; rare cases are still to be seen (list in the Blackjack concept). 4.2.9, the payouts, is implemented in the Blackjack repo only and checked in regular play. So is 4.2.10 (doubles, splits and the bet label at the oval). 4.2.11 (insurance, and an all-in the player can choose before any round) is implemented in the Blackjack repo only; the developer checked it in two test versions with prepared cards.
7. Done (Dec 25, 2026): feature 5, the main menu over the table seen from outside (Continue, New game, Options, Statistics, Quit); it replaces the welcome back screen (see Blackjack on the engine, and Look and camera). The steps:
   - 5.1: the engine reports Up and Down
   - 5.2: the menu with its five buttons, the name entry with the note about the old save, and game over with Main menu
   - 5.3: the view from the outside, the decoration, and the glide to the seat and back
8. Done (Dec 25, 2026), checked by the developer: feature 6, the settings file (TOML): keys, language with German, speed, window mode and resolution; the menu at the table (see Blackjack on the engine, and Platforms and Steam). The steps:
   - 6.1: the settings file, the list with Apply, and the language with the German texts; Options in the main menu works
   - 6.2: the speed slider; the engine reports whether the mouse button is held, so the slider can be dragged
   - 6.3: window or fullscreen, and the size of the window; the engine needs both before it opens the window
   - 6.4: the page with the nine keys; every text that names a key shows the chosen one
   - After the developer's first look: the menu at the table with a tidier top right, and the resolution in fullscreen
9. Done (Dec 26, 2026), checked by the developer on the laptop, and on Windows together with the new look (Dec 28, 2026): the notes from playing `v0.4.0-alpha`: VSync and the frame rate in the engine and the settings, and the tidier table with the special chips on the player's side (see Notes from playing in the Blackjack concept)
10. **In progress:** feature 7, the look. Built (Dec 26, 2026) and seen in the window: the half-round table (wood frame, padded rim, felt with print and betting spot) and the new camera. Built (Dec 27, 2026) and seen in the window: the displays around the table, with a sign for the bet, raised buttons and a small table as a button (see the Blackjack concept). Built (Dec 28, 2026) and seen in the window, also on Windows: the casino lamp, the soft shadows and MSAA. Built (Dec 29, 2026) and seen in the window on the PC: TAA. DLAA and DLSS are built and seen in the window on the PC, too (Dec 29, 2026). The loading screen and the start of the game with the intro, its sound and the volume are built and seen in the window on the PC as well (Dec 29, 2026). Blackjack's menus got a new look on Dec 29, 2026, without a change in the engine. Blackjack's credits are built since Dec 29, 2026, without a change to the engine. In progress since Dec 30, 2026: the transparent shoe and the discard holder; all three steps are built and were tried in the window; the shuffling was made anew after that, and the developer is happy with it (Dec 31, 2026). After that NVIDIA's logo, once it is there. The dealer's chip tray is built since Dec 31, 2026, without a change to the engine, and seen in the window. The room is built since Dec 31, 2026 and seen in the window. The last big part is the dealer, planned on Jan 2, 2027 (see Look and camera). Its step 1, the still placeholder, is built and seen in the window the same day; the next one is step 2, dealing and turning over
11. Then the same build on Windows (a first debug build already ran on Dec 24, 2026, and a release build with the new look on Dec 28, 2026; the finished download still has to be tested there; the finished Linux download ran on Dec 26, 2026)

**Later versions** (Open: order and content)

- Real art: card faces, card back, chips, table, the casino room; the dealer as an animated character
- Sound effects and music with their volume sliders
- Controller and Steam Deck
- Steam: achievements from the statistics, Steam Cloud for the save files
- For Solitaire: card piles, drag and drop, undo, one deck without a cut card
- **Decided:** version 1 is the smallest engine that runs Blackjack; everything else comes later
- **Decided:** version 1 is a playable game with cards and chips; it doesn't have to be perfect. Placeholder art, a still dealer figure and no sound are fine

## Platforms and Steam

The engine runs on Windows and Linux from version 1; Steam features come in a later version.

- **Decided:** Windows and Linux; players get the compiled game and don't need Rust
- **Decided:** no real money; chips are never sold
- **Decided:** the 3D view fits any window size; labels are planned for 1920 × 1080 and scaled to the window, as big as possible and in its middle; `window_corners` tells a game where the real corners are
- **Decided (Dec 25, 2026):** The game runs in a window or in fullscreen, on screens up to 4K. The player can choose the usual 16:9 resolutions 1280 × 720, 1366 × 768, 1600 × 900, 1920 × 1080, 2560 × 1440, 3200 × 1800 and 3840 × 2160, but nothing above the highest resolution of the screen. The picture always fills the whole screen.
- **Decided (Dec 25, 2026):** The game never switches the screen itself. In fullscreen the 3D picture is calculated in the chosen resolution and stretched over the screen; texts always use the full resolution, so they stay sharp.
- **Decided (Dec 25, 2026):** Small details of the resolution: the first fullscreen uses the one of the screen. A screen of another shape also offers its own, as the biggest one; the 3D picture keeps the shape of the screen, so nothing gets squeezed. The window and fullscreen each keep their own choice. A window has the same sizes, but only those smaller than the screen, because the title bar needs room.
- **Replaced (Dec 25, 2026):** Fullscreen always used the resolution of the screen, and a window had four sizes up to 2560 × 1440.
- **Decided (Dec 25, 2026):** The window can still be dragged to any size, but only the size chosen in the settings is kept for the next start. The sizes are counted in points: where Windows makes everything bigger, the window grows with it.
- **Decided (Dec 26, 2026):** VSync can be switched on and off, and the frame rate can be limited to 30, 60, 120 or 240 frames per second, or not at all. With both, the smaller number counts. VSync on and no limit is the default of the engine, so the screen sets the pace. Blackjack starts with VSync on and 60 frames since Dec 29, 2026. Both count at once after “Apply”.
- **Decided (Dec 27, 2026):** About 60 frames per second are enough. If the game falls below that and no feature should be given up for it, the engine is optimized first, before anything new is developed.
- **Replaced (Dec 26, 2026):** The engine took the first way of showing pictures the driver offers and expected it to be VSync. Which one comes first depends on the system, so VSync wasn't sure.
- **Decided (Dec 27, 2026):** Windows players get a signed installer that can be offered for download anywhere, without the Microsoft Store. The plan and its open points are in the Blackjack concept (Windows installer and signing)
- **Note (Dec 27, 2026):** NVIDIA's library for DLSS and DLAA isn't open source. Before a signing certificate for open source is bought, it has to be clear whether it may be shipped with the game
- **Open:** a native Linux build, or Linux and Steam Deck players run the Windows version through Proton
- **Open:** controller and Steam Deck support
- **Open:** which Steam achievements (the statistics are already counted) and Steam Cloud for `save.json` and `stats.json`

Notes from the Blackjack concept: the Steam Direct fee is $100 per game, paid back once the game earns $1,000. Simulated gambling with free chips is allowed, but it raises the age rating.

## Open questions

The big choices are made: the engine is built on winit and wgpu, 2.5D means 3D models seen from one fixed camera, settings are TOML, texts are Fluent. These questions are still open.

| # | Question | Options | Proposal |
| --- | --- | --- | --- |
| 1 | Where the dealer character and its animations come from | Mixamo (free); a bought character; own model in Blender | Decided (Jan 2, 2027): made in Blender with MPFB (CC0), moved by own code |
| 2 | Where the final art comes from | See Art | Open |
| 3 | Where jazz music comes from | Free libraries, bought, commissioned | Open |
| 4 | How the main menu reaches the seat | The picture glides to the seat, or cuts | Decided (Dec 25, 2026): it glides |
| 5 | Window modes | Windowed, fullscreen, a few fixed sizes | Decided (Dec 25, 2026): a window with fixed sizes, or fullscreen with a chosen resolution up to the one of the screen |
| 6 | Controller and Steam Deck | Yes or no, and when | Later version |
| 7 | Where the card types live | In the Blackjack library; in the engine; in a small crate `cards` | A small crate `cards` without graphics, when Solitaire starts |
| 8 | Steam features | Which achievements; Steam Cloud for the save files | Later version |
| 9 | Pinning the engine version | Branch `main`, or git tags | Git tags, once a game should stay stable |

## Code (Dec 26, 2026)

Cargo package `loadoutlab-engine`, a library, edition 2024, `publish = false` (used as a git dependency, never published on crates.io). Crates: `winit` 0.30 (`ApplicationHandler`), `wgpu` 31, `pollster` 1, `bytemuck` 1, `glam` 0.34 (camera functions live in `glam::camera`), `image` 0.25 (png only), `fontdue` 0.9, `fluent-bundle` 0.16, `unic-langid` 0.9, `toml` 1, `sys-locale` 0.3. For the video and its sound: `matroska-demuxer` 0.8.3, `vp9dec` 0.2.0, `opus-pure` 0.2.7 (these three in exactly this version) and `kira` 0.12. For the loading screen: `softbuffer` 0.4. Only with the feature `dlss`: `dlss_wgpu` 7 and `uuid` 1.

| File | What it holds |
| --- | --- |
| `src/lib.rs` | The public API (`Game`, `run`, `Engine`, `Key`, `Label`, `Anchor`, `FontId`, `Plate`, `Picture`, `MeshId`, `Vertex`, `Object`, `Pose`, `Move`, `Mover`, `ease_in_out`, `TextureId`, `Light`, `Shadow`, `Shine`, `Smoothing`, `Texts`, `TextValue`, `SettingsFile`, `SettingValue`, `system_language`, `WindowMode`, `Screen`, `glam` re-exported); `run<G: Game>(title)` opens the window as `Game::window()` says (a default for games without settings) hidden, loads the game in a thread (`load`), shows the window with its first frame (`begin`) and runs the event loop; frame time is capped at 0.1 s so nothing jumps after a pause; with a frame rate limit it waits for the planned time of the next frame |
| `src/pace.rs` | `Pace`: when the next frame may start with a frame rate limit; a late frame is not made up for |
| `src/input.rs` | `Key`: `Char(char)` as typed (follows the keyboard layout; Space is `Char(' ')`), `Enter`, `Escape`, `Backspace`, `ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`; other keys are never reported |
| `src/engine.rs` | `Engine` with `objects`, `plates`, `pictures` and `labels`; `load_texture`, `load_tiles`, `load_decal`, `solid_texture`, `glass_texture`, `point_at_height`, `text_texture`, `white`, `rectangle`, `cuboid`, `mesh`, `rounded_disc`, `set_camera`, `set_light`, `set_shine`, `load_font`, `screen_position`, `window_corners`, `label_width`, `label_size`, `mouse`, `mouse_held`, `label_at`, `plate_at`, `set_window`, `set_vsync`, `set_frame_rate`, `smoothings`, `set_smoothing`, `screen`, `play_video`, `video_plays`, `stop_video`, `set_volume`, `blackout`, `close` |
| `src/object.rs` | `Object`: mesh, texture, transform (`Mat4`) and the `Thing` it belongs to, if it can move; only data |
| `src/arm.rs` | `bend_arm`: where upper arm and forearm lie when a hand is at a place. Shoulder, elbow and wrist are a triangle with three known sides; the game says to which side the elbow points |
| `src/motion.rs` | `Pose` (position, rotation; `between` with lerp and slerp), `Move` (target, seconds, an optional lift as an arc; `through` gives it a way of other poses, followed at one speed measured by length), `Mover` (a queue of moves; `update`, `finish`, `is_moving`), `ease_in_out` (smoothstep) |
| `src/label.rs` | `Label` (text with `\n`, position, anchor, size, font, color, plate) and `Anchor`; `Label::PADDING` is the space around the text; units are a 1920 × 1080 screen, (0, 0) top left |
| `src/plate.rs` | `Plate`: a colored rectangle with round corners (center, size, color, and `shades` for a gradient in the upper and one in the lower half) in the units of the labels, drawn under all labels; `contains` |
| `src/picture.rs` | `Picture`: an image on the screen (texture, center, size, color to tint it), drawn over the plates and under the labels |
| `src/settings.rs` | `SettingsFile`: groups of names and values in a TOML file; `load` (a missing or broken file is empty), `store` (a temporary file first, then renamed), `text`, `number`, `flag`, `set`; `system_language()` gives the language of the computer (`de`, `en`) |
| `src/window.rs` | `WindowMode`: a window with a size in points, or the whole screen without a frame, with a resolution for the 3D picture; changes the open window and puts it in the middle of the screen; `Screen`: how big the screen is, in pixels and in points; `Canvas`: the window as the graphics card needs it, also from another thread |
| `src/scene.rs` | The 3D picture in another resolution than the window's: how many pixels it gets (`size`: the shape of the window, never more than the window has), the picture itself, and stretching it over the window |
| `src/font.rs` | `Fonts`: the outlines of all loaded fonts and one 2048 × 2048 atlas, letters drawn the first time they are needed; no kerning. `FontId` names a font, the default is the first one |
| `src/overlay.rs` | Draws the game's plates, then the pictures, the labels and the blackout after the 3D pass or the video: plates with round corners, then the letters on whole pixels, every line centered, alpha blending |
| `src/webm.rs` | `read` unpacks a WebM file: the pictures still packed (`Packet`), the sound ready to play |
| `src/video.rs` | `Video` plays such a file: a thread unpacks the pictures ahead of their time, `Clock` follows the sound, and `skip_late` lets a slow computer go on at the last complete picture |
| `src/sound.rs` | `Speakers`: opened with the first sound, silent without loudspeakers; how loud everything is; `Playing` tells how far a sound has come |
| `src/projector.rs` | `Projector` puts a picture of the video into the window, as big as it fits, with black around it |
| `src/loading.rs` | `LoadingScreen` and `Bar`, what a game chooses; `Splash`, the small window, drawn by the processor; `Progress`, which the thread that loads counts up |
| `src/texts.rs` | `Texts`: a Fluent bundle; `load`, `get`, `with`; a missing name shows the name itself |
| `src/texture.rs` | Textures as `Rgba8UnormSrgb` with all mipmap levels (`FilterType::Triangle`); linear sampler, anisotropy 16; beyond the edges of an image its last pixels go on, or the image repeats (`load_tiles`). `Layer` says how things with a texture are drawn, in this order: solid, prints, glass |
| `src/light.rs` | `Light` (the lamp, the light of the room, the bright circle; by default even light without a lamp), `Shadow` (strength, size of the lamp, the dark line where things touch, the part of the table with shadows; none by default), `Shine` of a texture (matte by default) and `Frame`, what the shader knows about the whole picture |
| `src/shadow.rs` | `ShadowMap`: the heights of all things as the lamp sees them (2048 × 1216, a depth buffer; up to four fifths of the way to the lamp) and a coarse map with the highest thing in every block of 32 × 32 pixels; `begin` and `finish` draw them before every frame, unless the strength of the shadows is 0. Tests check the shaders as strictly as wgpu does at the start, except the names of the entry points; they can't tell whether a formula is right |
| `src/smoothing.rs` | `Smoothing`: the kinds of edge smoothing (`Off`, `Msaa2`, `Msaa4`, `Msaa8`, `Taa`, `Dlaa`, `Dlss`), in order of strength; `DlssQuality`: how small DLSS draws the table; `among` picks the kind itself or the next weaker one the card can do; `possible` asks the card, for the colors and for the depth; `create_target` makes the depth buffer and the picture with all samples |
| `src/taa.rs` | `Recipes`: how the frames are mixed and shown, made once; `Taa`: the pictures in one size (the new frame, its motion, its depth, two mixes that take turns), `next` plans a frame and `finish` mixes and shows it; `Past`: the table in the last frame, with `places` to find every object again and the count of frames without a change |
| `src/dlss.rs` | Only with the feature `dlss`: `open` opens the graphics card so that NVIDIA's library works on it; `Dlss`: the network and the finished picture in one size, `draw_size` (how big the table has to be drawn), `sharper` (how much sharper images are read) and `mix` |
| `src/no_dlss.rs` | Stands in for `dlss.rs` without the feature: the same names, but nothing is ever possible |
| `src/mesh.rs` | `Vertex` (position, uv, color) and triangles with `u16` numbers; `Mesh` stores three `Corner`s per triangle, each with its normal: triangles that meet below about 45° share it and look round, sharp edges stay sharp; `rectangle` lies flat on the table, `cuboid` stands on it, `rounded_disc` is the shape of the chips; a game's own shapes are checked: every triangle needs three existing corners |
| `src/camera.rs` | Meters, x right, y up, z towards the player, the table top’s middle at (0, 0, 0); fov 45°, near 0.05 m, far 20 m |
| `src/renderer.rs` | Surface, device (`Features::IMMEDIATES`, 80 bytes per draw: the transform and the shine, `ObjectData`; and `TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES` when the card has it, for 2× and 8×), depth buffer `Depth32Float`, back-face culling, room color dark brown; draws the objects right into the window, or into the picture of `scene.rs` when the player chose fewer pixels; with edge smoothing first into a picture with several samples per pixel, which the card mixes at the end of the pass; `set_smoothing` makes the recipes for drawing again; the overlay comes last, always in the resolution of the window; `set_vsync` switches between waiting for the screen (`Fifo`) and not waiting (`AutoNoVsync`) |
| `src/shaders/light.wgsl` | `Frame` (camera and light) and `lit()`, the color of a surface under the lamp |
| `src/shaders/shadow.wgsl` | Draws the shadow map, and `hidden()` tells how much of the lamp is hidden from a place and how much stands close around it. mesh.wgsl, light.wgsl and shadow.wgsl are one shader (`SHADER` in renderer.rs). Both only care about the table and what is on it: a floor more than 20 cm below it (`LOWEST`) isn't in the map, and there are no shadows beside the map, also where the light through a high place would land beside it. `depth_of()` and `height_of()` turn a height into a number of the map and back. The dark line where things touch fades where a surface turns away from the lamp, otherwise round things would have a hard edge |
| `src/shaders/tops.wgsl` | Makes the coarse shadow map. It reads four heights at once (`textureGather`); one by one it took about 8 ms on the small AMD unit |
| `src/shaders/mesh.wgsl` | Texture and sampler, transform and shine as immediates; cuts away pixels with alpha below 0.5 on solid meshes (`fs_main`); with several samples `fs_smooth` turns alpha into covered samples, so edges inside an image get smooth, too. Text preserves partial coverage for blending. `fs_glass` draws glass: it covers more when seen from the side, and its color is multiplied by how much it covers (premultiplied), so the bright spot of the lamp stays in full |
| `src/shaders/taa.wgsl` | `fs_mix` mixes the new frame with the ones before, `fs_show` sharpens the mix a little and puts it into the window; the numbers to play with are at the top |
| `src/shaders/scene.wgsl` | One triangle over the whole window that shows the finished 3D picture, smoothly stretched |
| `src/shaders/video.wgsl` | Turns brightness and two kinds of color into the colors of the screen (BT.709, limited range) |
| `src/shaders/overlay.wgsl` | Letters from the atlas, pictures with their tint, round plate corners faded over one pixel |
