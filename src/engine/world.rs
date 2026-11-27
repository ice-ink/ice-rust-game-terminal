use std::collections::HashMap;

/// A direction the player can travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl Direction {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "n" | "north" => Some(Self::North),
            "s" | "south" => Some(Self::South),
            "e" | "east" => Some(Self::East),
            "w" | "west" => Some(Self::West),
            "u" | "up" => Some(Self::Up),
            "d" | "down" => Some(Self::Down),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// An interactive object that can sit in a room or the player's inventory.
#[derive(Debug, Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    pub takeable: bool,
}

/// A location in the world with exits and contained items.
#[derive(Debug, Clone)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<Direction, String>,
    pub item_ids: Vec<String>,
}

/// The player avatar: current room and carried items.
#[derive(Debug, Clone)]
pub struct Player {
    pub location: String,
    pub inventory: Vec<String>,
}

/// Full game world: rooms, items, and the player.
#[derive(Debug, Clone)]
pub struct World {
    pub rooms: HashMap<String, Room>,
    pub items: HashMap<String, Item>,
    pub player: Player,
}

impl World {
    pub fn room(&self, id: &str) -> Option<&Room> {
        self.rooms.get(id)
    }

    pub fn room_mut(&mut self, id: &str) -> Option<&mut Room> {
        self.rooms.get_mut(id)
    }

    pub fn current_room(&self) -> Option<&Room> {
        self.room(&self.player.location)
    }

    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }

    /// Resolve an item by name or id among a candidate id list (case-insensitive name match).
    pub fn find_item_in<'a>(&'a self, ids: &'a [String], query: &str) -> Option<&'a Item> {
        let q = query.to_lowercase();
        ids.iter().find_map(|id| {
            let item = self.items.get(id)?;
            if item.id.eq_ignore_ascii_case(&q) || item.name.to_lowercase() == q {
                Some(item)
            } else if item.name.to_lowercase().contains(&q) {
                Some(item)
            } else {
                None
            }
        })
    }
}
