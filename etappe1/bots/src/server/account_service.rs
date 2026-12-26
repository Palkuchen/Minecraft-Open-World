use std::{collections::HashMap, net::SocketAddr, sync::Arc};

use eyre::Result;
use parking_lot::Mutex;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::{JoinHandle, spawn_local},
};

const REQUEST_LIMIT: usize = 4096;
const NO_CONTENT: &str = "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n";

/** Whether the owner of the account is the one who is joining right now. */
#[derive(Clone, Copy, PartialEq)]
pub enum Login {
    Genuine,
    Forged,
}

/** Stands in for Mojang: knows some accounts and says whether a login really comes from their owner. */
pub struct AccountService {
    address: SocketAddr,
    logins: Arc<Mutex<HashMap<String, Login>>>,
    task: JoinHandle<()>,
}

impl AccountService {
    pub async fn start() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let logins = Arc::new(Mutex::new(HashMap::new()));
        let known = logins.clone();
        let task = spawn_local(async move {
            while let Ok((stream, _)) = listener.accept().await {
                // A broken request only costs that one login.
                let _ = answer(stream, &known).await;
            }
        });
        Ok(Self {
            address,
            logins,
            task,
        })
    }

    pub fn set(&self, name: &str, login: Login) {
        self.logins.lock().insert(name.to_owned(), login);
    }

    /** The part of the server configuration that replaces Mojang by this service. */
    pub fn config(&self) -> String {
        format!(
            r#"
[networking.java.authentication]
url = "http://{address}/join/{{username}}"
profile_by_name_url = "http://{address}/profile/{{username}}"
"#,
            address = self.address
        )
    }

    /** Where Velocity asks about a login. */
    pub fn session_url(&self) -> String {
        format!("http://{}/session", self.address)
    }

    /** Where an invitation asks for the number of an account. */
    pub fn profile_url(&self) -> String {
        format!("http://{}/profile", self.address)
    }

    pub fn shut_down(self) {
        self.task.abort();
    }
}

async fn answer(mut stream: TcpStream, logins: &Mutex<HashMap<String, Login>>) -> Result<()> {
    let mut request = vec![0; REQUEST_LIMIT];
    let length = stream.read(&mut request).await?;
    let request = String::from_utf8_lossy(&request[..length]);
    let path = request.split(' ').nth(1).unwrap_or_default();
    let (question, name) = question_in(path);
    let login = logins.lock().get(name).copied();
    let is_known = match question {
        "profile" => login.is_some(),
        "join" | "session" => login == Some(Login::Genuine),
        _ => false,
    };
    let response = if is_known {
        profile(name)
    } else {
        NO_CONTENT.to_owned()
    };
    stream.write_all(response.as_bytes()).await?;
    Ok(())
}

/** Pumpkin asks for `/join/NAME`, Velocity for `/session?username=NAME&serverId=...`. */
fn question_in(path: &str) -> (&str, &str) {
    let path = path.trim_start_matches('/');
    match path.split_once("?username=") {
        Some((question, rest)) => (question, rest.split('&').next().unwrap_or_default()),
        None => path.split_once('/').unwrap_or((path, "")),
    }
}

fn profile(name: &str) -> String {
    let body = format!(
        r#"{{"id":"{}","name":"{name}","properties":[]}}"#,
        account_id(name)
    );
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/** Any fixed number per name will do, as long as it differs from the one of an offline player. */
fn account_id(name: &str) -> String {
    let bytes = name.bytes().chain(std::iter::repeat(0)).take(16);
    bytes.map(|byte| format!("{byte:02x}")).collect()
}
