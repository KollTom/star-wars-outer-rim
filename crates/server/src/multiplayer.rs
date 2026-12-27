use crate::db::GameDatabase;
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use starwars_shared::{
    now_iso, ClientWsMessage, OnlinePeerSummary, PeerStateSnapshot, PlanetId, ServerWsMessage,
    VoiceScope,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

type Tx = mpsc::UnboundedSender<Message>;

struct ConnectedClient {
    tx: Tx,
    hero_id: String,
    hero_name: String,
    planet_id: PlanetId,
    in_voice: bool,
    voice_scope: VoiceScope,
    state: PeerStateSnapshot,
}

#[derive(Default)]
struct HubInner {
    clients: HashMap<u64, ConnectedClient>,
    next_id: u64,
}

#[derive(Clone, Default)]
pub struct MultiplayerHub {
    inner: Arc<Mutex<HubInner>>,
}

impl MultiplayerHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn online_count(&self) -> usize {
        self.inner.lock().unwrap().clients.len()
    }

    fn roster_from(clients: &HashMap<u64, ConnectedClient>) -> Vec<OnlinePeerSummary> {
        clients
            .values()
            .map(|c| OnlinePeerSummary {
                hero_id: c.hero_id.clone(),
                name: c.hero_name.clone(),
                archetype: c.state.archetype,
                planet_id: c.planet_id,
                in_voice: c.in_voice,
            })
            .collect()
    }

    fn encode(msg: &ServerWsMessage) -> Option<Message> {
        serde_json::to_string(msg).ok().map(|s| Message::Text(s.into()))
    }

    pub fn broadcast_planet(&self, planet_id: PlanetId, msg: &ServerWsMessage, exclude: Option<u64>) {
        let Some(frame) = Self::encode(msg) else { return };
        let inner = self.inner.lock().unwrap();
        for (&cid, client) in &inner.clients {
            if client.planet_id == planet_id && Some(cid) != exclude {
                let _ = client.tx.send(frame.clone());
            }
        }
    }

    pub fn broadcast_galaxy(&self, msg: &ServerWsMessage, exclude: Option<u64>) {
        let Some(frame) = Self::encode(msg) else { return };
        let inner = self.inner.lock().unwrap();
        for (&cid, client) in &inner.clients {
            if Some(cid) != exclude {
                let _ = client.tx.send(frame.clone());
            }
        }
    }

    fn send_to_hero(&self, hero_id: &str, msg: &ServerWsMessage) {
        let Some(frame) = Self::encode(msg) else { return };
        let inner = self.inner.lock().unwrap();
        if let Some(target) = inner.clients.values().find(|c| c.hero_id == hero_id) {
            let _ = target.tx.send(frame);
        }
    }

    pub async fn handle_socket(self, socket: WebSocket, db: Arc<GameDatabase>) {
        let (mut ws_tx, mut ws_rx) = socket.split();
        let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

        let writer = tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if ws_tx.send(msg).await.is_err() {
                    break;
                }
            }
        });

        let mut client_id: Option<u64> = None;

        while let Some(Ok(frame)) = ws_rx.next().await {
            let text = match frame {
                Message::Text(t) => t.to_string(),
                Message::Close(_) => break,
                _ => continue,
            };
            let Ok(msg) = serde_json::from_str::<ClientWsMessage>(&text) else {
                if let Some(err) = Self::encode(&ServerWsMessage::Error {
                    message: "Invalid message payload.".into(),
                }) {
                    let _ = tx.send(err);
                }
                continue;
            };

            match msg {
                ClientWsMessage::Ping => {
                    if let Some(m) = Self::encode(&ServerWsMessage::Pong {
                        server_time: now_iso(),
                    }) {
                        let _ = tx.send(m);
                    }
                }
                ClientWsMessage::Join {
                    token,
                    hero_id,
                    planet_id,
                } => {
                    let Some(account) = db.get_session_account(&token) else {
                        if let Some(m) = Self::encode(&ServerWsMessage::Error {
                            message: "Authentication expired.".into(),
                        }) {
                            let _ = tx.send(m);
                        }
                        break;
                    };
                    let Some(hero) = db.get_hero_by_id(&hero_id) else {
                        if let Some(m) = Self::encode(&ServerWsMessage::Error {
                            message: "Hero not found on server.".into(),
                        }) {
                            let _ = tx.send(m);
                        }
                        break;
                    };
                    if hero.account_id != account.id {
                        break;
                    }

                    let helm = hero
                        .equipped_helmet_id
                        .as_ref()
                        .and_then(|id| hero.helmets.iter().find(|h| &h.id == id));
                    let armor = hero
                        .equipped_armor_id
                        .as_ref()
                        .and_then(|id| hero.armors.iter().find(|a| &a.id == id));
                    let wep = hero
                        .weapons
                        .get(hero.equipped_weapon_index)
                        .or_else(|| hero.weapons.first());

                    let initial_state = PeerStateSnapshot {
                        hero_id: hero.id.clone(),
                        name: hero.identity.name.clone(),
                        archetype: hero.identity.archetype,
                        species: hero.identity.species,
                        primary_color: armor
                            .map(|a| a.primary_color.clone())
                            .unwrap_or_else(|| hero.identity.primary_color.clone()),
                        secondary_color: armor
                            .map(|a| a.accent_color.clone())
                            .unwrap_or_else(|| hero.identity.secondary_color.clone()),
                        skin_color: hero.identity.skin_color.clone(),
                        helmet_style: helm.map(|h| h.style),
                        helmet_color: helm
                            .map(|h| h.color.clone())
                            .unwrap_or_else(|| hero.identity.primary_color.clone()),
                        visor_color: helm
                            .map(|h| h.visor_color.clone())
                            .unwrap_or_else(|| "#5ea8d8".into()),
                        has_cape: armor.map(|a| a.has_cape).unwrap_or(false),
                        cape_color: armor
                            .map(|a| a.cape_color.clone())
                            .unwrap_or_else(|| "#2b323b".into()),
                        has_pauldrons: armor.map(|a| a.has_pauldrons).unwrap_or(false),
                        planet_id,
                        x: hero.position.x,
                        y: hero.position.y,
                        z: hero.position.z,
                        yaw: hero.rotation_y,
                        pitch: 0.0,
                        hp: hero.hp,
                        max_hp: hero.max_hp,
                        downed: false,
                        weapon_kind: wep.map(|w| w.kind).unwrap_or(starwars_shared::WeaponKind::Blaster),
                        weapon_color: wep
                            .map(|w| w.accent_color.clone())
                            .unwrap_or_else(|| "#5ea8d8".into()),
                        saber_style: wep.and_then(|w| w.saber_style),
                        saber_active: wep.map(|w| w.kind == starwars_shared::WeaponKind::Lightsaber).unwrap_or(false),
                        blocking: false,
                        jetpack_active: false,
                        in_ship: false,
                        in_voice: false,
                    };

                    let (cid, peers, roster, online_count) = {
                        let mut inner = self.inner.lock().unwrap();
                        inner.next_id += 1;
                        let cid = inner.next_id;
                        let peers: Vec<PeerStateSnapshot> = inner
                            .clients
                            .values()
                            .filter(|c| c.planet_id == planet_id)
                            .map(|c| c.state.clone())
                            .collect();
                        inner.clients.insert(
                            cid,
                            ConnectedClient {
                                tx: tx.clone(),
                                hero_id: hero.id.clone(),
                                hero_name: hero.identity.name.clone(),
                                planet_id,
                                in_voice: false,
                                voice_scope: VoiceScope::Planet,
                                state: initial_state.clone(),
                            },
                        );
                        let roster = Self::roster_from(&inner.clients);
                        let count = inner.clients.len();
                        (cid, peers, roster, count)
                    };
                    client_id = Some(cid);

                    if let Some(m) = Self::encode(&ServerWsMessage::Welcome {
                        hero_id: hero.id.clone(),
                        planet_id,
                        peers,
                        online_count,
                        galaxy_roster: roster.clone(),
                        builds: db.get_planet_builds(planet_id),
                    }) {
                        let _ = tx.send(m);
                    }

                    self.broadcast_planet(
                        planet_id,
                        &ServerWsMessage::PeerJoined {
                            peer: initial_state,
                            online_count,
                            galaxy_roster: roster.clone(),
                        },
                        Some(cid),
                    );
                    self.broadcast_galaxy(
                        &ServerWsMessage::GalaxyRoster {
                            roster,
                            online_count,
                        },
                        Some(cid),
                    );
                }
                other => {
                    let Some(cid) = client_id else { continue };
                    self.handle_authed_message(cid, other, &db, &tx);
                }
            }
        }

        if let Some(cid) = client_id {
            let removed = {
                let mut inner = self.inner.lock().unwrap();
                let r = inner.clients.remove(&cid);
                let roster = Self::roster_from(&inner.clients);
                let count = inner.clients.len();
                r.map(|c| (c, roster, count))
            };
            if let Some((c, roster, count)) = removed {
                self.broadcast_planet(
                    c.planet_id,
                    &ServerWsMessage::PeerLeft {
                        hero_id: c.hero_id,
                        online_count: count,
                        galaxy_roster: roster.clone(),
                    },
                    None,
                );
                self.broadcast_galaxy(
                    &ServerWsMessage::GalaxyRoster {
                        roster,
                        online_count: count,
                    },
                    None,
                );
            }
        }

        writer.abort();
    }

    fn handle_authed_message(
        &self,
        cid: u64,
        msg: ClientWsMessage,
        db: &GameDatabase,
        tx: &Tx,
    ) {
        match msg {
            ClientWsMessage::State { state } => {
                let update = {
                    let mut inner = self.inner.lock().unwrap();
                    let Some(c) = inner.clients.get_mut(&cid) else { return };
                    let mut s = state;
                    s.hero_id = c.hero_id.clone();
                    s.name = c.hero_name.clone();
                    s.planet_id = c.planet_id;
                    s.in_voice = c.in_voice;
                    c.state = s.clone();
                    (c.planet_id, s)
                };
                self.broadcast_planet(
                    update.0,
                    &ServerWsMessage::PeerState { state: update.1 },
                    Some(cid),
                );
            }
            ClientWsMessage::ChangePlanet { planet_id } => {
                let transition = {
                    let mut inner = self.inner.lock().unwrap();
                    let Some(old_planet) = inner.clients.get(&cid).map(|c| c.planet_id) else { return };
                    if old_planet == planet_id {
                        return;
                    }
                    let hero_id = inner.clients.get(&cid).unwrap().hero_id.clone();
                    let mut peer_state = inner.clients.get(&cid).unwrap().state.clone();
                    peer_state.planet_id = planet_id;
                    {
                        let c = inner.clients.get_mut(&cid).unwrap();
                        c.planet_id = planet_id;
                        c.state.planet_id = planet_id;
                    }
                    let peers: Vec<PeerStateSnapshot> = inner
                        .clients
                        .iter()
                        .filter(|(&id, c)| id != cid && c.planet_id == planet_id)
                        .map(|(_, c)| c.state.clone())
                        .collect();
                    let roster = Self::roster_from(&inner.clients);
                    let count = inner.clients.len();
                    (old_planet, hero_id, peer_state, peers, roster, count)
                };
                let (old_planet, hero_id, peer_state, peers, roster, count) = transition;
                self.broadcast_planet(
                    old_planet,
                    &ServerWsMessage::PeerLeft {
                        hero_id: hero_id.clone(),
                        online_count: count,
                        galaxy_roster: roster.clone(),
                    },
                    Some(cid),
                );
                if let Some(m) = Self::encode(&ServerWsMessage::Welcome {
                    hero_id,
                    planet_id,
                    peers,
                    online_count: count,
                    galaxy_roster: roster.clone(),
                    builds: db.get_planet_builds(planet_id),
                }) {
                    let _ = tx.send(m);
                }
                self.broadcast_planet(
                    planet_id,
                    &ServerWsMessage::PeerJoined {
                        peer: peer_state,
                        online_count: count,
                        galaxy_roster: roster.clone(),
                    },
                    Some(cid),
                );
                self.broadcast_galaxy(
                    &ServerWsMessage::GalaxyRoster {
                        roster,
                        online_count: count,
                    },
                    None,
                );
            }
            ClientWsMessage::Action {
                action,
                origin,
                dir,
                color,
            } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.planet_id, c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((planet_id, hero_id, name)) = info {
                    self.broadcast_planet(
                        planet_id,
                        &ServerWsMessage::PeerAction {
                            hero_id,
                            name,
                            action,
                            origin,
                            dir,
                            color,
                        },
                        Some(cid),
                    );
                }
            }
            ClientWsMessage::Chat { text } => {
                let trimmed: String = text.trim().chars().take(260).collect();
                if trimmed.is_empty() {
                    return;
                }
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| {
                        (c.planet_id, c.hero_id.clone(), c.hero_name.clone(), c.state.archetype)
                    })
                };
                if let Some((planet_id, hero_id, name, archetype)) = info {
                    self.broadcast_planet(
                        planet_id,
                        &ServerWsMessage::Chat {
                            from_hero_id: hero_id,
                            from_name: name,
                            archetype,
                            text: trimmed,
                            timestamp: now_iso(),
                        },
                        None,
                    );
                }
            }
            ClientWsMessage::MarkEnemy {
                enemy_key,
                label,
                position,
                weakspot_hint,
            } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.planet_id, c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((planet_id, hero_id, name)) = info {
                    self.broadcast_planet(
                        planet_id,
                        &ServerWsMessage::MarkEnemy {
                            from_hero_id: hero_id,
                            from_name: name,
                            enemy_key,
                            label,
                            position,
                            weakspot_hint,
                        },
                        None,
                    );
                }
            }
            ClientWsMessage::ShareCoords {
                planet_id,
                position,
                note,
            } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((hero_id, name)) = info {
                    self.broadcast_galaxy(
                        &ServerWsMessage::ShareCoords {
                            from_hero_id: hero_id,
                            from_name: name,
                            planet_id,
                            position,
                            note: note.chars().take(140).collect(),
                        },
                        None,
                    );
                }
            }
            ClientWsMessage::BuildPlace { mut build } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((hero_id, name)) = info {
                    build.owner_hero_id = hero_id;
                    build.owner_name = name;
                    build.updated_at = now_iso();
                    if build.ship_id.is_none() {
                        let _ = db.upsert_build(&build);
                        self.broadcast_planet(
                            build.planet_id,
                            &ServerWsMessage::BuildPlace { build },
                            Some(cid),
                        );
                    }
                }
            }
            ClientWsMessage::BuildRemove { build_id, planet_id } => {
                let hero_id = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| c.hero_id.clone())
                };
                if let Some(hid) = hero_id {
                    let target_planet = db
                        .mark_build_deleted(&build_id)
                        .map(|b| b.planet_id)
                        .unwrap_or(planet_id);
                    self.broadcast_planet(
                        target_planet,
                        &ServerWsMessage::BuildRemove {
                            build_id,
                            planet_id: target_planet,
                            by_hero_id: hid,
                        },
                        Some(cid),
                    );
                }
            }
            ClientWsMessage::ReviveStart { target_hero_id } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.planet_id, c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((planet_id, hero_id, name)) = info {
                    self.broadcast_planet(
                        planet_id,
                        &ServerWsMessage::ReviveStart {
                            from_hero_id: hero_id,
                            from_name: name,
                            target_hero_id,
                        },
                        None,
                    );
                }
            }
            ClientWsMessage::ReviveComplete { target_hero_id } => {
                let info = {
                    let mut inner = self.inner.lock().unwrap();
                    let Some((planet_id, hero_id, name)) = inner
                        .clients
                        .get(&cid)
                        .map(|c| (c.planet_id, c.hero_id.clone(), c.hero_name.clone()))
                    else {
                        return;
                    };
                    if let Some(target) = inner.clients.values_mut().find(|c| c.hero_id == target_hero_id) {
                        target.state.downed = false;
                        target.state.hp = ((target.state.max_hp as f32) * 0.65).round() as u32;
                    }
                    (planet_id, hero_id, name)
                };
                self.broadcast_planet(
                    info.0,
                    &ServerWsMessage::ReviveComplete {
                        from_hero_id: info.1,
                        from_name: info.2,
                        target_hero_id,
                    },
                    None,
                );
            }
            ClientWsMessage::Downed { downed } => {
                let (planet_id, hero_id, name, wipe) = {
                    let mut inner = self.inner.lock().unwrap();
                    let Some(c) = inner.clients.get_mut(&cid) else { return };
                    c.state.downed = downed;
                    let p = c.planet_id;
                    let hid = c.hero_id.clone();
                    let nm = c.hero_name.clone();
                    let squad: Vec<bool> = inner
                        .clients
                        .values()
                        .filter(|o| o.planet_id == p)
                        .map(|o| o.state.downed)
                        .collect();
                    let wipe = downed && squad.len() >= 2 && squad.iter().all(|&d| d);
                    (p, hid, nm, wipe)
                };
                self.broadcast_planet(
                    planet_id,
                    &ServerWsMessage::PeerDowned {
                        hero_id,
                        name,
                        downed,
                    },
                    None,
                );
                if wipe {
                    self.broadcast_planet(
                        planet_id,
                        &ServerWsMessage::SquadWipe {
                            message: "Squad downed. Returning everyone to Home Spawn; progress preserved and hostile HP reset.".into(),
                        },
                        None,
                    );
                }
            }
            ClientWsMessage::RespawnHome { position } => {
                let info = {
                    let mut inner = self.inner.lock().unwrap();
                    let Some(c) = inner.clients.get_mut(&cid) else { return };
                    c.state.downed = false;
                    c.state.x = position.x;
                    c.state.y = position.y;
                    c.state.z = position.z;
                    (c.planet_id, c.hero_id.clone(), c.hero_name.clone())
                };
                self.broadcast_planet(
                    info.0,
                    &ServerWsMessage::PeerDowned {
                        hero_id: info.1,
                        name: info.2,
                        downed: false,
                    },
                    None,
                );
            }
            ClientWsMessage::VoiceJoin { scope } => {
                let (roster, count) = {
                    let mut inner = self.inner.lock().unwrap();
                    if let Some(c) = inner.clients.get_mut(&cid) {
                        c.in_voice = true;
                        c.voice_scope = scope;
                        c.state.in_voice = true;
                    }
                    (Self::roster_from(&inner.clients), inner.clients.len())
                };
                self.broadcast_galaxy(
                    &ServerWsMessage::GalaxyRoster {
                        roster,
                        online_count: count,
                    },
                    None,
                );
            }
            ClientWsMessage::VoiceLeave => {
                let (roster, count) = {
                    let mut inner = self.inner.lock().unwrap();
                    if let Some(c) = inner.clients.get_mut(&cid) {
                        c.in_voice = false;
                        c.state.in_voice = false;
                    }
                    (Self::roster_from(&inner.clients), inner.clients.len())
                };
                self.broadcast_galaxy(
                    &ServerWsMessage::GalaxyRoster {
                        roster,
                        online_count: count,
                    },
                    None,
                );
            }
            ClientWsMessage::VoiceCallInvite { target_hero_id } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.hero_id.clone(), c.hero_name.clone(), c.planet_id))
                };
                if let Some((from_hero_id, from_name, planet_id)) = info {
                    self.send_to_hero(
                        &target_hero_id,
                        &ServerWsMessage::VoiceCallInvite {
                            from_hero_id,
                            from_name,
                            planet_id,
                        },
                    );
                }
            }
            ClientWsMessage::VoiceCallAccept { target_hero_id } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((from_hero_id, from_name)) = info {
                    self.send_to_hero(
                        &target_hero_id,
                        &ServerWsMessage::VoiceCallAccept {
                            from_hero_id,
                            from_name,
                        },
                    );
                }
            }
            ClientWsMessage::VoiceCallDecline { target_hero_id } => {
                let info = {
                    let inner = self.inner.lock().unwrap();
                    inner.clients.get(&cid).map(|c| (c.hero_id.clone(), c.hero_name.clone()))
                };
                if let Some((from_hero_id, from_name)) = info {
                    self.send_to_hero(
                        &target_hero_id,
                        &ServerWsMessage::VoiceCallDecline {
                            from_hero_id,
                            from_name,
                        },
                    );
                }
            }
            ClientWsMessage::VoiceAudioFrame { samples_ulaw } => {
                if samples_ulaw.len() > 2048 {
                    return;
                }
                let inner = self.inner.lock().unwrap();
                let Some(sender) = inner.clients.get(&cid) else { return };
                if !sender.in_voice {
                    return;
                }
                let Some(frame) = Self::encode(&ServerWsMessage::VoiceAudioFrame {
                    from_hero_id: sender.hero_id.clone(),
                    samples_ulaw,
                }) else {
                    return;
                };
                for (&other_id, other) in &inner.clients {
                    if other_id == cid || !other.in_voice {
                        continue;
                    }
                    let same_room = sender.voice_scope == VoiceScope::Galaxy
                        || other.voice_scope == VoiceScope::Galaxy
                        || other.planet_id == sender.planet_id;
                    if same_room {
                        let _ = other.tx.send(frame.clone());
                    }
                }
            }
            _ => {}
        }
    }
}
