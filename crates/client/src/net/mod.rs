use bevy::prelude::*;
use futures_util::{SinkExt, StreamExt};
use starwars_shared::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message as WsMsg;

use crate::state::{ChatLine, GameSession, IncomingCall, MarkedEnemy, RescueBeacon};

#[derive(Debug, Clone)]
pub enum NetCommand {
    PingServer { url: String },
    Register { url: String, username: String, password: String },
    Login { url: String, username: String, password: String },
    CreateHero { url: String, token: String, req: CreateHeroRequest },
    DeleteHero { url: String, token: String, hero_id: String },
    SyncHero { url: String, token: String, hero: HeroProfile, dirty_builds: Vec<PlacedBuild> },
    ConnectWs { url: String, token: String, hero_id: String, planet_id: PlanetId },
    DisconnectWs,
    SendWs(ClientWsMessage),
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    PingResult { ok: bool, status: String, server_name: Option<String>, online: usize },
    AuthOk { auth: AuthResponse, heroes: Vec<HeroProfile> },
    AuthErr(String),
    HeroCreated(HeroProfile),
    HeroDeleted(String),
    SyncOk(SyncResponse),
    SyncErr(String),
    WsConnected,
    WsDisconnected(String),
    WsMessage(ServerWsMessage),
}

#[derive(Resource)]
pub struct NetworkBridge {
    cmd_tx: mpsc::UnboundedSender<NetCommand>,
    evt_rx: Arc<Mutex<mpsc::UnboundedReceiver<NetEvent>>>,
    pub remote_peers: HashMap<String, PeerStateSnapshot>,
    pub sync_timer: f32,
    pub state_send_timer: f32,
    pub ws_connected: bool,
}

