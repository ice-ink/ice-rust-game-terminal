use super::game::{Game, Response};
use super::world::Direction;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Look,
    Go(Direction),
    Take(String),
    Drop(String),
    Inventory,
    Help,
    Quit,
    Unknown(String),
    Empty,
}

/// Parse a single line of player input into a [`Command`].
pub fn parse(input: &str) -> Command {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Command::Empty;
    }

    let lower = trimmed.to_lowercase();
    let mut parts = lower.split_whitespace();
    let verb = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    let arg = rest.join(" ");

    match verb {
        "look" | "l" | "examine" | "x" if arg.is_empty() => Command::Look,
        "look" | "l" | "examine" | "x" => {
            // Treat "look <thing>" as examining via take-style name resolution later;
            // for basics, redirect to Look of the room. Item examine can be added later.
            Command::Look
        }
        "go" | "walk" | "move" if !arg.is_empty() => {
            if let Some(dir) = Direction::parse(&arg) {
                Command::Go(dir)
            } else {
                Command::Unknown(format!("I don't know the direction '{arg}'."))
            }
        }
        "n" | "north" | "s" | "south" | "e" | "east" | "w" | "west" | "u" | "up" | "d" | "down" => {
            if let Some(dir) = Direction::parse(verb) {
                Command::Go(dir)
            } else {
                Command::Unknown(trimmed.to_string())
            }
        }
        "take" | "get" | "grab" if !arg.is_empty() => Command::Take(arg),
        "take" | "get" | "grab" => Command::Unknown("Take what?".into()),
        "drop" | "put" if !arg.is_empty() => Command::Drop(arg),
        "drop" | "put" => Command::Unknown("Drop what?".into()),
        "inventory" | "i" | "inv" => Command::Inventory,
        "help" | "?" | "commands" => Command::Help,
        "quit" | "exit" | "q" => Command::Quit,
        _ => Command::Unknown(format!(
            "I don't understand '{trimmed}'. Type 'help' for commands."
        )),
    }
}

pub fn execute(game: &mut Game, command: Command) -> Response {
    match command {
        Command::Empty => Response::continue_with("…"),
        Command::Unknown(msg) => Response::continue_with(msg),
        Command::Help => Response::continue_with(HELP_TEXT),
        Command::Quit => {
            game.ended = true;
            Response::end_with("Thanks for playing. Goodbye!")
        }
        Command::Look => Response::continue_with(game.describe_current_room()),
        Command::Go(dir) => go(game, dir),
        Command::Take(name) => take(game, &name),
        Command::Drop(name) => drop_item(game, &name),
        Command::Inventory => inventory(game),
    }
}

const HELP_TEXT: &str = "\
Commands:
  look (l)           — describe the current room
  go <dir> / n,s,e,w — move in a direction
  take <item>        — pick up an item
  drop <item>        — drop an item from inventory
  inventory (i)      — list what you are carrying
  help               — show this help
  quit               — end the game (native only)";

fn go(game: &mut Game, dir: Direction) -> Response {
    let Some(room) = game.world.current_room() else {
        return Response::continue_with("You are nowhere.");
    };

    let Some(next_id) = room.exits.get(&dir).cloned() else {
        return Response::continue_with(format!(
            "You can't go {} from here.",
            dir.as_str()
        ));
    };

    if !game.world.rooms.contains_key(&next_id) {
        return Response::continue_with("That exit leads nowhere.");
    }

    game.world.player.location = next_id;
    Response::continue_with(game.describe_current_room())
}

fn take(game: &mut Game, name: &str) -> Response {
    let location = game.world.player.location.clone();
    let Some(room) = game.world.room(&location) else {
        return Response::continue_with("You are nowhere.");
    };

    let Some(item) = game.world.find_item_in(&room.item_ids, name).cloned() else {
        return Response::continue_with(format!("You don't see '{name}' here."));
    };

    if !item.takeable {
        return Response::continue_with(format!("You can't take the {}.", item.name));
    }

    if let Some(room) = game.world.room_mut(&location) {
        room.item_ids.retain(|id| id != &item.id);
    }
    game.world.player.inventory.push(item.id.clone());
    Response::continue_with(format!("Taken: {}.", item.name))
}

fn drop_item(game: &mut Game, name: &str) -> Response {
    let Some(item) = game
        .world
        .find_item_in(&game.world.player.inventory, name)
        .cloned()
    else {
        return Response::continue_with(format!("You aren't carrying '{name}'."));
    };

    game.world.player.inventory.retain(|id| id != &item.id);
    let location = game.world.player.location.clone();
    if let Some(room) = game.world.room_mut(&location) {
        room.item_ids.push(item.id.clone());
    }
    Response::continue_with(format!("Dropped: {}.", item.name))
}

fn inventory(game: &Game) -> Response {
    if game.world.player.inventory.is_empty() {
        return Response::continue_with("You are carrying nothing.");
    }

    let mut lines = vec!["You are carrying:".to_string()];
    for id in &game.world.player.inventory {
        if let Some(item) = game.world.item(id) {
            lines.push(format!("  - {}", item.name));
        }
    }
    Response::continue_with(lines.join("\n"))
}
