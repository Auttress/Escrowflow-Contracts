# EscrowFlow Contract

This package contains the Soroban smart contract implementation for EscrowFlow escrow and dispute resolution.

## Contract responsibilities

- Create escrow agreements with client, freelancer, arbiter, and stablecoin details.
- Track escrow lifecycle states.
- Release milestone funds.
- Initiate refunds and disputes.
- Resolve disputes through an arbiter.

## Build

From the repository root:

```bash
cargo test --workspace
```

## Notes

This contract is intended to run on the Stellar Soroban platform. Token transfer hooks should be implemented in the contract business logic before production deployment.
