//! Adapters that read project folders with `std::fs`.

mod files;
mod scanner;

pub use files::FsProjectFiles;
pub use scanner::FsProjectScanner;
