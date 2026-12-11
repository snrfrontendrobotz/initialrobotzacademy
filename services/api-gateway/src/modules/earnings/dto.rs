use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct EarningsStatus {
    pub todo: bool,
    pub module: &'static str,
    pub message: &'static str,
}
