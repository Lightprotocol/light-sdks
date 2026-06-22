//! `Pubkey` is the standard Solana pubkey type.
//!
//! Previously this module defined a custom `Pubkey([u8; 32])` newtype so it
//! could implement zero-copy traits. The zero-copy machinery has been removed,
//! so we now re-export `solana_pubkey::Pubkey` directly.

pub use solana_pubkey::Pubkey;
