use linera_sdk::views::{linera_views, LogView, RegisterView, RootView, ViewStorageContext};
use linera_sdk::base::Amount;
use crate::TipRecord;

/// The full on-chain state of the LineTip application
#[derive(RootView, async_graphql::SimpleObject)]
#[view(context = "ViewStorageContext")]
pub struct LineTip {
    /// Running total of all tips received (in tokens)
    pub total_received: RegisterView<Amount>,

    /// Number of tips received
    pub tip_count: RegisterView<u64>,

    /// Append-only log of every tip
    pub tips: LogView<TipRecord>,
}
