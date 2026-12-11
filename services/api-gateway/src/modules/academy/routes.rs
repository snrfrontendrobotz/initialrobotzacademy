use axum::{extract::Path, routing::get, Json, Router};

use crate::error::ApiError;

use super::dto::{CourseDetails, CourseSummary};

pub fn router() -> Router<crate::server::state::AppState> {
    Router::new()
        .route("/courses", get(list_courses))
        .route("/courses/:id", get(get_course))
}

async fn list_courses() -> Json<Vec<CourseSummary>> {
    Json(super::service::list_courses())
}

async fn get_course(Path(id): Path<String>) -> Result<Json<CourseDetails>, ApiError> {
    super::service::get_course(&id).map(Json)
}
