use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    sync::{Mutex, PoisonError},
};

use figures::{
    item::GroundItem,
    protocol::{Action, Request, Response, Seat},
};

/// Keeps one connection to the keeper open and replaces it after a failure.
pub struct KeeperClient {
    address: String,
    connection: Mutex<Option<BufReader<TcpStream>>>,
    seat: Seat,
}

impl KeeperClient {
    pub fn connect(address: String, level: &str) -> Result<(Self, Vec<GroundItem>), String> {
        let mut client = Self {
            address,
            connection: Mutex::new(None),
            seat: Seat {
                level: level.to_owned(),
                session: 0,
            },
        };
        let request = Request::LevelStarted {
            level: level.to_owned(),
        };
        match client
            .exchange(&request)
            .map_err(|error| error.to_string())?
        {
            Response::Started { session, ground } => {
                client.seat.session = session;
                Ok((client, ground))
            }
            other => Err(format!("{other:?}")),
        }
    }

    /// An error means that nobody knows whether the keeper has done it.
    pub fn act(&self, action: Action) -> io::Result<Response> {
        self.exchange(&Request::Act {
            seat: self.seat.clone(),
            action,
        })
    }

    pub fn expect_done(&self, action: Action) -> Result<(), String> {
        match self.act(action) {
            Ok(Response::Done) => Ok(()),
            Ok(Response::Refused(refusal)) => Err(refusal.to_string()),
            Ok(other) => Err(format!("{other:?}")),
            Err(error) => Err(error.to_string()),
        }
    }

    fn exchange(&self, request: &Request) -> io::Result<Response> {
        let mut slot = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut connection = match slot.take() {
            Some(connection) => connection,
            None => BufReader::new(TcpStream::connect(&self.address)?),
        };
        let mut line = serde_json::to_vec(request)?;
        line.push(b'\n');
        connection.get_mut().write_all(&line)?;
        let mut reply = String::new();
        connection.read_line(&mut reply)?;
        let response = serde_json::from_str(&reply)?;
        *slot = Some(connection);
        Ok(response)
    }
}
