use std::collections::VecDeque;

use figures::social::{Audience, Cursor, Line, Message};

const KEPT_MESSAGES: usize = 500;

/// The latest messages. Each level reads them at its own pace, so they are not stored.
pub struct Feed {
    era: u64,
    next: u64,
    messages: VecDeque<Message>,
}

impl Feed {
    #[must_use]
    pub const fn new(era: u64) -> Self {
        Self {
            era,
            next: 0,
            messages: VecDeque::new(),
        }
    }

    pub fn publish(&mut self, audience: Audience, line: Line) {
        if self.messages.len() == KEPT_MESSAGES {
            self.messages.pop_front();
        }
        self.messages.push_back(Message { audience, line });
        self.next += 1;
    }

    pub fn tell(&mut self, account: &str, text: impl Into<String>) {
        self.publish(
            Audience::Accounts(vec![account.to_owned()]),
            Line::Notice(text.into()),
        );
    }

    /// A new reader starts at the end, one from an earlier era with the first message of this one.
    #[must_use]
    pub fn since(&self, cursor: Cursor) -> (Cursor, Vec<Message>) {
        let oldest = self.next - self.messages.len() as u64;
        let from = match cursor {
            Cursor { era: 0, .. } => self.next,
            Cursor { era, next } if era == self.era => next.clamp(oldest, self.next),
            Cursor { .. } => oldest,
        };
        let news = self.messages.iter().skip((from - oldest) as usize);
        let cursor = Cursor {
            era: self.era,
            next: self.next,
        };
        (cursor, news.cloned().collect())
    }
}
