//! Shows messages from all levels to the players on this one.

use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicU64, Ordering},
};

use figures::{
    protocol::{Action, Response},
    social::{Audience, Channel, Cursor, Line, Message},
};
use pumpkin_plugin_api::{Server, TextComponent, common::NamedColor};

use crate::{Hub, saving::online_player};

const LISTEN_TICKS: u64 = 2;
const RETRY_TICKS: u64 = 20;

#[derive(Default)]
pub struct Listener {
    cursor: Mutex<Cursor>,
    next: AtomicU64,
}

pub fn listen(hub: &Hub, server: &Server) {
    let now = hub.clock.now();
    let listener = &hub.listener;
    if now < listener.next.load(Ordering::Relaxed) {
        return;
    }
    let mut cursor = listener
        .cursor
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let pause = match hub.keeper.act(Action::Listen { cursor: *cursor }) {
        Ok(Response::News {
            cursor: next,
            messages,
        }) => {
            *cursor = next;
            for message in &messages {
                deliver(hub, server, message);
            }
            LISTEN_TICKS
        }
        _ => RETRY_TICKS,
    };
    listener.next.store(now + pause, Ordering::Relaxed);
}

fn deliver(hub: &Hub, server: &Server, message: &Message) {
    for account in accounts_here(hub) {
        if message.audience.includes(&account)
            && let Some(player) = online_player(server, &account)
        {
            player.send_system_message(render(&message.line, &message.audience), false);
        }
    }
}

fn accounts_here(hub: &Hub) -> Vec<String> {
    let presence = hub.roster.lock();
    let residents = presence.residents.keys();
    residents.chain(&presence.fallen).cloned().collect()
}

fn render(line: &Line, audience: &Audience) -> TextComponent {
    match line {
        Line::Chat {
            channel: Channel::Everyone,
            author,
            text,
        } => TextComponent::text(&format!("<{author}> {text}")),
        Line::Chat {
            channel: Channel::Group,
            author,
            text,
        } => colored(&format!("[Gruppe] <{author}> {text}"), NamedColor::Aqua),
        Line::Notice(text) if *audience == Audience::Everyone => colored(text, NamedColor::DarkRed),
        Line::Notice(text) => colored(text, NamedColor::Yellow),
    }
}

fn colored(text: &str, color: NamedColor) -> TextComponent {
    TextComponent::text(text).color_named(color)
}
