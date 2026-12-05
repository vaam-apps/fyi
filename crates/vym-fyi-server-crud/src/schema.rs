//! The generated server for `schema.cstack`: the `Link` model's REST routes and the `shorten`
//! procedure. Everything the macro emits lives in `cratestack_schema`.

cratestack::include_server_schema!("schema.cstack", db = Postgres);

pub use cratestack_schema::*;
