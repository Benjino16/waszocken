//! HTTP layer: routing, extractors, request/response shapes and error mapping.
//! Handlers stay thin and delegate to `service`.

use axum::{
    Router,
    routing::{get, patch, post, put},
};

use crate::app::AppState;

mod auth;
mod entries;
mod error;
mod games;
mod health;
mod lists;
mod members;
pub mod rate_limit;
mod ratings;

pub fn router(ip: rate_limit::ClientIp) -> Router<AppState> {
    let public = Router::new().route("/health", get(health::health)).route(
        "/lists",
        post(lists::create).layer(rate_limit::create_list(ip.clone())),
    );

    // Everything below requires a list token (see auth::ListAccess).
    let list = Router::new()
        .route("/list", get(lists::get).patch(lists::update))
        .route("/list/members", get(members::list).post(members::create))
        .route(
            "/list/members/{id}",
            patch(members::rename).delete(members::remove),
        )
        .route("/list/entries", get(entries::list_active))
        .route("/list/entries/removed", get(entries::list_removed))
        .route("/list/search", get(games::search))
        .route("/list/entries/manual", post(entries::create_manual))
        .route(
            "/list/entries/provider",
            post(entries::create_from_provider),
        )
        .route(
            "/list/entries/{id}",
            patch(entries::update).delete(entries::remove),
        )
        .route(
            "/list/entries/{id}/played",
            put(entries::mark_played).delete(entries::unmark_played),
        )
        .route("/list/entries/{id}/restore", post(entries::restore))
        .route(
            "/list/entries/{id}/votes/{member_id}",
            put(ratings::vote).delete(ratings::unvote),
        )
        .route(
            "/list/entries/{id}/owners/{member_id}",
            put(ratings::own).delete(ratings::disown),
        )
        .route_layer(rate_limit::token_lookup(ip));

    public.merge(list)
}
