use super::models::CourseModel;

pub fn list_courses() -> Vec<CourseModel> {
    vec![
        CourseModel {
            id: "5cd7f65e-c8c4-4939-b65f-9718cd5ecde4".to_owned(),
            slug: "mastering-solana-dapps".to_owned(),
            title: "Mastering Solana dApps".to_owned(),
            subtitle: Some("Production patterns for on-chain + web".to_owned()),
            status: "live".to_owned(),
            price_usdc: 199,
            lessons: 24,
        },
        CourseModel {
            id: "44efb9f5-34f6-4ee2-b0bb-f682d6f795db".to_owned(),
            slug: "psychtech-mind-and-machine".to_owned(),
            title: "PsycheTech: Mind and Machine".to_owned(),
            subtitle: Some("Neuroscience-informed product systems".to_owned()),
            status: "review".to_owned(),
            price_usdc: 149,
            lessons: 18,
        },
    ]
}

pub fn get_course(course_id: &str) -> Option<CourseModel> {
    list_courses()
        .into_iter()
        .find(|course| course.id == course_id)
}
