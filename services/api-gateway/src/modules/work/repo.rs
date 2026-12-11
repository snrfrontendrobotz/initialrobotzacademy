use super::models::WorkBacklogItem;

pub fn list_backlog() -> Vec<WorkBacklogItem> {
    vec![WorkBacklogItem {
        _id: "work-001",
        _title: "Upcoming roadmap milestone",
    }]
}
