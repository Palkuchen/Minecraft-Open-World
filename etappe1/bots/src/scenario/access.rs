use std::{fs, path::Path, time::Duration};

use eyre::{Result, WrapErr, eyre};
use tokio::time::sleep;

use super::ScenarioOptions;
use crate::{
    bot::{BotGroup, TestBot},
    report::Report,
    server::{AccountService, Login, TestServer},
};

const ADDRESS: &str = "127.0.0.1:25728";
const CONFIG: &str = "../../etappe3/config/friends.toml";
const ADDRESS_MARK: &str = "@ADDRESS@";
const PACK_LINE: &str = "initial_enabled_packs = [\"file/flat\"]";
const GUEST: &str = "Guest";
const STRANGER: &str = "Stranger";
const WEAPONS: usize = 3;
const SETTLE_TIME: Duration = Duration::from_secs(1);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
/** Commands that would let a guest take over the server or cheat. */
const FORBIDDEN: [&str; 5] = [
    "/op Guest",
    "/whitelist add Stranger",
    "/gamemode creative",
    "/give Guest minecraft:diamond",
    "/stop",
];

/** The server for friends with its real configuration, only Mojang is replaced. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("access: only invited players with a real account");
    let accounts = AccountService::start().await?;
    let config = config(&accounts)?;
    let mut server = TestServer::start_configured(
        &options.pumpkin,
        &options.run_dir.join("server"),
        ADDRESS,
        &[&options.combat_plugin],
        &config,
    )
    .await?;

    accounts.set(STRANGER, Login::Genuine);
    accounts.set(GUEST, Login::Genuine);
    check_refused(
        &mut report,
        "real account without invitation",
        STRANGER,
        "not_whitelisted",
    )
    .await;
    invite(&mut server, GUEST).await?;
    check_refused(
        &mut report,
        "someone else is invited, still refused",
        STRANGER,
        "not_whitelisted",
    )
    .await;

    accounts.set(GUEST, Login::Forged);
    check_refused(
        &mut report,
        "forged login with an invited name",
        GUEST,
        "unverified_username",
    )
    .await;
    check_refused(
        &mut report,
        "name without any account",
        "Nobody",
        "unverified_username",
    )
    .await;

    accounts.set(GUEST, Login::Genuine);
    let guest = BotGroup::default().join(GUEST, ADDRESS).await?;
    report.check("invited player with a real account", true, "joined");
    check_commands(&mut report, &mut server, &guest).await?;
    check_eviction(&mut report, &mut server, &guest).await?;

    invite(&mut server, GUEST).await?;
    accounts.shut_down();
    check_refused(
        &mut report,
        "nobody can confirm the account",
        GUEST,
        "authservers_down",
    )
    .await;
    server.stop().await?;
    Ok(report)
}

/** The flat world is not needed here, so its pack is left out. */
fn config(accounts: &AccountService) -> Result<String> {
    let template =
        fs::read_to_string(Path::new(CONFIG)).wrap_err("no configuration for friends")?;
    let config = template
        .replace(ADDRESS_MARK, ADDRESS)
        .replace(PACK_LINE, "");
    Ok(config + &accounts.config())
}

async fn invite(server: &mut TestServer, name: &str) -> Result<()> {
    server
        .query(&format!("whitelist add {name}"), ANSWER_TIMEOUT, |line| {
            line.contains("whitelist").then_some(())
        })
        .await
}

async fn check_refused(report: &mut Report, case: &str, name: &str, reason: &str) {
    let result = BotGroup::default().join(name, ADDRESS).await;
    let answer = match result {
        Ok(_) => "joined".to_owned(),
        Err(error) => error.to_string(),
    };
    report.check(case, answer.contains(reason), answer);
}

async fn check_commands(
    report: &mut Report,
    server: &mut TestServer,
    guest: &TestBot,
) -> Result<()> {
    sleep(SETTLE_TIME).await;
    for command in FORBIDDEN {
        guest.client.chat(command);
        sleep(SETTLE_TIME).await;
    }
    let items = guest.items()?.len();
    let mode = server
        .query(
            "data get entity Guest playerGameType",
            ANSWER_TIMEOUT,
            |line| {
                line.rsplit_once("data: ")
                    .map(|(_, mode)| mode.trim().to_owned())
            },
        )
        .await?;
    let operators = fs::read_to_string(server.dir().join("data/ops.json"))?;
    let guests = fs::read_to_string(server.dir().join("data/whitelist.json"))?;
    report.check(
        "a guest has no rights beyond the game",
        items == 0 && mode == "0" && !operators.contains(GUEST) && !guests.contains(STRANGER),
        format!(
            "{items} items, game mode {mode}, operators {}",
            operators.trim()
        ),
    );

    guest.client.chat("/probe waffen");
    guest
        .wait_for("weapons", ANSWER_TIMEOUT, |bot| {
            bot.items().is_ok_and(|items| items.len() == WEAPONS)
        })
        .await?;
    report.check(
        "a guest gets the weapons",
        true,
        format!("{WEAPONS} weapons"),
    );
    Ok(())
}

async fn check_eviction(
    report: &mut Report,
    server: &mut TestServer,
    guest: &TestBot,
) -> Result<()> {
    server.command(&format!("whitelist remove {GUEST}"))?;
    sleep(SETTLE_TIME).await;
    let reason = guest
        .counts()
        .disconnected
        .ok_or_else(|| eyre!("the guest is still playing"))?;
    report.check(
        "withdrawing the invitation throws the guest out",
        reason.contains("not_whitelisted"),
        reason,
    );
    Ok(())
}
