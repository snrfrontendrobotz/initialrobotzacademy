use super::models::EarningsSnapshot;

pub fn latest_snapshot() -> EarningsSnapshot {
    EarningsSnapshot { _gross_usd: 0 }
}
