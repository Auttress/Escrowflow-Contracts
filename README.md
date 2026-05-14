# EscrowFlow Contracts

A professional repository scaffold for the EscrowFlow Soroban smart contracts.
This repo contains the core contract package, documentation, CI automation, and a product requirements reference.

## Repository Overview

- `Cargo.toml` - workspace manifest for the contract package.
- `contracts/escrowflow-contract/` - Soroban smart contract package source.
- `docs/` - product requirements and architecture documentation.
- `.github/workflows/ci.yml` - CI workflow for formatting and tests.
- `CONTRIBUTING.md` - contribution guidelines.

## What is EscrowFlow?

EscrowFlow is a blockchain-powered freelance escrow platform that enables:
- milestone-based payments
- smart contract escrow
- dispute handling
- stablecoin settlements
- transparent on-chain state

## Getting Started

1. Install Rust and the Soroban toolchain.
2. From the repository root, run:

```bash
cargo test --workspace
```

3. Use the contract package under `contracts/escrowflow-contract/` as the primary implementation.

## Documentation

- Product requirements: `docs/PRD.md`
- Contract architecture: `docs/CONTRACT_ARCHITECTURE.md`

## License

This project is released under the MIT License.
