//! Serves the page and its data. There is no request that changes anything.

use std::{
    io::Cursor,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex, PoisonError},
};

use serde::Serialize;
use tiny_http::{Header, Method, Request, Response, Server};

use crate::{
    error::{MonitorError, Result},
    history::{History, Point},
    snapshot::Snapshot,
};

const PAGE: &str = include_str!("../page/index.html");
const HTML: &str = "text/html; charset=utf-8";
const JSON: &str = "application/json";
const TEXT: &str = "text/plain; charset=utf-8";
const LOCAL_NAME: &str = "localhost";
const SECURITY_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; \
     script-src 'unsafe-inline'; connect-src 'self'; img-src data:; frame-ancestors 'none'";

pub struct State {
    pub latest: Snapshot,
    pub history: History,
}

#[derive(Serialize)]
struct Answer<'a> {
    now: &'a Snapshot,
    points: Vec<&'a Point>,
}

type Reply = Response<Cursor<Vec<u8>>>;

pub fn listen(address: SocketAddr) -> Result<Server> {
    Server::http(address).map_err(|error| MonitorError::Web(error.to_string()))
}

pub fn serve(server: &Server, state: &Arc<Mutex<State>>) {
    for request in server.incoming_requests() {
        let reply = answer(&request, state);
        if let Err(error) = request.respond(reply) {
            eprintln!("a reader left early: {error}");
        }
    }
}

fn answer(request: &Request, state: &Mutex<State>) -> Reply {
    if !is_local(request) {
        return reply(403, TEXT, "only for this computer");
    }
    if *request.method() != Method::Get {
        return reply(405, TEXT, "this page only reads");
    }
    let (path, query) = request.url().split_once('?').unwrap_or((request.url(), ""));
    match path {
        "/" => reply(200, HTML, PAGE),
        "/api/status" => status(query, state),
        _ => reply(404, TEXT, "unknown page"),
    }
}

/// Another website must not reach the page through a name that points to this computer.
fn is_local(request: &Request) -> bool {
    let host = request
        .headers()
        .iter()
        .find(|header| header.field.equiv("Host"))
        .map(|header| header.value.as_str());
    host.is_some_and(is_local_host)
}

fn is_local_host(host: &str) -> bool {
    if let Ok(address) = host.parse::<SocketAddr>() {
        return address.ip().is_loopback();
    }
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    name == LOCAL_NAME || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

fn status(query: &str, state: &Mutex<State>) -> Reply {
    let value = |name: &str| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    };
    let since = value("since")
        .and_then(|text| text.parse().ok())
        .unwrap_or(0);
    let state = state.lock().unwrap_or_else(PoisonError::into_inner);
    let points = if value("range") == Some("day") {
        state.history.day_since(since).collect()
    } else {
        state.history.hour_since(since).collect()
    };
    let answer = Answer {
        now: &state.latest,
        points,
    };
    match serde_json::to_string(&answer) {
        Ok(text) => reply(200, JSON, &text),
        Err(error) => reply(500, TEXT, &error.to_string()),
    }
}

fn reply(status: u16, content_type: &str, body: &str) -> Reply {
    let mut response = Response::from_string(body).with_status_code(status);
    for (name, value) in [
        ("Content-Type", content_type),
        ("Cache-Control", "no-store"),
        ("Content-Security-Policy", SECURITY_POLICY),
        ("X-Content-Type-Options", "nosniff"),
    ] {
        if let Ok(header) = Header::from_bytes(name, value) {
            response = response.with_header(header);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::is_local_host;

    #[test]
    fn only_names_of_this_computer_are_local() {
        for host in [
            "127.0.0.1:25680",
            "localhost:8080",
            "localhost",
            "[::1]:80",
            "127.0.0.1",
        ] {
            assert!(is_local_host(host), "{host}");
        }
        for host in [
            "evil.example:25680",
            "localhost.evil.example",
            "192.0.2.1:80",
            "",
        ] {
            assert!(!is_local_host(host), "{host}");
        }
    }
}
