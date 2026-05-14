# EscrowFlow Contract Architecture

This repository contains the Soroban smart contract implementation for EscrowFlow escrow and dispute management.

## Core contract responsibilities

- Create and manage escrow agreements for milestone-based freelance work.
- Record client, freelancer, and arbiter addresses on-chain.
- Track escrow status: open, disputed, completed, and refunded.
- Provide discrete methods for releasing funds, opening disputes, and resolving disputes.

## Data model

- `Escrow`
  - client address
  - freelancer address
  - arbiter address
  - stablecoin token address
  - escrow amount
  - current status

- `EscrowStatus`
  - Open
  - Disputed
  - Completed
  - Refunded

## Development notes

- The smart contract is designed as a Soroban Rust package.
- Actual stablecoin transfers should be integrated via approved token transfer operations.
- Authorization checks must ensure only permitted parties can release funds or resolve disputes.

## Repository layout

- `contracts/escrowflow-contract/`
  - Soroban smart contract source
  - tests and contract metadata
- `docs/`
  - product requirements, architecture notes, and governance documentation
- `.github/workflows/`
  - CI automation for formatting and testing
