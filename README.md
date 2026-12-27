# Star Wars: Outer Rim (v4.0 — Native Rust)

A **pure native Rust** 3D open-world Star Wars life simulator built on **Bevy 0.16.1**, Poly Haven **CC0 PBR textures**, custom stylized **WGSL shaders**, skeletally animated **Quaternius CC0 characters & interiors**, **Axum/SQLite/WebSocket** dedicated multiplayer server, and an unslopped **Star Wars Jedi: Survivor / Outlaws**-inspired UI.

No browser, no Electron, no Node.js runtime required.

---

## Living Galaxy, PBR Interiors & Starfighter Sim (v4.0)

- **Native Rust Engine (`Bevy 0.16.1` + `wgpu` + Vulkan / DX12)**: Smooth, GPU-driven 3D desktop performance with 4-cascade shadows, opposite-azimuth sky bounce fill, `TonyMcMapface` tonemapping, and restrained selective bloom.
- **Real PBR Surface Detail**: Poly Haven 1K CC0 diffuse, normal, and roughness maps across sand, plaster, metal plate, rusty grate, volcanic rock, cobblestone, snow, and forest biomes — blended through custom stylized WGSL lighting (`assets/shaders/stylized_pbr.wgsl`).
- **High-Poly Animated Characters (Zero T-Poses)**: Curated 10k–21k-vert Quaternius Modular Men/Women citizens, hunters, and merchants plus mech droids, driven procedurally across Idle, Walk, Run, Sprint, Seated, Talk, Saber Guard/Slash, Blaster Aim, Dodge Roll, Jump, and Crouch poses.
- **Enterable Interiors & Walkable Starship Cabins**: Step straight through wide doorways into each hub's **Cantina & Bounty Guild Hall** (bar, stools, booths, seated patrons, playable Sabacc holo-table, bounty board), **Armorer & Weapon Forge**, **Frontier Safehouse**, and **Shipyard Dealership Pad** (physical TIE Fighter & X-Wing). Freighters and gunships include a **walkable interior cabin** with panoramic cockpit, crew lounge, Sabacc table, hyperdrive core, workbenches, and bacta pod.
- **Iconic Starships & 6-DOF Flight Simulator**: Buy or customize 8 classes — **TIE/ln Starfighter**, **TIE/IN Interceptor**, **T-65 X-Wing** (articulated S-foils), **Delta-7 Aethersprite**, **Firespray Gunship**, **YT-1300 Freighter**, **UT-60D U-Wing**, and **Custom Frame**. Fly with throttle, afterburner boost, roll banking, barrel roll, VTOL hover, power routing (`WEP`/`ENG`/`SHD`/`BAL`), cockpit/chase camera toggle, alternating lasers, homing proton torpedoes, artificial horizon, heading tape, **3D spherical radar**, and lead-prediction target lock.
- **Living GTA-Style World & Bounty Guild**: Strolling/chatting citizens, 6 cruising/patrolling sky ships (YT-1300, X-Wing, TIEs, Interceptor, shuttle), rare wild landed ships & salvage caches, Bounty Hunter Guild assassination/intercept contracts & rumors, and 0–5 Imperial Heat pips.
- **Custom Armor Gadgets & Ready-Made Gear**: Equip up to 2 tactical `ArmorFeature`s per forged set (`JetpackThrusters`, `EnergyShield`, `WristFlamethrower`, `WhistlingBirds`, `OpticalCloak`, `GrappleLine`, `AutoBacta`, `BeskarRicochet`), or buy ready-made weapons and armor directly from settlement smiths.
- **Playable Corellian Sabacc & Unslopped UI**: Warm Durasteel Graphite (`#0c0e11`–`#232832`) with tarnished Beskar Amber (`#d99b38`) single accent, 45° chamfered signature panels, custom vector line icons (zero emojis), `Chakra Petch` / `Barlow` / `IBM Plex Mono` fonts, and a playable **Corellian Sabacc Holo-Table** mini-game.

---

## Key Gameplay Systems

- **8 Explorable Planets (600×600m each)**: Tatooine, Naboo, Hoth, Mustafar, Coruscant, Kashyyyk, Mandalore, and Endor.
- **5 Immutable Hero Archetypes × 6 Species**: Jedi Survivor, Rebel Slicer, Mandalorian Hunter, Corellian Smuggler, and Clone Architect (up to 8 separate hero saves per account).
- **Fluid Combat & Movement**: Dodge roll with i-frames (`Alt`/`Ctrl`), crouch (`C`), double jump (Force Lv 3), jetpack flight, 3-hit lightsaber combos with hitstop, floating damage popups, personal deflector shield, bolt deflection (`Right-Click`), Force Push (`Z`), Force Dash (`Q`), and active armor gadgets (`G`).
- **Solo Offline + Cloud Sync Multiplayer**: Local offline saves (`save.json`), or enter a dedicated server IP for accounts, conflict-safe sync, shared base builds, chat, voice rooms, Holo-Phone calls, and rescue beacons.
- **Anti-Softlock Protection**: Escape menu includes **Return to Home Spawn** (preserves all progress).

---

## Controls

| Key | Action |
|---|---|
| `WASD` / `Shift` / `Space` | Move / Sprint / Jump (Double Jump at Force Lv 3, hold for Jetpack) |
| `Alt` / `Ctrl` / `C` | Combat Dodge Roll (i-frames) / Crouch |
| `Mouse` / `Left-Click` / `Right-Click` | Look / Attack or Place / Deflect bolts (Torpedo in ship) |
| `1–6` | Primary, Sidearm, Harvest, Build, Medkit, Hover Speeder |
| `E` / `F` | Interact or Board Cabin / Mark Hostile or Quick Launch at ship |
| `G` | Activate Armor Gadget (or Rotate Piece in Build Mode) |
| `V` / `T` | Toggle Camera (1st/3rd or Cockpit/Chase) / Cycle Helmet Visor |
| `Z` / `Q` | Force Push / Force Dash (Evasive Barrel Roll in ship) |
| `R` / `1–4` (in ship) | Cycle Target Lock / Power Routing (`WEP`/`ENG`/`SHD`/`BAL`) |
| `B` / `[` `]` | Toggle Build Mode / Cycle Piece |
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
