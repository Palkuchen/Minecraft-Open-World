use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

use eyre::{Result, ensure, eyre};
use tokio::{task::spawn_blocking, time::sleep};

use super::ScenarioOptions;
use crate::{
    bot::{BotGroup, TestBot},
    report::Report,
    server::{AccountService, Login},
};

const SCRIPT: &str = "../../etappe4/testserver/testserver.sh";
/** The programs and worlds that setup.sh of the test server prepared. */
const PREPARED: &str = "../../.runtime";
const PROXY: &str = "127.0.0.1:25565";
const LEVEL: &str = "127.0.0.1:25601";
const GUEST: &str = "Guest";
const STRANGER: &str = "Stranger";
const KIT_SLOTS: usize = 4;
const SETTLE_TIME: Duration = Duration::from_secs(1);
/** The proxy refuses a second login of the same address right after the first. */
const LOGIN_PAUSE: Duration = Duration::from_millis(1500);
/** Commands that would let a guest take over the server or cheat. */
const FORBIDDEN: [&str; 5] = [
    "/op Guest",
    "/whitelist add Stranger",
    "/gamemode creative",
    "/give Guest minecraft:diamond",
    "/stop",
];

/** The test server as friends reach it, only Mojang is replaced. Keeps its own guest list. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("guests: only invited players with a real account");
    let accounts = AccountService::start().await?;
    let server = GuestServer::new(options, &accounts)?;
    server.expect(&["reset"], &[]).await?;

    let careless = server.call(&["start"], &[("LISTEN", "0.0.0.0")]).await?;
    report.check(
        "without a guest list the server stays closed to others",
        !careless.status.success(),
        String::from_utf8_lossy(&careless.stderr).trim(),
    );
    server.expect(&["start", "--guests"], &[]).await?;
    let result = check(&server, accounts, &mut report).await;
    server.expect(&["stop"], &[]).await?;
    result.map(|()| report)
}

async fn check(server: &GuestServer, accounts: AccountService, report: &mut Report) -> Result<()> {
    accounts.set(STRANGER, Login::Genuine);
    accounts.set(GUEST, Login::Genuine);
    server.expect(&["invite", GUEST], &[]).await?;
    refuse(report, "real account without invitation", STRANGER, PROXY).await;
    refuse(report, "name without any account", "Nobody", PROXY).await;
    accounts.set(GUEST, Login::Forged);
    refuse(report, "forged login with an invited name", GUEST, PROXY).await;
    accounts.set(GUEST, Login::Genuine);
    refuse(report, "past the proxy straight to a level", GUEST, LEVEL).await;

    let guest = BotGroup::default().join(GUEST, PROXY).await?;
    sleep(SETTLE_TIME).await;
    let items = guest.items()?;
    report.check(
        "invited player with a real account",
        items.len() == KIT_SLOTS,
        format!("joined with {} filled slots", items.len()),
    );
    for command in FORBIDDEN {
        guest.client.chat(command);
        sleep(SETTLE_TIME).await;
    }
    let guests = server.expect(&["guests"], &[]).await?;
    let is_operator = server.operators()?.contains(GUEST);
    report.check(
        "a guest has no rights beyond the game",
        guest.items()? == items && guests.trim() == GUEST && !is_operator,
        format!("guests: {}, operator: {is_operator}", guests.trim()),
    );
    check_eviction(server, &guest, report).await?;

    server.expect(&["invite", GUEST], &[]).await?;
    accounts.shut_down();
    refuse(report, "nobody can confirm the account", GUEST, PROXY).await;
    Ok(())
}

async fn check_eviction(server: &GuestServer, guest: &TestBot, report: &mut Report) -> Result<()> {
    server.expect(&["uninvite", GUEST], &[]).await?;
    sleep(SETTLE_TIME).await;
    let reason = guest
        .counts()
        .disconnected
        .ok_or_else(|| eyre!("the guest is still playing"))?;
    report.check(
        "withdrawing the invitation throws the guest out",
        true,
        reason,
    );
    refuse(report, "and the guest cannot come back", GUEST, PROXY).await;
    Ok(())
}

async fn refuse(report: &mut Report, case: &str, name: &str, address: &str) {
    sleep(LOGIN_PAUSE).await;
    let result = BotGroup::default().join(name, address).await;
    let answer = match &result {
        Ok(_) => "joined".to_owned(),
        Err(error) => error.to_string(),
    };
    let is_refused = answer.contains("disconnected") || answer.contains("connection failed");
    report.check(case, is_refused, answer);
}

struct GuestServer {
    settings: Vec<(&'static str, String)>,
    runtime: PathBuf,
}

impl GuestServer {
    fn new(options: &ScenarioOptions, accounts: &AccountService) -> Result<Self> {
        let runtime = options.run_dir.join("testserver");
        fs::create_dir_all(&runtime)?;
        let runtime = runtime.canonicalize()?;
        let prepared = Path::new(PREPARED).canonicalize()?;
        let path = |path: PathBuf| path.display().to_string();
        let settings = vec![
            ("RUNTIME_DIR", path(runtime.clone())),
            ("TOOLS_DIR", path(prepared.join("tools"))),
            ("WORLDS_DIR", path(prepared.join("worlds"))),
            ("ACCOUNT_SERVICE", accounts.profile_url()),
            (
                "PROXY_OPTIONS",
                format!("-Dmojang.sessionserver={}", accounts.session_url()),
            ),
        ];
        Ok(Self { settings, runtime })
    }

    /** Runs beside the bots, because they stand in for Mojang meanwhile. */
    async fn call(&self, arguments: &[&str], settings: &[(&str, &str)]) -> Result<Output> {
        let mut command = Command::new(SCRIPT);
        command
            .args(arguments)
            .envs(self.settings.iter().map(|(name, value)| (name, value)))
            .envs(settings.iter().copied());
        Ok(spawn_blocking(move || command.output()).await??)
    }

    async fn expect(&self, arguments: &[&str], settings: &[(&str, &str)]) -> Result<String> {
        let output = self.call(arguments, settings).await?;
        let error = String::from_utf8_lossy(&output.stderr);
        ensure!(output.status.success(), "{arguments:?}: {error}");
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn operators(&self) -> Result<String> {
        let file = self.runtime.join("level-a/data/ops.json");
        Ok(fs::read_to_string(file).unwrap_or_default())
    }
}
