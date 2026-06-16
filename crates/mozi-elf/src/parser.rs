use object::{File, Object, ObjectSection};
use std::path::Path;

// Re-export SymbolEntry so consumers can get it from parser module
pub use super::symbols::SymbolEntry;

#[derive(Debug, thiserror::Error)]
pub enum ElfError {
    #[error("Failed to read ELF file: {0}")]
    ReadError(String),
    #[error("Invalid ELF format: {0}")]
    InvalidFormat(String),
}

/// ELF 文件解析器
pub struct ElfParser {
    pub file: File<'static>,
    pub rodata_offset: Option<u64>,
    pub rodata_size: Option<u64>,
    pub data_offset: Option<u64>,
    pub data_size: Option<u64>,
    pub bss_offset: Option<u64>,
    pub bss_size: Option<u64>,
}

impl ElfParser {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, ElfError> {
        let data = std::fs::read(path.as_ref()).map_err(|e| ElfError::ReadError(e.to_string()))?;
        Self::from_bytes(data)
    }

    pub fn from_bytes(data: Vec<u8>) -> Result<Self, ElfError> {
        let data: &'static [u8] = &*Box::leak(data.into_boxed_slice());
        let file = File::parse(data).map_err(|e| ElfError::InvalidFormat(e.to_string()))?;

        let mut parser = ElfParser {
            file,
            rodata_offset: None,
            rodata_size: None,
            data_offset: None,
            data_size: None,
            bss_offset: None,
            bss_size: None,
        };
        parser.parse_sections();
        Ok(parser)
    }

    fn parse_sections(&mut self) {
        for section in self.file.sections() {
            let name = section.name().unwrap_or("");
            let addr = section.address();
            let size = section.size();
            match name {
                ".rodata" => {
                    self.rodata_offset = Some(addr);
                    self.rodata_size = Some(size);
                }
                ".data" => {
                    self.data_offset = Some(addr);
                    self.data_size = Some(size);
                }
                ".bss" => {
                    self.bss_offset = Some(addr);
                    self.bss_size = Some(size);
                }
                _ => {}
            }
        }
    }
}
