//! File:           server/request.rs
//! Description:    Defines Request struct 
//! Programmer:     Eyassu Mongalo, Caleb Neil, Claude Opus 5.5
//! Created:        2026-11-01
//!
//! # Revisions
//! - Eyassu Mongalo  2026-11-02 Use of custom error handling
//! - Eyassu Mongalo  2026-11-07 Better support for TcpStream
//! - Caleb Neil      2026-11-14 Serve the correct pages
//! - Claude Opus 5.5 2026-12-04 Improve parsing
//! - Caleb Neil      2026-12-05 rate limiter middleware
use std::collections::HashMap;
use smol::{io::BufReader, net::TcpStream, prelude::*};
use super::{BStr, method::Method, error::{Error, Result, ErrorKind}};

/// HTTP Request rust implementation
/// [`query_decode`]: Request::query_decode
/// [`from_stream`]: Request::from_stream
/// [`path`]: Request::path
/// [`query`]: Request::query
#[derive(Debug)]
pub struct Request {
	method: Method,
	headers: HashMap<BStr, BStr>,
	path: BStr,
	query: HashMap<BStr, BStr>,
	vers: BStr,
	// message_body: BStr
}

impl Request {
	/// Request::query_decode: generate queries based off string
	///
	/// # Preconditions
	/// A string
	///
	/// # Postconditions
	/// A Query string is built
	///
	/// # Errors
	/// InvalidRequest is returned if a hex or byte value can't be determined.
	/// As well as if a string cannot be build based on the decoded strings
	///
	/// # Panics
	/// Never panics.
	fn query_decode(s: &str) -> Result<BStr> {
		let mut decoded: Vec<u8> = Vec::new();
		let bytes = s.as_bytes();
		let mut i = 0;
		while i < bytes.len() {
			match bytes[i] {
				b'+' => {
					decoded.push(b' ');
					i += 1;
				}
				b'%' => {
					let hex = s.get(i + 1..i + 3)
						.ok_or(Error::new(ErrorKind::InvalidRequest))?;
					let byte = u8::from_str_radix(hex, 16)
						.map_err(|_| Error::new(ErrorKind::InvalidRequest))?;
					decoded.push(byte);
					i += 3;
				}
				other => {
					decoded.push(other);
					i += 1;
				}
			}
		}
		let result = String::from_utf8(decoded)
			.map_err(|_| Error::new(ErrorKind::InvalidRequest))?;
		Ok(result.into_boxed_str())
	}

	fn parse_query(raw: &str) -> Result<HashMap<BStr, BStr>> {
		let mut query: HashMap<BStr, BStr> = HashMap::new();
		for kv in raw.split("&") {
			if kv.is_empty() {
				continue;
			}
			let (key, value) = kv.split_once('=').unwrap_or((kv, ""));
			query.insert(Request::query_decode(key)?, Request::query_decode(value)?);
		}
		Ok(query)
	}

	/// Request::from_stream: generate Request from TcpStream
	///
	/// # Preconditions
	/// Valid TcpStream
	///
	/// # Postconditions
	/// A Request is build
	///
	/// # Errors
	/// InvalidRequest is returned if a line is failed to read or the number of parts is incorrect
	/// Other errors may be returned on method creation, parsing the path or building headers
	///
	/// # Panics
	/// Never panics.
	pub async fn from_stream(stream: &mut TcpStream) -> Result<Self>{
		let mut reader = BufReader::new(stream);

		let mut req_line = String::new();
		if reader.read_line(&mut req_line).await? == 0 {
			return Err(Error::new(ErrorKind::InvalidRequest));
		}

		let parts: Vec<_> = req_line.split_whitespace().collect();
		if parts.len() != 3 {
			return Err(Error::new(ErrorKind::InvalidRequest));
		}

		let method = parts[0].try_into()?;
		let (path_str, query_str) = parts[1].split_once('?').unwrap_or((parts[1], ""));
		let query = Request::parse_query(query_str)?;
		let path = path_str.into();
		let vers = parts[2].into();

		let mut headers = HashMap::new();
		let mut line = String::new();
		loop {
			line.clear();
			if reader.read_line(&mut line).await? == 0 { break; }
			let Some((k, v)) = line.split_once(':') else { break };
			headers.insert(k.trim().into(), v.trim().into());
		}
		Ok(Self {method, path, headers, query, vers})

	}

	/// Request::path: returns reference to path string
	///
	/// # Preconditions
	/// Valid Request
	///
	/// # Postconditions
	/// path's string is returned
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	pub fn path(&self) -> &str {
		&self.path
	}

	/// Request::query: returns reference to query map
	///
	/// # Preconditions
	/// Valid Request
	///
	/// # Postconditions
	/// Query map is returned
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	pub fn query(&self) -> &HashMap<BStr, BStr> {
		&self.query
	}
}
