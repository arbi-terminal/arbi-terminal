use std::collections::HashSet;

use uuid::Uuid;

#[derive(Debug)]
pub struct Subscription {
    pub trade_ticker: String,
    pub cycle_ids: HashSet<Uuid>,
}

impl Subscription {
    pub fn new(trade_ticker: String) -> Self {
        Self {
            trade_ticker,
            cycle_ids: HashSet::new(),
        }
    }

    pub fn add(&mut self, cycle_id: Uuid) {
        self.cycle_ids.insert(cycle_id);
    }

    pub fn delete(&mut self, cycle_id: Uuid) {
        self.cycle_ids.remove(&cycle_id);
    }
}
