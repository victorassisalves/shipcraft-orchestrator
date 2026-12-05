//! Architecture tests. They read `architecture/blueprint.toml` and every
//! crate manifest, and fail when a crate depends on something its layer does
//! not allow (ADR-004, BDR-001 ER-1). See `tests/blueprint.rs`.
