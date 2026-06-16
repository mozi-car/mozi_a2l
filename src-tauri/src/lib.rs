//! rust-a2l — A2L file generation tool for automotive ECU calibration
//!
//! Core pipeline: ELF → Symbol DB → User Selection → A2L Output

pub mod a2l;
pub mod database;
pub mod elf;
pub mod export;
pub mod parser;
pub mod types;
pub mod writer;

pub use parser::ElfParser;
pub use types::{Symbol, SymbolType};
pub use writer::A2lWriter;
