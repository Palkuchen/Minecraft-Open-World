use std::sync::Arc;

use figures::{
    protocol::Action,
    social::{Channel, GroupAction},
};
use pumpkin_plugin_api::{
    Context, Result, Server, TextComponent,
    command::{
        Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs,
        StringType,
    },
    commands::CommandHandler,
    permission::{Permission, PermissionDefault},
};

use crate::{Hub, handlers::account_of};

const PERMISSION: &str = "level-plugin:group";
const NAME: &str = "name";
const TEXT: &str = "text";
const ONLY_PLAYERS: &str = "Das können nur Spieler.";
const NOT_ANSWERING: &str = "Gruppen antworten gerade nicht. Versuche es gleich noch einmal.";

enum Order {
    Invite,
    Group(GroupAction),
    Say,
}

struct GroupCommand {
    hub: Arc<Hub>,
    order: Order,
}

pub async fn register(context: &Context, hub: &Arc<Hub>) -> Result<()> {
    context.register_permission(&Permission {
        node: PERMISSION.into(),
        description: "Use groups".into(),
        default: PermissionDefault::Allow,
        children: Vec::new(),
    })?;
    let handler = |order| GroupCommand {
        hub: Arc::clone(hub),
        order,
    };
    let name = CommandNode::argument(NAME, &ArgumentType::String(StringType::SingleWord))
        .execute(handler(Order::Invite));
    let mut group = Command::new(&["gruppe".into()], "Mit anderen eine Gruppe bilden")
        .then(CommandNode::literal("einladen").then(name));
    for (word, action) in [
        ("annehmen", GroupAction::Accept),
        ("verlassen", GroupAction::Leave),
        ("zeigen", GroupAction::Show),
    ] {
        group = group.then(CommandNode::literal(word).execute(handler(Order::Group(action))));
    }
    context.register_command(group, PERMISSION.into()).await;

    let say = Command::new(&["g".into()], "Der eigenen Gruppe schreiben").then(
        CommandNode::argument(TEXT, &ArgumentType::String(StringType::Greedy))
            .execute(handler(Order::Say)),
    );
    context.register_command(say, PERMISSION.into()).await;
    Ok(())
}

impl CommandHandler for GroupCommand {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> std::result::Result<i32, CommandError> {
        let player = sender.as_player().ok_or_else(|| failed(ONLY_PLAYERS))?;
        let account = account_of(&player);
        let action = match &self.order {
            Order::Invite => Action::Group {
                account,
                action: GroupAction::Invite {
                    name: text(&args, NAME),
                },
            },
            Order::Group(action) => Action::Group {
                account,
                action: action.clone(),
            },
            Order::Say => Action::Say {
                account,
                channel: Channel::Group,
                text: text(&args, TEXT),
            },
        };
        self.hub.keeper.expect_done(action).map_err(|error| {
            tracing::warn!("group command failed: {error}");
            failed(NOT_ANSWERING)
        })?;
        Ok(1)
    }
}

fn text(args: &ConsumedArgs, key: &str) -> String {
    match args.get_value(key) {
        Arg::Simple(text) | Arg::Msg(text) => text,
        _ => String::new(),
    }
}

fn failed(reason: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(reason))
}
