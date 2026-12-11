#[derive(Debug, Clone)]
pub struct CourseModel {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub status: String,
    pub price_usdc: i32,
    pub lessons: usize,
}
