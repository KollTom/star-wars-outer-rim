# STAR WARS: OUTER RIM

> **Fan-made non-commercial project** built for playing with friends.

A GPU-accelerated 3D first-person **Star Wars Open-World Sandbox Life Simulator** for **Windows & Linux** desktop with online multiplayer, offline singleplayer, WebRTC **Holo-Phone Voice Chat**, and self-hostable **VPS Cloud Sync**.

## One-Click Downloads (GitHub Releases)

Grab the latest builds directly from the Releases page:
👉 **[https://github.com/KollTom/star-wars-outer-rim/releases/latest](https://github.com/KollTom/star-wars-outer-rim/releases/latest)**

- **Windows Client (Installer)**: `StarWars-OuterRim-Windows-Setup.exe`
- **Windows Client (Portable)**: `StarWars-OuterRim-Windows-Portable.exe`
- **Linux Client**: `StarWars-OuterRim-Linux.AppImage` or `StarWars-OuterRim-Linux.tar.gz`
- **Dedicated Server (Linux VPS)**: `StarWars-OuterRim-Server-Linux.tar.gz` *(run `./start-server.sh`)*
- **Dedicated Server (Windows)**: `StarWars-OuterRim-Server-Windows.zip` *(double-click `start-server.bat`)*

## Key Features

- **8 Iconic 600×600m Planets with Living Civilizations**:
  *Tatooine*, *Naboo*, *Hoth*, *Mustafar*, *Coruscant*, *Kashyyyk*, *Mandalore*, and *Endor* — each rendered with GPU-instanced biome props, ambient cruising sky starships, and **2–3 distinct settlements** featuring tiered Armorsmiths, Weaponsmiths, Droid Engineers, Merchants, and Force Keepers (no rigid linear thrift waypoints!).
- **Multi-Hero Hangar & Locked Identities**:
  Save up to **8 separate Heroes** (*Jedi Survivor*, *Rebel Slicer*, *Mandalorian Hunter*, *Corellian Smuggler*, *Clone Architect*) across 6 species (*Human, Twi'lek, Zabrak, Togruta, Tactical Droid, Wookiee*). Each hero starts with a rich **Origin Lore Backstory** and custom starter gear, and its identity is permanently locked after creation.
- **Cinematic Presentation & Adaptive Music**:
  Tilted golden Star Wars-style **Opening Crawl** with procedural orchestral brass/strings/Force/combat Web Audio synthesizer and smooth planet arrival banners.
- **Custom Fabrication Machines** (buildable on bases **AND** right on your starship deck!):
  - **Weapon Forge (`K`)**: Custom Blasters & Lightsabers (classic, curved, crossguard, double-blade + Kyber colors). Tech Specialists craft up to **45% cheaper & 20%+ stronger!**
  - **Armorsmith Forge**: Custom armor sets (`Plastoid → Durasteel → Phrik → Beskar`), pauldrons, capes, colors, and **Helmets OR sleek Holo-Glasses** with built-in **Minimap**, **Weakspot Scanner**, and **Enemy Marking**. Master Forges like Mandalore's *Great Beskar Forge* grant **+10% armor quality**!
  - **Mini-Droid Fabricator**: Design custom companion robots (`BD-Explorer`, `R-Series Astromech`, `Viper Probe`, `IG-Micro`) with AI roles (*Combat*, *Medic*, *Miner*, *Slicer*) that follow, fight, mine, heal, and auto-revive you solo!
  - **Modular Starship Designer (`J`) & Hyperspace Map (`H`)**: Customize hulls, wings, engines, cannons, hyperdrive rings, and cargo pods; pilot anywhere, land anywhere, and build base stations directly onto your ship deck so they travel across planets!
- **Force Training & Upgraded Combat Physics**:
  Meditation Focus minigame + live **Marksman-H Training Drone** deflect practice. Unlocks Force Push (`Z`), Force Sense (`C`), **Force Leap Double Jump** (`Space ×2` at Force Lv 3), Force Pull (`X`), Deflect Mastery, and Alignment Ultimates (`G`). Includes **Boomerang Lightsaber Throw (`U` / Middle-Click)**, **3D swing arcs**, **Dodge Dash (`Q` / `Alt`)**, hitstop, camera shake, and floating Weakspot `CRIT!` damage numbers.
- **Smart Tactical Systems**:
  - **Circular Helmet/Glasses Minimap** + **Full Sector Map (`N`)** with clickable Navigation Waypoints
  - **A.R.I.A.-7 Tactical Holo-AI (`I`)** for contextual lore, crafting, Force, and exploration guidance
  - **Holo-Phone WebRTC Voice Chat (`P`)** for Planet/Galaxy voice channels, 1-on-1 direct Holo-Calls, and **SOS Rescue Coordinate Broadcasts**
- **Anti-Strand Rules**:
  No free teleportation! In multiplayer, broadcast SOS coords (`P`) so friends can fly to pick you up. In solo mode, press **`Esc` → Return Home** (and rejoining also places you safely home) — resets planet enemy HP & active sub-mission steps while preserving **100% of permanent progress, builds, weapons, armor, droids & ships**.
- **Desktop Efficiency & Cloud Sync**:
  GPU-accelerated Electron desktop app with `Low / Medium / High` graphics presets, live FPS counter, and automatic **Offline → VPS Cloud Sync** using Node 22 native SQLite.

## Controls Reference

| Key | Action |
|---|---|
| `WASD` | Move / Pilot Ship |
| `Mouse` | Look (Double-click canvas to lock cursor, or click-drag) |
| `Space` | Jump / **Force Leap Double Jump** (F-Lv 3+) / Hold for **Jetpack** / Fly Up |
| `Q` / `Alt` | Momentum **Dodge Dash** (in combat) / Cycle Build (Build Mode) |
| `U` / `MMB` | Boomerang **Lightsaber Throw** |
| `LMB` / `RMB` | Attack / Fire / Mine / Place Build · Block & **Deflect Bolts** / ADS / Dismantle |
| `1–6` | Lightsaber · Blaster · Mining Laser · Build Tool · Bacta Medkit · Hover Speeder |
| `B` | Toggle Build Mode (Planets & Ship Deck!) |
| `T` / `F` | Cycle **Helmet/Glasses Visor** · **Mark Enemy** for squad |
| `Z / X / C / G` | Force Push / Pull / Sense / Alignment Ultimate |
| `K` / `J` / `H` | Fabrication Workbench · Ship Designer · 8-Planet Hyperspace Map |
| `N` / `I` / `P` | Full Sector Map · A.R.I.A.-7 Holo-AI · **Holo-Phone Voice Chat & SOS** |
| `M` / `V` / `L` | Lore Codex & Optional Missions · 1st/3rd Person · Land Ship |
| `Esc` | **Pause Menu** (Anti-Strand **Return Home**, Graphics & Volume) |

## Self-Hosting the VPS Server

### Option 1: One-Click Release Package
Download `StarWars-OuterRim-Server-Linux.tar.gz` or `StarWars-OuterRim-Server-Windows.zip` from Releases, extract, and run `./start-server.sh` (Linux) or `start-server.bat` (Windows). Open TCP port `3001`. Requires Node.js 22.5+.

### Option 2: Docker Compose
```bash
docker compose up -d --build
```

## Development & Building from Source

```bash
npm install
npm run build
npm test
npm run dev          # Starts VPS server (:3001) + Vite client (:5173)
npm run build:win    # Builds Windows .exe setup & portable
npm run build:linux  # Builds Linux AppImage & tar.gz
```