impl NetworkBridge {
    pub fn start() -> Self {
        let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<NetCommand>();
        let (evt_tx, evt_rx) = mpsc::unbounded_channel::<NetEvent>();

        std::thread::Builder::new()
            .name("outer-rim-net".into())
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("Tokio runtime");

                rt.block_on(async move {
                    let http = reqwest::Client::builder()
                        .timeout(std::time::Duration::from_secs(8))
                        .build()
                        .unwrap();
                    let mut ws_out_tx: Option<mpsc::UnboundedSender<ClientWsMessage>> = None;

                    while let Some(cmd) = cmd_rx.recv().await {
                        match cmd {
                            NetCommand::PingServer { url } => {
                                let base = normalize_url(&url);
                                let tx = evt_tx.clone();
                                let c = http.clone();
                                tokio::spawn(async move {
                                    match c.get(format!("{base}/api/health")).send().await {
                                        Ok(r) if r.status().is_success() => {
                                            if let Ok(h) = r.json::<ServerHealthResponse>().await {
                                                let _ = tx.send(NetEvent::PingResult {
                                                    ok: true,
                                                    status: format!("{} ({} online)", h.server_name, h.online_players),
                                                    server_name: Some(h.server_name),
                                                    online: h.online_players,
                                                });
                                            }
                                        }
                                        Ok(r) => {
                                            let _ = tx.send(NetEvent::PingResult {
                                                ok: false,
                                                status: format!("HTTP {}", r.status()),
                                                server_name: None,
                                                online: 0,
                                            });
                                        }
                                        Err(_) => {
                                            let _ = tx.send(NetEvent::PingResult {
                                                ok: false,
                                                status: "Unreachable (offline mode ready)".into(),
                                                server_name: None,
                                                online: 0,
                                            });
                                        }
                                    }
                                });
                            }
                            NetCommand::Register { url, username, password } => {
                                let base = normalize_url(&url);
                                let tx = evt_tx.clone();
                                let c = http.clone();
                                tokio::spawn(async move {
                                    let res = c.post(format!("{base}/api/auth/register"))
                                        .json(&AuthRequest { username, password })
                                        .send()
                                        .await;
                                    handle_auth_response(c, base, res, tx).await;
                                });
                            }
                            NetCommand::Login { url, username, password } => {
                                let base = normalize_url(&url);
                                let tx = evt_tx.clone();
                                let c = http.clone();
                                tokio::spawn(async move {
                                    let res = c.post(format!("{base}/api/auth/login"))
                                        .json(&AuthRequest { username, password })
                                        .send()
                                        .await;
                                    handle_auth_response(c, base, res, tx).await;
                                });
                            }
                            NetCommand::CreateHero { url, token, req } => {
                                let base = normalize_url(&url);
                                let tx = evt_tx.clone();
                                let c = http.clone();
                                tokio::spawn(async move {
                                    match c.post(format!("{base}/api/heroes"))
                                        .bearer_auth(token)
                                        .json(&req)
                                        .send()
                                        .await
                                    {
                                        Ok(r) if r.status().is_success() => {
                                            if let Ok(sh) = r.json::<SingleHeroResponse>().await {
                                                let _ = tx.send(NetEvent::HeroCreated(sh.hero));
                                            }
                                        }
                                        Ok(r) => {
                                            let _ = tx.send(NetEvent::AuthErr(format!("Create hero failed ({})", r.status())));
                                        }
                                        Err(e) => {
                                            let _ = tx.send(NetEvent::AuthErr(e.to_string()));
                                        }
                                    }
                                });
                            }
                            NetCommand::DeleteHero { url, token, hero_id } => {
                                let base = normalize_url(&url);
                                let tx = evt_tx.clone();
                                let c = http.clone();
                                tokio::spawn(async move {
                                    let _ = c.delete(format!("{base}/api/heroes/{hero_id}"))
                                        .bearer_auth(token)
                                        .send()
                                        .await;
                                    let _ = tx.send(NetEvent::HeroDeleted(hero_id));
                                });
                            }
                            NetCommand::SyncHero { url, token, hero, dirty_builds } => {
                                let base = normalize_url(&url);
                                let tx = evt_tx.clone();
                                let c = http.clone();
                                tokio::spawn(async move {
                                    match c.post(format!("{base}/api/sync"))
                                        .bearer_auth(token)
                                        .json(&SyncRequest { hero, dirty_builds })
                                        .send()
                                        .await
                                    {
                                        Ok(r) if r.status().is_success() => {
                                            if let Ok(sr) = r.json::<SyncResponse>().await {
                                                let _ = tx.send(NetEvent::SyncOk(sr));
                                            }
                                        }
                                        Ok(r) => {
                                            let _ = tx.send(NetEvent::SyncErr(format!("Sync status {}", r.status())));
                                        }
                                        Err(_) => {
                                            let _ = tx.send(NetEvent::SyncErr("Server unreachable — saved locally".into()));
                                        }
                                    }
                                });
                            }
                            NetCommand::ConnectWs { url, token, hero_id, planet_id } => {
                                let ws_url = to_ws_url(&url);
                                let tx = evt_tx.clone();
                                let (out_tx, mut out_rx) = mpsc::unbounded_channel::<ClientWsMessage>();
                                ws_out_tx = Some(out_tx);
                                tokio::spawn(async move {
                                    match tokio_tungstenite::connect_async(ws_url).await {
                                        Ok((ws, _)) => {
                                            let (mut sink, mut stream) = ws.split();
                                            if let Ok(join) = serde_json::to_string(&ClientWsMessage::Join {
                                                token,
                                                hero_id,
                                                planet_id,
                                            }) {
                                                let _ = sink.send(WsMsg::Text(join.into())).await;
                                            }
                                            let _ = tx.send(NetEvent::WsConnected);
                                            let writer = tokio::spawn(async move {
                                                while let Some(m) = out_rx.recv().await {
                                                    if let Ok(txt) = serde_json::to_string(&m) {
                                                        if sink.send(WsMsg::Text(txt.into())).await.is_err() {
                                                            break;
                                                        }
                                                    }
                                                }
                                            });
                                            while let Some(Ok(frame)) = stream.next().await {
                                                if let WsMsg::Text(t) = frame {
                                                    if let Ok(msg) = serde_json::from_str::<ServerWsMessage>(&t) {
                                                        let _ = tx.send(NetEvent::WsMessage(msg));
                                                    }
                                                }
                                            }
                                            writer.abort();
                                            let _ = tx.send(NetEvent::WsDisconnected("Disconnected from server".into()));
                                        }
                                        Err(_) => {
                                            let _ = tx.send(NetEvent::WsDisconnected("Live multiplayer offline".into()));
                                        }
                                    }
                                });
                            }
                            NetCommand::DisconnectWs => {
                                ws_out_tx = None;
                            }
                            NetCommand::SendWs(msg) => {
                                if let Some(out) = &ws_out_tx {
                                    let _ = out.send(msg);
                                }
                            }
                        }
                    }
                });
            })
            .expect("Spawn network thread");

        Self {
            cmd_tx,
            evt_rx: Arc::new(Mutex::new(evt_rx)),
            remote_peers: HashMap::new(),
            sync_timer: 0.0,
            state_send_timer: 0.0,
            ws_connected: false,
        }
    }

    pub fn send(&self, cmd: NetCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn send_ws(&self, msg: ClientWsMessage) {
        if self.ws_connected {
            let _ = self.cmd_tx.send(NetCommand::SendWs(msg));
        }
    }
}

