pub mod auth;
pub mod config;
pub mod domain;
pub mod error;
pub mod routes;
pub mod services;
pub mod state;

use axum::{routing::get, Router};
use state::AppState;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(routes::health::health))
        .nest("/api/auth", routes::auth::router())
        .nest(
            "/api",
            routes::hub::router()
                .merge(routes::finance::router())
                .merge(routes::bank::router())
                .merge(routes::calendar::router())
                .merge(routes::lunar::router())
                .merge(routes::habits::router())
                .merge(routes::study::router())
                .merge(routes::assistant::router())
                .merge(routes::music::router())
                .merge(routes::settings::router()),
        )
        .with_state(state)
}
