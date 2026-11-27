use std::collections::HashMap;

use crate::engine::{Direction, Item, Player, Room, World};

/// Build the included demo adventure: a small station with a few rooms and items.
pub fn demo_world() -> World {
    let mut rooms = HashMap::new();
    let mut items = HashMap::new();

    items.insert(
        "lantern".into(),
        Item {
            id: "lantern".into(),
            name: "brass lantern".into(),
            description: "A battered brass lantern, still warm to the touch.".into(),
            takeable: true,
        },
    );
    items.insert(
        "keycard".into(),
        Item {
            id: "keycard".into(),
            name: "keycard".into(),
            description: "A scratched plastic keycard labeled 'MAINT'.".into(),
            takeable: true,
        },
    );
    items.insert(
        "console".into(),
        Item {
            id: "console".into(),
            name: "terminal console".into(),
            description: "A humming wall console. It looks bolted down.".into(),
            takeable: false,
        },
    );

    rooms.insert(
        "airlock".into(),
        Room {
            id: "airlock".into(),
            name: "Airlock".into(),
            description: "A cramped airlock. Frost rims the outer hatch. The inner door stands open to the east."
                .into(),
            exits: HashMap::from([(Direction::East, "corridor".into())]),
            item_ids: vec!["lantern".into()],
        },
    );

    rooms.insert(
        "corridor".into(),
        Room {
            id: "corridor".into(),
            name: "Main Corridor".into(),
            description: "A narrow corridor runs east–west. Emergency strips glow faintly along the floor."
                .into(),
            exits: HashMap::from([
                (Direction::West, "airlock".into()),
                (Direction::East, "ops".into()),
                (Direction::North, "storage".into()),
            ]),
            item_ids: vec![],
        },
    );

    rooms.insert(
        "storage".into(),
        Room {
            id: "storage".into(),
            name: "Storage Locker".into(),
            description: "Shelves of sealed crates. Someone left a drawer ajar.".into(),
            exits: HashMap::from([(Direction::South, "corridor".into())]),
            item_ids: vec!["keycard".into()],
        },
    );

    rooms.insert(
        "ops".into(),
        Room {
            id: "ops".into(),
            name: "Operations Bay".into(),
            description: "Banks of dormant screens. A single terminal console still has power.".into(),
            exits: HashMap::from([(Direction::West, "corridor".into())]),
            item_ids: vec!["console".into()],
        },
    );

    World {
        rooms,
        items,
        player: Player {
            location: "airlock".into(),
            inventory: vec![],
        },
    }
}
