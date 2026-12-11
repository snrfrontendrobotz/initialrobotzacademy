use crate::error::ApiError;

use super::{
    dto::{CourseDetails, CourseSummary},
    repo,
};

pub fn list_courses() -> Vec<CourseSummary> {
    repo::list_courses()
        .into_iter()
        .map(|course| CourseSummary {
            id: course.id,
            slug: course.slug,
            title: course.title,
            status: course.status,
            price_usdc: course.price_usdc,
        })
        .collect()
}

pub fn get_course(course_id: &str) -> Result<CourseDetails, ApiError> {
    let course =
        repo::get_course(course_id).ok_or_else(|| ApiError::not_found("course not found"))?;

    Ok(CourseDetails {
        id: course.id,
        slug: course.slug,
        title: course.title,
        subtitle: course.subtitle,
        status: course.status,
        price_usdc: course.price_usdc,
        lessons: course.lessons,
    })
}
