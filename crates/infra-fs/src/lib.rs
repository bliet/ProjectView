//! Adapters that read project folders with `std::fs`.

mod readme;
mod scanner;

pub use readme::FsReadmeSource;
pub use scanner::FsProjectScanner;
