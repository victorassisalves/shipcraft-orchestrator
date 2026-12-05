//! Core of the orchestrator: the item state machine, the scheduler and the ports.
//!
//! This crate knows nothing about git hosting, agents or user interfaces
//! (ADR-004). Adapters implement its ports; entry points translate to its
//! commands. `architecture/blueprint.toml` lists what it may depend on.
