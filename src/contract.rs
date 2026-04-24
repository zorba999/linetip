#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;

use self::state::LineTip;
use linetip::{LineTipAbi, Message, Operation, TipRecord};
use linera_sdk::{
    base::{Account, AccountOwner, Amount, WithContractAbi},
    views::View,
    Contract, ContractRuntime,
};

pub struct LineTipContract {
    state: LineTip,
    runtime: ContractRuntime<Self>,
}

linera_sdk::contract!(LineTipContract);

impl WithContractAbi for LineTipContract {
    type Abi = LineTipAbi;
}

impl Contract for LineTipContract {
    type Message = Message;
    /// The owner's AccountOwner is stored as application parameter at creation
    type Parameters = AccountOwner;
    type InstantiationArgument = ();

    async fn load(runtime: ContractRuntime<Self>) -> Self {
        let state = LineTip::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        LineTipContract { state, runtime }
    }

    async fn instantiate(&mut self, _argument: ()) {}

    async fn execute_operation(&mut self, operation: Operation) -> () {
        match operation {
            Operation::Tip { amount, message } => {
                assert!(
                    amount > Amount::ZERO,
                    "Tip amount must be greater than zero"
                );
                let signer = self
                    .runtime
                    .authenticated_signer()
                    .expect("Tip must be signed");

                // Move tokens from signer → this app's account on this chain
                self.runtime.transfer(
                    Some(signer),
                    Account::chain(self.runtime.chain_id()),
                    amount,
                );

                self.record_tip(AccountOwner::User(signer), amount, message)
                    .await;
            }

            Operation::Withdraw => {
                let owner = self.runtime.application_parameters();
                let signer = self
                    .runtime
                    .authenticated_signer()
                    .expect("Withdraw must be signed");

                assert_eq!(
                    AccountOwner::User(signer),
                    owner,
                    "Only the owner can withdraw"
                );

                let balance = self.runtime.chain_balance();
                if balance > Amount::ZERO {
                    self.runtime.transfer(
                        None,
                        Account::owner(self.runtime.chain_id(), owner),
                        balance,
                    );
                }
            }
        }
    }

    /// Handle incoming cross-chain tip messages
    async fn execute_message(&mut self, message: Message) {
        match message {
            Message::Tip {
                from,
                amount,
                message,
            } => {
                self.record_tip(from, amount, message).await;
            }
        }
    }

    async fn store(mut self) {
        self.state.save().await.expect("Failed to save state");
    }
}

impl LineTipContract {
    async fn record_tip(&mut self, from: AccountOwner, amount: Amount, message: String) {
        let tip = TipRecord {
            from,
            amount,
            message,
        };
        self.state.tips.push(tip);

        let total = *self.state.total_received.get();
        self.state.total_received.set(total.saturating_add(amount));

        let count = *self.state.tip_count.get();
        self.state.tip_count.set(count + 1);
    }
}
