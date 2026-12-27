use crate::db::GameDatabase;
use axum::http::StatusCode;
use starwars_shared::{
    identities_match, merge_hero_profiles, now_iso, PlanetId, SyncRequest, SyncResponse,
};
use std::collections::BTreeSet;

pub fn process_cloud_sync(
    db: &GameDatabase,
    account_id: &str,
    req: &SyncRequest,
) -> Result<(SyncResponse, BTreeSet<PlanetId>), (StatusCode, String)> {
    let mut incoming = req.hero.clone();
    if incoming.account_id != account_id {
        incoming.account_id = account_id.to_string();
    }

    let merged = if let Some(existing) = db.get_hero_by_id(&incoming.id) {
        if existing.account_id != account_id {
            return Err((
                StatusCode::FORBIDDEN,
                "Hero belongs to another account.".to_string(),
            ));
        }
        if !identities_match(&existing.identity, &incoming.identity) {
            return Err((
                StatusCode::FORBIDDEN,
                "Hero identity is immutable after creation.".to_string(),
            ));
        }
        merge_hero_profiles(&existing, &incoming)
    } else {
        incoming.revision = incoming.revision.max(1);
        incoming.updated_at = now_iso();
        incoming
    };

    db.save_hero(&merged)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let mut updated_planets = BTreeSet::new();
    for b in &req.dirty_builds {
        if b.ship_id.is_some() {
            continue;
        }
        let mut clean = b.clone();
        clean.owner_hero_id = merged.id.clone();
        clean.owner_name = merged.identity.name.clone();
        let _ = db.upsert_build(&clean);
        updated_planets.insert(clean.planet_id);
    }

    let planet_builds = db.get_planet_builds(merged.planet_id);
    Ok((
        SyncResponse {
            hero: merged,
            planet_builds,
            synced_at: now_iso(),
        },
        updated_planets,
    ))
}
