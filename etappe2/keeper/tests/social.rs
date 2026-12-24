mod common;

use common::{Level, World, entry, travels};
use figures::{
    checkpoint::Fate,
    death::DeathRules,
    protocol::{Action, Response},
    social::{Channel, Cursor, GroupAction, Line},
};

fn lines(world: &mut World, level: &Level, cursor: &mut Cursor, account: &str) -> Vec<Line> {
    let listen = Action::Listen { cursor: *cursor };
    let Response::News {
        cursor: next,
        messages,
    } = world.act(level, listen)
    else {
        panic!("no news");
    };
    *cursor = next;
    messages
        .into_iter()
        .filter(|message| message.audience.includes(account))
        .map(|message| message.line)
        .collect()
}

fn group(world: &mut World, level: &Level, account: &str, action: GroupAction) {
    let account = account.to_owned();
    let done = world.act(level, Action::Group { account, action });
    assert_eq!(done, Response::Done);
}

fn say(world: &mut World, level: &Level, account: &str, channel: Channel, text: &str) {
    let say = Action::Say {
        account: account.to_owned(),
        channel,
        text: text.to_owned(),
    };
    assert_eq!(world.act(level, say), Response::Done);
}

fn chat(channel: Channel, author: &str, text: &str) -> Line {
    Line::Chat {
        channel,
        author: author.to_owned(),
        text: text.to_owned(),
    }
}

#[test]
fn group_chat_reaches_members_on_other_levels_only() {
    let mut world = World::new(DeathRules::default());
    let (mut a, b) = (world.start("a"), world.start("b"));
    let kim = world.newcomer(&mut a, "kim", &[]);
    let mut on_a = Cursor::default();
    let mut on_b = Cursor::default();
    lines(&mut world, &b, &mut on_b, "kim");
    let lou = world.newcomer_beside(&mut a, "lou", entry(kim, &[], Fate::Stays));
    let name = "LOU".to_owned();
    group(&mut world, &a, "kim", GroupAction::Invite { name });
    group(&mut world, &a, "lou", GroupAction::Accept);
    let entries = vec![entry(kim, &[], travels("b")), entry(lou, &[], Fate::Stays)];
    assert_eq!(world.save(&mut a, entries, vec![]), Response::Done);
    world.enter(&b, "kim");
    lines(&mut world, &b, &mut on_b, "kim");
    lines(&mut world, &a, &mut on_a, "lou");

    say(&mut world, &b, "kim", Channel::Group, "hallo\n");
    let expected = vec![chat(Channel::Group, "KIM", "hallo")];
    assert_eq!(lines(&mut world, &a, &mut on_a, "lou"), expected);
    assert_eq!(lines(&mut world, &b, &mut on_b, "stranger"), vec![]);

    group(&mut world, &a, "lou", GroupAction::Show);
    let shown = lines(&mut world, &a, &mut on_a, "lou");
    assert_eq!(
        shown,
        vec![Line::Notice("Gruppe: KIM (b), LOU (a)".to_owned())]
    );

    group(&mut world, &a, "lou", GroupAction::Leave);
    group(&mut world, &b, "kim", GroupAction::Show);
    let shown = lines(&mut world, &b, &mut on_b, "kim").pop();
    let alone = "Du bist in keiner Gruppe. Einladen: /gruppe einladen NAME";
    assert_eq!(shown, Some(Line::Notice(alone.to_owned())));
}

#[test]
fn a_restarted_level_does_not_repeat_old_messages_but_a_restarted_keeper_loses_none() {
    let mut world = World::new(DeathRules::default());
    let mut a = world.start("a");
    world.newcomer(&mut a, "kim", &[]);
    let mut cursor = Cursor::default();
    lines(&mut world, &a, &mut cursor, "kim");
    say(&mut world, &a, "kim", Channel::Everyone, "eins");
    assert_eq!(lines(&mut world, &a, &mut Cursor::default(), "kim"), vec![]);
    let one = vec![chat(Channel::Everyone, "KIM", "eins")];
    assert_eq!(lines(&mut world, &a, &mut cursor, "kim"), one);
    world.reopen();
    say(&mut world, &a, "kim", Channel::Everyone, "zwei");
    let two = vec![chat(Channel::Everyone, "KIM", "zwei")];
    assert_eq!(lines(&mut world, &a, &mut cursor, "kim"), two);
}
