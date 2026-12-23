use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
};

use handover::{
    protocol::{Request, Response},
    snapshot::Snapshot,
};

pub struct HandoverClient {
    address: String,
}

impl HandoverClient {
    pub const fn new(address: String) -> Self {
        Self { address }
    }

    pub fn level_started(&self, level: &str) -> Result<(), String> {
        self.expect_done(&Request::LevelStarted {
            level: level.to_owned(),
        })
    }

    pub fn claim(&self, figure: &str, level: &str) -> Result<Option<Box<Snapshot>>, String> {
        let response = self.send(&Request::Claim {
            figure: figure.to_owned(),
            level: level.to_owned(),
        })?;
        match response {
            Response::Claimed { snapshot } => Ok(snapshot),
            other => Err(describe(&other)),
        }
    }

    pub fn expect_done(&self, request: &Request) -> Result<(), String> {
        match self.send(request)? {
            Response::Done => Ok(()),
            other => Err(describe(&other)),
        }
    }

    fn send(&self, request: &Request) -> Result<Response, String> {
        self.exchange(request).map_err(|error| error.to_string())
    }

    fn exchange(&self, request: &Request) -> io::Result<Response> {
        let mut connection = TcpStream::connect(&self.address)?;
        let mut line = serde_json::to_vec(request)?;
        line.push(b'\n');
        connection.write_all(&line)?;
        let mut reply = String::new();
        BufReader::new(connection).read_line(&mut reply)?;
        Ok(serde_json::from_str(&reply)?)
    }
}

fn describe(response: &Response) -> String {
    match response {
        Response::Refused(error) => error.to_string(),
        other => format!("{other:?}"),
    }
}
