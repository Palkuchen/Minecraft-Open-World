//! Commands for trying out the combat. Only operators may use them, unless the server opens them to everyone.

use std::sync::Arc;

use pumpkin_plugin_api::{
    Context, Server, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    permission::{Permission, PermissionDefault, PermissionLevel},
};

use crate::{Combat, convert::point, enemies::summon, fighters::Armory, settings};

const COMMAND: &str = "probe";
const PERMISSION: &str = "combat-plugin:probe";
/// Set to `true` on servers where every player is an invited guest.
const FOR_EVERYONE: &str = "PROBE_FOR_EVERYONE";
const SPAWN_DISTANCE: f64 = 8.0;
/// Without a name, the command summons the first one.
const NORMAL_ENEMIES: [&str; 3] = ["schlicklaeufer", "tranwerfer", "pollerknecht"];

enum Step {
    /// The first weapon into the hand.
    Arm,
    /// One of every weapon into the first slots.
    ArmFully,
    Summon(&'static str),
    /// With everybody nearby into the room of the test boss.
    EnterRoom,
}

struct ProbeCommand {
    combat: Arc<Combat>,
    step: Step,
}

pub async fn register(context: &Context, combat: &Arc<Combat>) -> Result<(), String> {
    context.register_permission(&Permission {
        node: PERMISSION.into(),
        description: "Try out the combat".into(),
        default: who_may_probe(),
        children: Vec::new(),
    })?;
    let step = |step| ProbeCommand {
        combat: Arc::clone(combat),
        step,
    };
    let enemies = NORMAL_ENEMIES.into_iter().fold(
        CommandNode::literal("gegner").execute(step(Step::Summon(NORMAL_ENEMIES[0]))),
        |node, key| node.then(CommandNode::literal(key).execute(step(Step::Summon(key)))),
    );
    let command = Command::new(&[COMMAND.into()], "Kampf ausprobieren")
        .then(CommandNode::literal("waffe").execute(step(Step::Arm)))
        .then(CommandNode::literal("waffen").execute(step(Step::ArmFully)))
        .then(enemies)
        .then(CommandNode::literal("boss").execute(step(Step::EnterRoom)));
    context.register_command(command, PERMISSION.into()).await;
    Ok(())
}

fn who_may_probe() -> PermissionDefault {
    if settings::is_true(FOR_EVERYONE) {
        PermissionDefault::Allow
    } else {
        PermissionDefault::Op(PermissionLevel::Two)
    }
}

impl CommandHandler for ProbeCommand {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Nur im Spiel möglich."));
        };
        match self.step {
            Step::Arm => {
                let slot = player.get_selected_slot();
                self.combat
                    .fighters
                    .arm(&player, &[(slot, Armory::KEYS[0])])
                    .await;
            }
            Step::ArmFully => {
                self.combat.fighters.arm_fully(&player).await;
            }
            Step::EnterRoom => self
                .combat
                .room
                .enter_with_neighbours(&server, &self.combat, &player)
                .await
                .map_err(failed)?,
            Step::Summon(key) => {
                let ahead = combat_rules::geometry::Direction::from_yaw(player.get_yaw().into());
                let place = point(player.get_position()).moved(ahead, SPAWN_DISTANCE);
                if !summon(&server, self.combat.enemies.library(), key, place).await {
                    return Err(failed("Diesen Gegner gibt es nicht."));
                }
            }
        }
        Ok(1)
    }
}

fn failed(reason: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(reason))
}
