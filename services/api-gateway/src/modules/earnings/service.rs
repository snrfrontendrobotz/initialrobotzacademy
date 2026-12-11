use super::dto::EarningsStatus;

pub fn status() -> EarningsStatus {
    let _ = super::repo::latest_snapshot();
    EarningsStatus {
        todo: true,
        module: "earnings",
        message: "earnings analytics APIs are scaffolded for future RobotzPay integration",
    }
}
