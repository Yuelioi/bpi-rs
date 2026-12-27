//! 维护者工具。网络探测和样本落盘仅由命令行显式触发。
use bpi_rs::{Account, BpiClient, BpiError, BpiResult};

#[path = "../../../tests/support/mod.rs"]
mod schema;
pub use schema::{contract, endpoint_contract};

#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod endpoint_tests;

pub mod account;
pub mod audit;
pub mod batch;
pub mod catalog;
pub mod field_audit;
pub mod flow;
pub mod model;
pub mod promote;
pub mod run;
pub mod sanitize;
