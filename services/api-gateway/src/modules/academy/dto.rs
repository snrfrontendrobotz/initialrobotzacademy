use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CourseSummary {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub status: String,
    pub price_usdc: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct CourseDetails {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub status: String,
    pub price_usdc: i32,
    pub lessons: usize,
}
