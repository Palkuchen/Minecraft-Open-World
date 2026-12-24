//! Serves the keeper over TCP, one thread per connection. A level keeps its connection open.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex, PoisonError},
    thread,
};

use figures::protocol::{Request, Response};

use crate::keeper::Keeper;

const MAX_REQUEST_BYTES: u64 = 64 * 1024 * 1024;

pub fn serve(listener: &TcpListener, keeper: Keeper) -> io::Result<()> {
    let keeper = Arc::new(Mutex::new(keeper));
    for connection in listener.incoming() {
        let connection = connection?;
        let keeper = Arc::clone(&keeper);
        thread::spawn(move || {
            if let Err(error) = answer_all(connection, &keeper) {
                eprintln!("connection ended: {error}");
            }
        });
    }
    Ok(())
}

fn answer_all(mut connection: TcpStream, keeper: &Mutex<Keeper>) -> io::Result<()> {
    connection.set_nodelay(true)?;
    let mut reader = BufReader::new(connection.try_clone()?);
    loop {
        let mut line = String::new();
        (&mut reader).take(MAX_REQUEST_BYTES).read_line(&mut line)?;
        if line.is_empty() {
            return Ok(());
        }
        let response = match serde_json::from_str::<Request>(&line) {
            Ok(request) => keeper
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .handle(&request),
            Err(error) => Response::Failed(format!("invalid request: {error}")),
        };
        if let Response::Refused(_) | Response::Failed(_) = &response {
            eprintln!("{response:?}");
        }
        let mut reply = serde_json::to_vec(&response)?;
        reply.push(b'\n');
        connection.write_all(&reply)?;
    }
}
