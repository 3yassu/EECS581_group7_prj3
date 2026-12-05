mod server;
use server::init_server;
//use async_runtime::main;
//#[main]
fn main() {
	smol::block_on(async {init_server().await
		.expect("failed to start server")});
}
