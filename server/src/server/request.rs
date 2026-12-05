use std::{
	io::{BufRead, BufReader},
	net::TcpStream,
	collections::HashMap,
};
use super::{BStr, method::Method, error::{Error, Result, ErrorKind}};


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

	fn percent_decode(s: &str) -> Result<BStr> {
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
			query.insert(Request::percent_decode(key)?, Request::percent_decode(value)?);
		}
		Ok(query)
	}

	pub fn from_stream(stream: &TcpStream) -> Result<Self>{
		let mut lines = BufReader::new(stream).lines();
		let req_line =  lines.next().ok_or(Error::new(ErrorKind::InvalidRequest))??;
		let parts: Vec<_> = req_line.split_whitespace().collect();

		if parts.len() != 3 {
			return Err(Error::new(ErrorKind::InvalidRequest));
		}

		let method = parts[0].try_into()?;
		let (path_str, query_str) = parts[1].split_once('?').unwrap_or((parts[1], ""));
		let query = Request::parse_query(query_str)?;
		let path = path_str.into();
		// Errorchecking for the version
		let vers = parts[2].into();

		// Since lines is used by_ref, it will still be usable after headers is set, better yet 
		// it SHOULD be placed either ON the message_body's first line or just before it
		let headers = 
			lines.by_ref().map_while(|r| {
				let s = r.ok()?;
				s.split_once(':')
					.map(|(k, v)| (k.trim().into(), v.trim().into()))
			}).collect();
		Ok(Self {method, path, headers, query, vers})

	}

	pub fn path(&self) -> &str {
		&self.path
	}

	pub fn query(&self) -> &HashMap<BStr, BStr> {
		&self.query
	}
}