async fn handle_auth_response(
    client: reqwest::Client,
    base: String,
    res: Result<reqwest::Response, reqwest::Error>,
    tx: mpsc::UnboundedSender<NetEvent>,
) {
    match res {
        Ok(r) if r.status().is_success() => {
            if let Ok(auth) = r.json::<AuthResponse>().await {
                let heroes = match client
                    .get(format!("{base}/api/heroes"))
                    .bearer_auth(&auth.token)
                    .send()
                    .await
                {
                    Ok(hr) if hr.status().is_success() => hr
                        .json::<HeroesResponse>()
                        .await
                        .map(|h| h.heroes)
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                let _ = tx.send(NetEvent::AuthOk { auth, heroes });
            }
        }
        Ok(r) => {
            let err_txt = r.text().await.unwrap_or_else(|_| "Authentication failed".into());
            let parsed = serde_json::from_str::<serde_json::Value>(&err_txt)
                .ok()
                .and_then(|v| v.get("error").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .unwrap_or(err_txt);
            let _ = tx.send(NetEvent::AuthErr(parsed));
        }
        Err(_) => {
            let _ = tx.send(NetEvent::AuthErr("Cannot reach server. You can play offline.".into()));
        }
    }
}

pub fn normalize_url(input: &str) -> String {
    let s = input.trim().trim_end_matches('/');
    if s.is_empty() {
        "http://127.0.0.1:3001".to_string()
    } else if s.starts_with("http://") || s.starts_with("https://") {
        s.to_string()
    } else {
        format!("http://{s}")
    }
}

fn to_ws_url(input: &str) -> String {
    let base = normalize_url(input);
    if let Some(rest) = base.strip_prefix("https://") {
        format!("wss://{rest}/ws")
    } else if let Some(rest) = base.strip_prefix("http://") {
        format!("ws://{rest}/ws")
    } else {
        format!("ws://{base}/ws")
    }
}

pub struct GameNetPlugin;

impl Plugin for GameNetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(NetworkBridge::start())
            .add_systems(Update, pump_network_events);
    }
}

