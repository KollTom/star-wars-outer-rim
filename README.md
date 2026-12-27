# Star Wars: Outer Rim (v3.0 — Native Rust)

A **pure native Rust** 3D open-world Star Wars life simulator built on **Bevy 0.16.1**, custom stylized **WGSL shaders**, rigged CC0 3D models, **Axum/SQLite/WebSocket** dedicated multiplayer server, and an unslopped **Star Wars Jedi: Survivor / Outlaws**-inspired UI.

No browser, no Electron, no Node.js runtime required.

---

## Visual & UI Overhaul (v3.0)

- **Native Rust Engine (`Bevy 0.16.1` + `wgpu` + Vulkan / DX12)**: Smooth, GPU-driven 3D desktop performance with native audio (`rodio` / `cpal`) and bundled SQLite persistence.
- **Stylized Readability (*PEAK* / *RV There Yet?* target)**: Custom WGSL `ExtendedMaterial` (`assets/shaders/stylized_pbr.wgsl`) featuring a soft 3-band sunlight ramp, cool-tinted luminous shadows, hemisphere ambient lift, selective ink contours & warm Fresnel rim highlights on characters/ships/interactables only, procedural sky domes with Tatooine twin suns and Endor's gas giant crescent, linear horizon-matched fog, `TonyMcMapface` tonemapping, and restrained selective bloom.
- **Upgraded 3D Models (CC0 1.0)**: Curated rigged Quaternius characters, animated droids/enemies, modular starships, weapons, nature flora, and Kenney Space Kit settlements — unified automatically at load time into the game's stylized shader pipeline (including forcing lit rendering on Kenney assets).
- **Unslopped Star Wars UI**: Warm Durasteel Graphite palette (`#0c0e11`–`#232832`) with tarnished Beskar Amber (`#d99b38`) single accent, 45° chamfered signature panels, custom 16px vector line icons (zero emojis), embedded `Chakra Petch` / `Barlow` / `IBM Plex Mono` fonts, painted Outer Rim spaceport launch artwork, golden perspective Opening Crawl, minimal diegetic HUD, and unified `[Tab]` Command Datapad.

---

## Key Gameplay Systems

- **8 Explorable Planets (600×600m each)**: Tatooine, Naboo, Hoth, Mustafar, Coruscant, Kashyyyk, Mandalore, and Endor — each with unique terrain generation, biome weather, sky shader, tiered civilizations, and wandering patrols/bosses.
- **5 Immutable Hero Archetypes × 6 Species**: Jedi Survivor, Rebel Slicer, Mandalorian Hunter, Corellian Smuggler, and Clone Architect (up to 8 separate hero saves per account).
- **Lightsaber, Blaster & Force Combat**: 4 saber hilt styles (Classic, Curved, Crossguard, Double), Right-Click blaster bolt deflection, Force Push `[Z]`, Force Dash `[Q]`, Force Leap double jump (Lv 3), Jetpack flight, weakspot crits, and `[F]` enemy marking.
- **Crafting & Forges**: Weapon Forge, Armorsmith & Visor Forge (armor sets, capes, pauldrons, AR Holo-Glasses with built-in radar), Mini-Droid Fabricator (companion BD/Astromech/Probe/IG droids), and Shipyard Bay.
- **Starships, Speeders & Building**: Board parked starships `[E]`, fly across planets, trigger 3D Hyperspace Jumps `[H]`, ride Hover Speeders `[6]`, and construct 24 base pieces `[B]` synced to multiplayer.
- **Solo Offline + Cloud Sync Multiplayer**: Play completely offline with local saves (`save.json`), or enter a dedicated server IP to register, auto-sync progress (with strict immutable identity checks), share builds, chat, voice rooms, Holo-Phone calls, and rescue beacons.
- **Anti-Softlock Protection**: Escape menu includes **Return to Home Spawn** (preserves all progress, resets enemy HP & active sub-step).

---

## Controls

| Key | Action |
|---|---|
| `WASD` / `Shift` / `Space` | Move / Sprint / Jump (Double Jump at Force Lv 3, hold for Jetpack) |
| `Mouse` / `Left-Click` / `Right-Click` | Look / Attack or Place / Deflect bolts |
| `1–6` | Primary, Sidearm, Harvest, Build, Medkit, Hover Speeder |
| `E` | Interact (NPC, Forge Station, Resource Node, Board/Land Ship) |
| `V` | Toggle First-Person / Third-Person camera |
| `T` / `F` | Cycle Helmet Visor / Mark Hostile |
| `Z` / `Q` | Force Push / Force Dash |
| `B` / `G` / `[` `]` | Toggle Build Mode / Rotate / Cycle Piece |
| `Tab` | Unified Command Datapad (`K` Forge, `J` Ship, `H` Galaxy, `N` Sector, `I` A.R.I.A.-7, `P` Phone, `M` Lore) |
| `Enter` / `Esc` | Squad Comms / Pause Menu |

---

## Downloads & Hosting

Download pre-built Windows & Linux client and server binaries from the [Releases](https://github.com/KollTom/star-wars-outer-rim/releases) page:

- `StarWars-OuterRim-Windows-x64.zip` — extract and run `starwars-outer-rim.exe`
- `StarWars-OuterRim-Linux-x64.tar.gz` — extract and run `./run-game.sh`
- `StarWars-OuterRim-Server-Windows-x64.zip` — extract and run `start-server.bat`
- `StarWars-OuterRim-Server-Linux-x64.tar.gz` — extract and run `./start-server.sh` (or `docker compose up -d`)

## Building from Source

```bash
cargo test -p starwars-shared -p starwars-outer-rim-server
cargo build --release --workspace
./target/release/starwars-outer-rim
```
