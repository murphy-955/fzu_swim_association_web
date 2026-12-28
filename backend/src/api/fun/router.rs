use axum::middleware;
use axum::routing::post;
use axum::Router;

use crate::api::admin::auth::admin_access_auth;
use crate::app::AppState;

use super::{admin_event, admin_game};

pub fn fun_routers(state: AppState) -> Router<AppState> {
    let admin_routes = Router::new()
        .route("/createGame", post(admin_game::create_game))
        .route("/updateGame", post(admin_game::update_game))
        .route("/deleteGame", post(admin_game::delete_game))
        .route("/getGameList", post(admin_game::get_game_list))
        .route("/createEvent", post(admin_event::create_event))
        .route("/updateEvent", post(admin_event::update_event))
        .route("/deleteEvent", post(admin_event::delete_event))
        .route("/getEventList", post(admin_event::get_event_list))
        .route_layer(middleware::from_fn_with_state(state.clone(), admin_access_auth));

    let mut router = Router::new();
    for prefix in ["/api/v1/admin/fun", "/admin/fun"] {
        router = router.nest(prefix, admin_routes.clone());
    }
    router
}
