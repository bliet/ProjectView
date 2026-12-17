//! Adapters that read project folders with `std::fs`.

mod files;
mod folders;
mod scanner;

pub use files::FsProjectFiles;
pub use folders::FsProjectFolders;
pub use scanner::FsProjectScanner;
