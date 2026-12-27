use futures_util::{SinkExt, StreamExt};
use starwars_server::{build_router, create_state, ServerConfig};
use starwars_shared::*;
use tokio_tungstenite::tungstenite::Message as WsMsg;

async fn spawn_test_server() -> String {
    let state = create_state(&ServerConfig {
        db_path: ":memory:".into(),
        server_name: "Test Rim Server".into(),
    })
    .unwrap();
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("127.0.0.1:{port}")
}

#[tokio::test]
async fn register_hero_sync_immutable_identity_and_ws_multiplayer() {
    let host = spawn_test_server().await;
    let base = format!("http://{host}");
    let client = reqwest::Client::new();

    // Health check
    let health: ServerHealthResponse = client
        .get(format!("{base}/api/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(health.ok);
    assert_eq!(health.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(health.planets.len(), 8);

    // Register player
    let auth: AuthResponse = client
        .post(format!("{base}/api/auth/register"))
        .json(&AuthRequest {
            username: "luke_test".into(),
            password: "forcepassword".into(),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!auth.token.is_empty());

    // Create hero
    let created: SingleHeroResponse = client
        .post(format!("{base}/api/heroes"))
        .bearer_auth(&auth.token)
        .json(&CreateHeroRequest {
            name: "Kaelen".into(),
            archetype: HeroArchetype::JediSurvivor,
            species: HeroSpecies::Human,
            primary_color: None,
            secondary_color: None,
            skin_color: None,
            saber_crystal_color: Some("#38c6ff".into()),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut hero = created.hero;

    // Tamper identity -> MUST reject 403
    let mut tampered = hero.clone();
    tampered.identity.archetype = HeroArchetype::RebelSlicer;
    let res = client
        .post(format!("{base}/api/sync"))
        .bearer_auth(&auth.token)
        .json(&SyncRequest {
            hero: tampered,
            dirty_builds: vec![],
        })
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), reqwest::StatusCode::FORBIDDEN);

    // Valid cloud sync with offline build
    hero.credits = 888;
    hero.updated_at = now_iso();
    let build = PlacedBuild {
        id: "bld_test_1".into(),
        owner_hero_id: hero.id.clone(),
        owner_name: hero.identity.name.clone(),
        planet_id: PlanetId::Tatooine,
        piece_id: "armor_forge".into(),
        x: 12.0,
        y: 0.0,
        z: 8.0,
        rot_y: 0.0,
        scale: 1.0,
        color: "#734636".into(),
        custom_label: None,
        ship_id: None,
        created_at: now_iso(),
        updated_at: now_iso(),
        deleted: false,
    };
    let synced: SyncResponse = client
        .post(format!("{base}/api/sync"))
        .bearer_auth(&auth.token)
        .json(&SyncRequest {
            hero: hero.clone(),
            dirty_builds: vec![build],
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(synced.hero.credits, 888);
    assert_eq!(synced.planet_builds.len(), 1);

    // WebSocket join + welcome returns build + ping/pong
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{host}/ws"))
        .await
        .unwrap();
    let join_json = serde_json::to_string(&ClientWsMessage::Join {
        token: auth.token,
        hero_id: hero.id,
        planet_id: PlanetId::Tatooine,
    })
    .unwrap();
    ws.send(WsMsg::Text(join_json.into())).await.unwrap();

    let welcome_raw = ws.next().await.unwrap().unwrap().into_text().unwrap();
    let welcome: ServerWsMessage = serde_json::from_str(&welcome_raw).unwrap();
    match welcome {
        ServerWsMessage::Welcome { builds, online_count, .. } => {
            assert_eq!(builds.len(), 1);
            assert_eq!(online_count, 1);
        }
        other => panic!("Expected Welcome, got {other:?}"),
    }
}
