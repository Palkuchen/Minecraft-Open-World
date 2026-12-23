//! Serves the store over TCP, one thread per connection.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::Duration,
};

use crate::{
    protocol::{Request, Response},
    store::Store,
};

const MAX_REQUEST_BYTES: u64 = 4 * 1024 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(5);

pub fn serve(listener: &TcpListener, store: Store) -> io::Result<()> {
    let store = Arc::new(Mutex::new(store));
    for connection in listener.incoming() {
        let connection = connection?;
        let store = Arc::clone(&store);
        thread::spawn(move || {
            if let Err(error) = answer(connection, &store) {
                eprintln!("connection failed: {error}");
            }
        });
    }
    Ok(())
}

fn answer(mut connection: TcpStream, store: &Mutex<Store>) -> io::Result<()> {
    connection.set_read_timeout(Some(READ_TIMEOUT))?;
    connection.set_nodelay(true)?;
    let mut line = String::new();
    BufReader::new(connection.try_clone()?.take(MAX_REQUEST_BYTES)).read_line(&mut line)?;
    if line.is_empty() {
        return Ok(());
    }
    let response = match serde_json::from_str::<Request>(&line) {
        Ok(request) => store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .handle(request),
        Err(error) => Response::Failed(format!("invalid request: {error}")),
    };
    let mut reply = serde_json::to_vec(&response)?;
    reply.push(b'\n');
    connection.write_all(&reply)
}
