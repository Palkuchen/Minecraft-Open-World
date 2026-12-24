//! Two players on different levels talk and stay together.

use std::time::Duration;

use eyre::Result;
use tokio::time::sleep;

use crate::{
    bot::Bot,
    report::Report,
    stack::Stack,
    world::{PROXY_ADDRESS, Side},
};

const SETTLE: Duration = Duration::from_secs(1);
const TIMEOUT: Duration = Duration::from_secs(3);

pub async fn run(stack: &Stack, report: &mut Report) -> Result<()> {
    let anna = Bot::joined("Anna", PROXY_ADDRESS).await?;
    let ben = Bot::joined("Ben", PROXY_ADDRESS).await?;
    let carl = Bot::joined("Carl", PROXY_ADDRESS).await?;
    sleep(SETTLE).await;
    ben.switch_from(Side::A).await?;
    sleep(SETTLE).await;

    says(report, &anna, "Hallo Ebene B", &ben, "<Anna> Hallo Ebene B").await?;
    says(report, &ben, "Hallo Ebene A", &anna, "<Ben> Hallo Ebene A").await?;

    anna.client()?.chat("/gruppe einladen Ben");
    hears(
        report,
        "an invitation reaches the other level",
        &ben,
        "/gruppe annehmen",
    )
    .await;
    ben.client()?.chat("/gruppe annehmen");
    sleep(SETTLE).await;
    says(
        report,
        &ben,
        "/g Treffen am Tor",
        &anna,
        "[Gruppe] <Ben> Treffen am Tor",
    )
    .await?;

    ben.switch_from(Side::B).await?;
    anna.switch_from(Side::A).await?;
    sleep(SETTLE).await;
    says(
        report,
        &anna,
        "/g Bin drüben",
        &ben,
        "[Gruppe] <Anna> Bin drüben",
    )
    .await?;

    stack.service("kill", "keeper")?;
    stack.service("start", "keeper")?;
    sleep(SETTLE * 2).await;
    says(report, &ben, "/g Noch da", &anna, "[Gruppe] <Ben> Noch da").await?;

    let has_leaked = carl
        .diary()
        .chat
        .iter()
        .any(|line| line.contains("[Gruppe]"));
    report.check("group chat stays in the group", !has_leaked, "third player");
    Ok(())
}

async fn says(
    report: &mut Report,
    speaker: &Bot,
    text: &str,
    listener: &Bot,
    expected: &str,
) -> Result<()> {
    speaker.client()?.chat(text);
    hears(
        report,
        &format!("{} hears {text:?}", listener.name),
        listener,
        expected,
    )
    .await;
    Ok(())
}

async fn hears(report: &mut Report, what: &str, listener: &Bot, expected: &str) {
    let heard = listener
        .wait_for(what, TIMEOUT, |bot| {
            bot.diary().chat.iter().any(|line| line.contains(expected))
        })
        .await;
    let last = listener.diary().chat.last().cloned().unwrap_or_default();
    report.check(what, heard.is_ok(), last);
}
