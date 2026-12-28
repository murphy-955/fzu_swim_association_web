use axum::middleware;
use axum::routing::{get, post};
use axum::Router;

use crate::api::admin::auth::admin_access_auth;
use crate::app::AppState;

use super::auth::fun_volunteer_auth;
use super::{admin_event, admin_game, admin_result, admin_road, admin_team, admin_volunteer, public_game, volunteer};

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
        .route("/createTeam", post(admin_team::create_team))
        .route("/updateTeam", post(admin_team::update_team))
        .route("/deleteTeam", post(admin_team::delete_team))
        .route("/getTeamList", post(admin_team::get_team_list))
        .route("/assignRoad", post(admin_road::assign_road))
        .route("/updateRoad", post(admin_road::update_road))
        .route("/getVolunteerList", post(admin_volunteer::get_volunteer_list))
        .route("/createVolunteer", post(admin_volunteer::create_volunteer))
        .route("/updateVolunteer", post(admin_volunteer::update_volunteer))
        .route("/deleteVolunteer", post(admin_volunteer::delete_volunteer))
        .route("/importVolunteers", post(admin_volunteer::import_volunteers))
        .route("/getResults", post(admin_result::get_results))
        .route("/updateResult", post(admin_result::update_result))
        .route_layer(middleware::from_fn_with_state(state.clone(), admin_access_auth));

    let volunteer_public = Router::new()
        .route("/login", post(volunteer::login))
        .route("/queryCompetition", get(volunteer::query_competition));
    let volunteer_protected = Router::new()
        .route("/getEventList", post(volunteer::get_event_list))
        .route("/uploadResult", post(volunteer::upload_result))
        .route("/reviewResults", post(volunteer::review_results))
        .route("/confirmResults", post(volunteer::confirm_results))
        .route_layer(middleware::from_fn_with_state(state.clone(), fun_volunteer_auth));
    let volunteer_routes = volunteer_public.merge(volunteer_protected);

    let public_routes = Router::new()
        .route("/list", get(public_game::list))
        .route("/detail", get(public_game::detail))
        .route("/getEventResults", get(public_game::get_event_results))
        .route("/getTotalPoints", get(public_game::get_total_points))
        .route("/foulReason", get(public_game::foul_reason));

    let mut router = Router::new();
    for prefix in ["/api/v1/admin/fun", "/admin/fun"] {
        router = router.nest(prefix, admin_routes.clone());
    }
    for prefix in [
        "/api/v1/funVolunteer",
        "/api/v1/fun/volunteer",
        "/api/funVolunteer",
    ] {
        router = router.nest(prefix, volunteer_routes.clone());
    }
    for prefix in ["/api/v1/funGame", "/api/v1/fun/game", "/api/funGame"] {
        router = router.nest(prefix, public_routes.clone());
    }
    router
}
