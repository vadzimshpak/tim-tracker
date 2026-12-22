#![forbid(unsafe_code)]

mod app;
mod core;
mod model;
mod state;
mod storage;
mod view;
mod viewmodel;

pub use app::run;
