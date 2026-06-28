#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, String, Symbol, Vec};

/// `seafood_origin` is a Soroban smart contract that records the on-chain
/// provenance of a seafood batch from the moment it is caught to the moment
/// it reaches a consumer. A fishing vessel writes an immutable `CatchRecord`
/// for the batch, and every downstream handler in the supply chain
/// (processor, distributor, retailer, market) appends a `CustodyRecord` to
/// the batch's custody chain. Consumers and regulators can then verify the
/// full chain of custody and check whether the batch has been recalled.
#[contract]
pub struct SeafoodOrigin;

/// On-chain record of the original catch. Written once by the vessel via
/// `record_catch` and never modified afterwards.
#[contracttype]
#[derive(Clone)]
pub struct CatchRecord {
    pub vessel: Address,
    pub species: Symbol,
    pub area: Symbol,
    pub method: Symbol,
    pub catch_date: u64,
    pub recorded_at: u64,
}

/// One hop in the supply chain. Appended to a batch's custody chain by the
/// receiving handler via `transfer_custody`.
#[contracttype]
#[derive(Clone)]
pub struct CustodyRecord {
    pub handler: Address,
    pub location: Symbol,
    pub received_at: u64,
}

#[contractimpl]
impl SeafoodOrigin {
    /// Record a new catch for a batch of fish. The vessel must authorize
    /// the transaction with `require_auth`. Stores the immutable origin
    /// metadata — species, fishing area, catch method, and catch date —
    /// that subsequent handlers and consumers will verify down the supply
    /// chain. Panics if the batch has already been recorded.
    pub fn record_catch(
        env: Env,
        vessel: Address,
        batch_id: Symbol,
        species: Symbol,
        area: Symbol,
        method: Symbol,
        catch_date: u64,
    ) {
        vessel.require_auth();

        if env.storage().instance().has(&batch_id) {
            panic!("Batch already recorded");
        }

        let record = CatchRecord {
            vessel,
            species,
            area,
            method,
            catch_date,
            recorded_at: env.ledger().timestamp(),
        };

        env.storage().instance().set(&batch_id, &record);
    }

    /// Transfer custody of a batch to a new handler along the supply
    /// chain. The receiving handler must authorize the transaction with
    /// `require_auth`. Appends a `CustodyRecord` (handler, location,
    /// received_at) to the batch's custody chain, building an auditable
    /// history of who handled the seafood and where. Panics if the batch
    /// has not been recorded yet.
    pub fn transfer_custody(
        env: Env,
        handler: Address,
        batch_id: Symbol,
        location: Symbol,
        received_at: u64,
    ) {
        handler.require_auth();

        if !env.storage().instance().has(&batch_id) {
            panic!("Batch not found");
        }

        let key = (Symbol::new(&env, "custody"), batch_id);
        let mut chain: Vec<CustodyRecord> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env));

        chain.push_back(CustodyRecord {
            handler,
            location,
            received_at,
        });

        env.storage().instance().set(&key, &chain);
    }

    /// Verify the origin chain of a batch and return the number of custody
    /// hops the batch has gone through. A return value of `0` means the
    /// batch is still with the original vessel and has not yet been
    /// transferred. Consumers and marketplaces can use this to gauge how
    /// far the seafood has travelled before it reaches them.
    pub fn verify_origin(env: Env, batch_id: Symbol) -> u32 {
        let key = (Symbol::new(&env, "custody"), batch_id);
        let chain: Vec<CustodyRecord> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env));
        chain.len()
    }

    /// View a packed summary of a batch's catch metadata as a single `u32`.
    /// The lower 16 bits hold the low 16 bits of the catch date, and the
    /// upper 16 bits hold the low 16 bits of the on-chain recorded-at
    /// timestamp. Returns `0` if the batch has not been recorded. This is
    /// a lightweight read suitable for client-side provenance checks; the
    /// full `CatchRecord` is stored on-chain and can be re-derived from
    /// the original `record_catch` invocation.
    pub fn get_catch(env: Env, batch_id: Symbol) -> u32 {
        let record: CatchRecord = match env.storage().instance().get(&batch_id) {
            Some(r) => r,
            None => return 0,
        };
        let date_part = (record.catch_date & 0xFFFF) as u32;
        let rec_part = ((record.recorded_at & 0xFFFF) as u32) << 16;
        date_part | rec_part
    }

    /// Returns `true` if the batch has a recorded catch and has not been
    /// recalled by an authority. Consumers can use this to gate purchases
    /// or display a safety check on the provenance UI, and POS systems
    /// can refuse to scan a recalled batch at checkout.
    pub fn is_intact(env: Env, batch_id: Symbol) -> bool {
        if !env.storage().instance().has(&batch_id) {
            return false;
        }
        let key = Symbol::new(&env, "recalled");
        let recalled: Map<Symbol, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        recalled.get(batch_id).is_none()
    }

    /// Recall a batch by recording a free-text reason on-chain. The
    /// authority address must authorize the transaction with
    /// `require_auth`. Once recalled, `is_intact` will return `false` for
    /// this batch and downstream consumers can detect that it has been
    /// flagged (for example, for contamination, mislabeling, or a quota
    /// breach). Panics if the batch has not been recorded yet.
    pub fn recall_batch(env: Env, authority: Address, batch_id: Symbol, reason: String) {
        authority.require_auth();

        if !env.storage().instance().has(&batch_id) {
            panic!("Batch not found");
        }

        let key = Symbol::new(&env, "recalled");
        let mut recalled: Map<Symbol, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        recalled.set(batch_id, reason);
        env.storage().instance().set(&key, &recalled);
    }
}
