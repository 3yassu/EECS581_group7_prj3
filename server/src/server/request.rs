use std::collections::HashMap;
use smol::{io::BufReader, net::TcpStream, prelude::*};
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

	pub fn path(&self) -> &str {
		&self.path
	}

	pub fn query(&self) -> &HashMap<BStr, BStr> {
		&self.query
	}
}
