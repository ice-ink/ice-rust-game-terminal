use super::commands::{self, Command};
use super::world::{Direction, World};

/// Result of handling a single player command.
#[derive(Debug, Clone)]
pub struct Response {
    pub text: String,
    pub ended: bool,
}

impl Response {
    pub fn continue_with(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ended: false,
        }
    }

    pub fn end_with(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ended: true,
        }
    }
}

/// Mutable game session built on a [`World`].
#[derive(Debug, Clone)]
pub struct Game {
    pub world: World,
    pub ended: bool,
}

impl Game {
    pub fn new(world: World) -> Self {
        Self {
            world,
            ended: false,
        }
    }

    /// Opening text: intro banner plus the starting room description.
    pub fn start(&self) -> String {
        format!(
            "ICE Terminal — a tiny text adventure\n\
             Type 'help' for commands.\n\n\
             {}",
            self.describe_current_room()
        )
    }

    pub fn handle_command(&mut self, input: &str) -> Response {
        if self.ended {
            return Response::end_with("The game has ended. Refresh or restart to play again.");
        }

        let command = commands::parse(input);

        // In the web build, quit ends the session gracefully without exiting the process.
        if matches!(command, Command::Quit) {
            return commands::execute(self, command);
        }

        commands::execute(self, command)
    }

    pub fn describe_current_room(&self) -> String {
        let Some(room) = self.world.current_room() else {
            return "You are nowhere.".into();
        };

        let mut lines = vec![room.name.clone(), room.description.clone()];

        if !room.item_ids.is_empty() {
            lines.push(String::new());
            lines.push("You can see:".into());
            for id in &room.item_ids {
                if let Some(item) = self.world.item(id) {
                    lines.push(format!("  - {} — {}", item.name, item.description));
                }
            }
        }

        let mut exits: Vec<&Direction> = room.exits.keys().collect();
        exits.sort_by_key(|d| d.as_str());
        if exits.is_empty() {
            lines.push(String::new());
            lines.push("There are no obvious exits.".into());
        } else {
            let names: Vec<&str> = exits.iter().map(|d| d.as_str()).collect();
            lines.push(String::new());
            lines.push(format!("Exits: {}.", names.join(", ")));
        }

        lines.join("\n")
    }
}
