use crate::auth::{generate_token, hash_password, require_auth, verify_password};
use crate::db::GameDatabase;
use crate::multiplayer::MultiplayerHub;
use crate::sync::process_cloud_sync;
use axum::extract::{Path, State, WebSocketUpgrade};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;
use starwars_shared::{
    create_new_hero, now_iso, AuthRequest, AuthResponse, CreateHeroRequest, HeroesResponse,
    PlanetBuildsResponse, PlanetId, ServerHealthResponse, ServerWsMessage, SingleHeroResponse,
    SyncRequest,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Clone)]
pub struct ServerConfig {
    pub db_path: String,
    pub server_name: String,
}

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<GameDatabase>,
    pub hub: MultiplayerHub,
    pub server_name: String,
}

pub fn create_state(cfg: &ServerConfig) -> Result<AppState, rusqlite::Error> {
    let db = Arc::new(GameDatabase::open(&cfg.db_path)?);
    Ok(AppState {
        db,
        hub: MultiplayerHub::new(),
        server_name: cfg.server_name.clone(),
    })
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/planets/{planet_id}/builds", get(get_planet_builds))
        .route("/api/heroes", get(list_heroes).post(create_hero))
        .route("/api/heroes/{hero_id}", delete(delete_hero))
        .route("/api/sync", post(cloud_sync))
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> Json<ServerHealthResponse> {
    Json(ServerHealthResponse {
        ok: true,
        server_name: state.server_name,
        version: env!("CARGO_PKG_VERSION").to_string(),
        online_players: state.hub.online_count(),
        planets: PlanetId::ALL.to_vec(),
        server_time: now_iso(),
    })
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<AuthRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, Json<serde_json::Value>)> {
    let username = req.username.trim();
    if username.len() < 3 || username.len() > 24 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Username must be 3 to 24 characters." })),
        ));
    }
    if req.password.len() < 4 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Passcode must be at least 4 characters." })),
        ));
    }
    if state.db.get_account_by_username(username).is_some() {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({ "error": "Username is already registered on this server." })),
        ));
    }
    let account_id = format!("acc_{}", Uuid::new_v4().simple());
    let pw_hash = hash_password(&req.password);
    state
        .db
        .create_account(&account_id, username, &pw_hash)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
        })?;
    let token = generate_token();
    state.db.create_session(&token, &account_id).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;
    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            account_id,
            username: username.to_string(),
            server_name: state.server_name,
        }),
    ))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<AuthRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<serde_json::Value>)> {
    let username = req.username.trim();
    let Some(account) = state.db.get_account_by_username(username) else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid username or passcode." })),
        ));
    };
    if !verify_password(&req.password, &account.password_hash) {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid username or passcode." })),
        ));
    }
    let token = generate_token();
    state.db.create_session(&token, &account.id).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;
    Ok(Json(AuthResponse {
        token,
        account_id: account.id,
        username: account.username,
        server_name: state.server_name,
    }))
}

async fn get_planet_builds(
    State(state): State<AppState>,
    Path(planet_id): Path<String>,
) -> Result<Json<PlanetBuildsResponse>, (StatusCode, Json<serde_json::Value>)> {
    let Some(pid) = PlanetId::from_str_id(&planet_id) else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Unknown planet." })),
        ));
    };
    Ok(Json(PlanetBuildsResponse {
        planet_id: pid,
        builds: state.db.get_planet_builds(pid),
    }))
}

async fn list_heroes(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<HeroesResponse>, (StatusCode, Json<serde_json::Value>)> {
    let Some(acc) = require_auth(&state.db, &headers) else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Authorization required." })),
        ));
    };
    Ok(Json(HeroesResponse {
        heroes: state.db.list_heroes_by_account(&acc.id),
    }))
}

async fn create_hero(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateHeroRequest>,
) -> Result<(StatusCode, Json<SingleHeroResponse>), (StatusCode, Json<serde_json::Value>)> {
    let Some(acc) = require_auth(&state.db, &headers) else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Authorization required." })),
        ));
    };
    if state.db.list_heroes_by_account(&acc.id).len() >= 8 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Maximum of 8 heroes per account reached." })),
        ));
    }
    let hero = create_new_hero(
        &acc.id,
        &req.name,
        req.archetype,
        req.species,
        req.primary_color.as_deref(),
        req.secondary_color.as_deref(),
        req.skin_color.as_deref(),
        req.saber_crystal_color.as_deref(),
    );
    state.db.save_hero(&hero).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e })),
        )
    })?;
    Ok((StatusCode::CREATED, Json(SingleHeroResponse { hero })))
}

async fn delete_hero(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(hero_id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let Some(acc) = require_auth(&state.db, &headers) else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Authorization required." })),
        ));
    };
    if !state.db.delete_hero(&hero_id, &acc.id) {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Hero not found." })),
        ));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn cloud_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SyncRequest>,
) -> Result<Json<starwars_shared::SyncResponse>, (StatusCode, Json<serde_json::Value>)> {
    let Some(acc) = require_auth(&state.db, &headers) else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Authorization required." })),
        ));
    };
    let (resp, updated_planets) = process_cloud_sync(&state.db, &acc.id, &req)
        .map_err(|(code, msg)| (code, Json(json!({ "error": msg }))))?;

    for b in &req.dirty_builds {
        if b.ship_id.is_none() && updated_planets.contains(&b.planet_id) {
            if b.deleted {
                state.hub.broadcast_planet(
                    b.planet_id,
                    &ServerWsMessage::BuildRemove {
                        build_id: b.id.clone(),
                        planet_id: b.planet_id,
                        by_hero_id: resp.hero.id.clone(),
                    },
                    None,
                );
            } else {
                state.hub.broadcast_planet(
                    b.planet_id,
                    &ServerWsMessage::BuildPlace { build: b.clone() },
                    None,
                );
            }
        }
    }

    Ok(Json(resp))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| state.hub.handle_socket(socket, state.db))
}