fn pump_network_events(
    time: Res<Time>,
    mut net: ResMut<NetworkBridge>,
    mut session: ResMut<GameSession>,
) {
    let mut events = Vec::new();
    {
        let Ok(mut rx) = net.evt_rx.lock() else { return };
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }
    }
    let now = time.elapsed_secs_f64();

    for ev in events {
        match ev {
            NetEvent::PingResult { ok, status, server_name, online } => {
                session.online_mode = ok;
                session.server_status = status;
                session.server_online_count = online;
                if server_name.is_some() {
                    session.save.server_name = server_name;
                    session.save_local();
                }
            }
            NetEvent::AuthOk { auth, heroes } => {
                session.auth_loading = false;
                session.auth_error = None;
                session.online_mode = true;
                session.save.auth_token = Some(auth.token);
                session.save.account_id = Some(auth.account_id);
                session.save.username = auth.username;
                session.save.server_name = Some(auth.server_name);
                for ch in heroes {
                    if let Some(local) = session.save.heroes.iter_mut().find(|h| h.id == ch.id) {
                        *local = merge_hero_profiles(local, &ch);
                    } else {
                        session.save.heroes.push(ch);
                    }
                }
                if session.active_hero_id.is_none() {
                    session.active_hero_id = session.save.heroes.first().map(|h| h.id.clone());
                }
                session.save_local();
                session.push_toast("Signed in and synced with server", false);
            }
            NetEvent::AuthErr(msg) => {
                session.auth_loading = false;
                session.auth_error = Some(msg);
            }
            NetEvent::HeroCreated(hero) => {
                session.active_hero_id = Some(hero.id.clone());
                session.save.heroes.push(hero);
                session.creator_open = false;
                session.save_local();
            }
            NetEvent::HeroDeleted(id) => {
                session.save.heroes.retain(|h| h.id != id);
                if session.active_hero_id.as_deref() == Some(&id) {
                    session.active_hero_id = session.save.heroes.first().map(|h| h.id.clone());
                }
                session.save_local();
            }
            NetEvent::SyncOk(resp) => {
                if let Some(local) = session.save.heroes.iter_mut().find(|h| h.id == resp.hero.id) {
                    *local = resp.hero;
                }
                session.save.dirty_builds.clear();
                session.planet_builds = resp.planet_builds.clone();
                let planet_key = session.current_planet.as_str().to_string();
                session
                    .save
                    .cached_builds
                    .insert(planet_key, resp.planet_builds);
                session.save_local();
            }
            NetEvent::SyncErr(msg) => {
                session.push_toast(msg, true);
            }
            NetEvent::WsConnected => {
                net.ws_connected = true;
                session.server_status = "Live multiplayer".into();
            }
            NetEvent::WsDisconnected(msg) => {
                net.ws_connected = false;
                net.remote_peers.clear();
                session.server_status = msg;
            }
            NetEvent::WsMessage(msg) => match msg {
                ServerWsMessage::Welcome { peers, online_count, galaxy_roster, builds, .. } => {
                    net.remote_peers.clear();
                    for p in peers {
                        net.remote_peers.insert(p.hero_id.clone(), p);
                    }
                    session.server_online_count = online_count;
                    session.galaxy_roster = galaxy_roster;
                    session.planet_builds = builds;
                }
                ServerWsMessage::PeerJoined { peer, online_count, galaxy_roster } => {
                    session.chat_lines.push(ChatLine {
                        sender: "System".into(),
                        text: format!("{} entered sector", peer.name),
                        is_system: true,
                    });
                    net.remote_peers.insert(peer.hero_id.clone(), peer);
                    session.server_online_count = online_count;
                    session.galaxy_roster = galaxy_roster;
                }
                ServerWsMessage::PeerLeft { hero_id, online_count, galaxy_roster } => {
                    net.remote_peers.remove(&hero_id);
                    session.server_online_count = online_count;
                    session.galaxy_roster = galaxy_roster;
                }
                ServerWsMessage::PeerState { state } => {
                    net.remote_peers.insert(state.hero_id.clone(), state);
                }
                ServerWsMessage::GalaxyRoster { roster, online_count } => {
                    session.galaxy_roster = roster;
                    session.server_online_count = online_count;
                }
                ServerWsMessage::Chat { from_name, text, .. } => {
                    session.chat_lines.push(ChatLine {
                        sender: from_name,
                        text,
                        is_system: false,
                    });
                    if session.chat_lines.len() > 28 {
                        session.chat_lines.remove(0);
                    }
                }
                ServerWsMessage::MarkEnemy { enemy_key, label, position, weakspot_hint, from_name, .. } => {
                    session.marked_enemies.retain(|m| m.key != enemy_key);
                    session.marked_enemies.push(MarkedEnemy {
                        key: enemy_key,
                        label,
                        weakspot: weakspot_hint,
                        position: Vec3::new(position.x, position.y, position.z),
                        expires_at: now + 20.0,
                    });
                    session.push_toast(format!("{from_name} marked a hostile"), true);
                }
                ServerWsMessage::ShareCoords { from_name, planet_id, position, note, .. } => {
                    session.rescue_beacons.push(RescueBeacon {
                        from_name: from_name.clone(),
                        planet_id,
                        position: Vec3::new(position.x, position.y, position.z),
                        note,
                    });
                    session.push_toast(format!("Pickup beacon from {from_name}"), true);
                }
                ServerWsMessage::BuildPlace { build } => {
                    if !session.planet_builds.iter().any(|b| b.id == build.id) {
                        session.planet_builds.push(build);
                    }
                }
                ServerWsMessage::BuildRemove { build_id, .. } => {
                    session.planet_builds.retain(|b| b.id != build_id);
                }
                ServerWsMessage::ReviveComplete { target_hero_id, from_name, .. } => {
                    if session.active_hero_id.as_deref() == Some(&target_hero_id) {
                        session.downed = false;
                        if let Some(h) = session.active_hero_mut() {
                            h.hp = ((h.max_hp as f32) * 0.65).round() as u32;
                        }
                        session.push_toast(format!("Revived by {from_name}"), false);
                    }
                }
                ServerWsMessage::SquadWipe { message } => {
                    session.push_toast(message, true);
                    session.downed = false;
                    if let Some(h) = session.active_hero_mut() {
                        h.hp = h.max_hp;
                        h.position = Vec3Data::new(h.home_spawn.x, h.home_spawn.y, h.home_spawn.z);
                    }
                }
                ServerWsMessage::VoiceCallInvite { from_hero_id, from_name, planet_id } => {
                    session.incoming_call = Some(IncomingCall {
                        from_hero_id,
                        from_name,
                        planet_id,
                    });
                }
                ServerWsMessage::VoiceCallAccept { from_name, .. } => {
                    session.active_call_with = Some(from_name.clone());
                    session.in_voice = true;
                    session.push_toast(format!("Holo-call connected with {from_name}"), false);
                }
                ServerWsMessage::VoiceCallDecline { from_name, .. } => {
                    session.push_toast(format!("{from_name} declined the call"), true);
                }
                _ => {}
            },
        }
    }

    session.marked_enemies.retain(|m| m.expires_at > now);

    // Periodic autosync every 20 seconds when signed in
    if session.online_mode && session.save.auth_token.is_some() && session.active_hero().is_some() {
        net.sync_timer += time.delta_secs();
        if net.sync_timer > 20.0 {
            net.sync_timer = 0.0;
            if let (Some(token), Some(hero)) = (session.save.auth_token.clone(), session.active_hero().cloned()) {
                net.send(NetCommand::SyncHero {
                    url: session.save.server_url.clone(),
                    token,
                    hero,
                    dirty_builds: session.save.dirty_builds.clone(),
                });
            }
        }
    }
}
