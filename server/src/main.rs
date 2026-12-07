//! File:           main.rs
//! Description:    required file in cargo library
//! Programmer:     Eyassu Mongalo, Caleb Neil
//! Created:        2026-10-29
//!
//! # Revisions
//! - Eyassu Mongalo 2026-11-01 Initialize server
//! - Sean Crosby    2026-11-07 Initial code for webscraper
//! - Sean Crosby    2026-11-08 Relocate webscraper code
//! - Caleb Neil     2026-11-13 Support for non-linux systems
//! - Eyassu Mongalo 2026-11-22 Use of asynchornous operations on server initialization
//! - Sean Crosby    2026-11-08 Remove lingering webscraper code

mod server;
use server::init_server;

/// main: The first running function, calls init_server
///
/// # Preconditions
/// Nothing
///
/// # Postconditions
/// The server is initialized
///
/// # Errors
/// Doesn't return error, only panics
///
/// # Panics
/// If init_server fails then panic with "failed to start server"
fn main() {
	smol::block_on(async {init_server().await
		.expect("failed to start server")});
}
