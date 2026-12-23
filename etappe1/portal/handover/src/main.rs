use std::{env, error::Error, net::TcpListener};

use handover::{server::serve, store::Store};

const DEFAULT_ADDRESS: &str = "127.0.0.1:25610";
const DEFAULT_DIRECTORY: &str = "figures";

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let address = arguments.next().unwrap_or(DEFAULT_ADDRESS.to_owned());
    let directory = arguments.next().unwrap_or(DEFAULT_DIRECTORY.to_owned());
    let store = Store::open(directory)?;
    let listener = TcpListener::bind(&address)?;
    println!("handover service listens on {address}");
    serve(&listener, store)?;
    Ok(())
}
