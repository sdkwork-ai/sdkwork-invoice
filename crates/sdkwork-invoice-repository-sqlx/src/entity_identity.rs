//! Snowflake primary-key minting for invoice-owned commerce tables.
//!
//! Entity ids are snowflake numeric strings (SUBJECT_ID_SPEC):
//! `create_owner_invoice` previously derived invoice/title/item ids
//! from the current UNIX second (`invoice-{seconds}`), so two invoices
//! created within the same second collided on their primary keys.
//! Node id from `SDKWORK_INVOICE_SNOWFLAKE_NODE_ID` (0..=1023),
//! distinct per process when replicas share one database.

use std::sync::OnceLock;

use sdkwork_database_id::SnowflakeIdGenerator;

const NODE_ID_ENV: &str = "SDKWORK_INVOICE_SNOWFLAKE_NODE_ID";
const DEFAULT_NODE_ID: u16 = 17;

pub(crate) fn next_snowflake_id() -> String {
    static GENERATOR: OnceLock<SnowflakeIdGenerator> = OnceLock::new();
    let generator = GENERATOR.get_or_init(|| {
        let node_id = std::env::var(NODE_ID_ENV)
            .ok()
            .and_then(|value| value.trim().parse::<u16>().ok())
            .filter(|node_id| *node_id <= 1023)
            .unwrap_or(DEFAULT_NODE_ID);
        SnowflakeIdGenerator::new(node_id)
            .expect("invoice snowflake node id must be valid (0..=1023)")
    });
    loop {
        match generator.generate() {
            Ok(id) if id > 0 => return id.to_string(),
            Ok(_) => continue,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(1)),
        }
    }
}
