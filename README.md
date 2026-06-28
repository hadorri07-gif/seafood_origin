# seafood_origin

## Project Title
seafood_origin

## Project Description
seafood_origin is a Soroban smart contract that tracks the provenance of
seafood from the moment it is caught to the moment it reaches a consumer.
Fishing vessels log a tamper-evident catch record for each batch —
including species, fishing area, catch method, and catch date — and every
subsequent handler in the supply chain (processor, distributor, retailer,
market) appends a custody record to the batch's on-chain history.
Consumers, regulators, and marketplaces can verify the full chain of
custody, check whether a batch has been flagged for recall, and trust the
origin claims printed on the package instead of trusting a paper trail
that can be forged, lost, or quietly rewritten.

## Project Vision
Our vision is a global seafood supply chain where origin is provable, not
just printed on a label. By anchoring every catch and every handoff to a
public, immutable ledger, seafood_origin aims to fight illegal, unreported,
and unregulated (IUU) fishing, reduce seafood fraud, and let conscious
consumers verify that the fish on their plate is the fish they were sold.
Long-term, we see seafood_origin as a reusable primitive for any
"physical-good provenance" use case that benefits from an append-only,
auditable chain of custody — from wild-caught seafood to fair-trade
coffee, conflict-free minerals, and organic produce.

## Key Features
- **Catch recording** — A vessel authorizes and writes an immutable
  `CatchRecord` for each batch (species, area, method, catch date) that
  becomes the root of the provenance chain. The catch can only be written
  once per `batch_id`.
- **Custody transfer** — Downstream handlers (processors, distributors,
  retailers) append a `CustodyRecord` (handler, location, received_at) to
  the batch, building a verifiable handoff history. Each hop is
  authorized by the receiving handler.
- **Origin verification** — Anyone can call `verify_origin` to read the
  number of custody hops for a batch and judge whether the chain of
  custody is plausible for the claimed journey.
- **Intact check** — `is_intact` returns whether a batch is still trusted
  (recorded and not recalled), useful for consumer-facing UIs, POS
  systems, and marketplace filters.
- **Regulator recall** — An authorized address can flag a batch with a
  free-text reason via `recall_batch`; once recalled, downstream
  consumers can detect it on-chain in a single call.
- **Packed metadata view** — `get_catch` returns a single `u32` summary
  of the batch's catch timing, ideal for low-bandwidth client checks.
- **No XLM required** — The contract stores provenance data only. There
  are no token transfers, no fees beyond Stellar's base fee, and no
  off-chain oracle dependency.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** supply_chain dApp — see `contracts/seafood_origin/src/lib.rs` for the full seafood_origin business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CDY4PLNREAY2YLCAIEPUKI7VG4A3US5TS66JJN5L7EDKC6NYCJJE3KNU`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/f44dc0b022d3544119961a127a4eaf4c577d6712fd928562102ee1735e8818b1`

## Future Scope
- **Rich metadata** — Attach IPFS / Arweave hashes for catch photos,
  vessel licenses, and sustainability certifications (MSC, ASC, Friend of
  the Sea) so the on-chain record can be cross-checked against
  photographic and documentary evidence.
- **Multi-signature authorities** — Require N-of-M regulator signatures
  before a recall becomes effective, so a single compromised key cannot
  wipe out a legitimate batch.
- **Cross-chain bridge** — Mirror provenance to other chains (customs
  clearance systems, retailer loyalty programs) without re-typing the
  chain, using Soroban's auth/XDR primitives.
- **Native asset linkage** — Issue a "freshness" or "sustainable catch"
  badge as a Stellar classic asset gated by the contract's `is_intact`
  and chain-length checks, so consumers can hold a transferable proof
  of responsible sourcing.
- **Lightweight SDKs** — Typed client libraries in JavaScript, Python,
  and Rust so marketplaces, restaurant POS systems, and customs tools
  can integrate verification with a single contract call.
- **Privacy-preserving variants** — Optional hashed-handler mode for
  business-sensitive supply chains, where the public sees a hop count
  but only auditors can de-anonymize the handler addresses.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `seafood_origin` (supply_chain)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
