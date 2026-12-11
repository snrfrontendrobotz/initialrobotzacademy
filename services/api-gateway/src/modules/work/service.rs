use super::dto::WorkStatus;

pub fn status() -> WorkStatus {
    let _ = super::repo::list_backlog();
    WorkStatus {
        todo: true,
        module: "work",
        message: "work planning APIs are scaffolded and awaiting product requirements",
    }
}
