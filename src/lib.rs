use async_graphql::SimpleObject;
use linera_sdk::base::{AccountOwner, Amount, ContractAbi, ServiceAbi};
use serde::{Deserialize, Serialize};

pub struct LineTipAbi;

impl ContractAbi for LineTipAbi {
    type Operation = Operation;
    type Response = ();
}

impl ServiceAbi for LineTipAbi {
    type Query = async_graphql::Request;
    type QueryResponse = async_graphql::Response;
}

/// Operations that users can perform
#[derive(Debug, Deserialize, Serialize)]
pub enum Operation {
    /// Send a tip with an optional message
    Tip { amount: Amount, message: String },
    /// Owner only: withdraw all collected tips
    Withdraw,
}

/// Cross-chain messages
#[derive(Debug, Deserialize, Serialize)]
pub enum Message {
    Tip {
        from: AccountOwner,
        amount: Amount,
        message: String,
    },
}

/// A single tip record stored on-chain
#[derive(Debug, Clone, Deserialize, Serialize, SimpleObject)]
pub struct TipRecord {
    pub from: AccountOwner,
    pub amount: Amount,
    pub message: String,
}
