#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;

use self::state::LineTip;
use async_graphql::{EmptyMutation, EmptySubscription, Object, Request, Response, Schema};
use linetip::{LineTipAbi, TipRecord};
use linera_sdk::{
    base::{Amount, WithServiceAbi},
    views::View,
    Service, ServiceRuntime,
};

pub struct LineTipService {
    state: LineTip,
}

linera_sdk::service!(LineTipService);

impl WithServiceAbi for LineTipService {
    type Abi = LineTipAbi;
}

impl Service for LineTipService {
    type Parameters = ();

    async fn new(runtime: ServiceRuntime<Self>) -> Self {
        let state = LineTip::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        LineTipService { state }
    }

    async fn handle_query(&self, request: Request) -> Response {
        let schema = Schema::build(
            QueryRoot { state: &self.state },
            EmptyMutation,
            EmptySubscription,
        )
        .finish();
        schema.execute(request).await
    }
}

struct QueryRoot<'a> {
    state: &'a LineTip,
}

#[Object]
impl<'a> QueryRoot<'a> {
    /// Total tokens received by this tip jar
    async fn total_received(&self) -> Amount {
        *self.state.total_received.get()
    }

    /// Number of tips received so far
    async fn tip_count(&self) -> u64 {
        *self.state.tip_count.get()
    }

    /// All tips from most recent to oldest
    async fn tips(&self) -> Vec<TipRecord> {
        let count = self.state.tips.count();
        let mut tips = self
            .state
            .tips
            .read(0..count)
            .await
            .expect("Failed to read tips");
        tips.reverse();
        tips
    }
}
