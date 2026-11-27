//! ICE text game engine — native CLI and WebAssembly targets.

pub mod demo;
pub mod engine;

pub use demo::demo_world;
pub use engine::{Direction, Game, Item, Player, Response, Room, World};

use wasm_bindgen::prelude::*;

/// JavaScript-facing game session for the Vite / WASM frontend.
#[wasm_bindgen]
pub struct JsGame {
    inner: Game,
}

#[wasm_bindgen]
impl JsGame {
    #[wasm_bindgen(constructor)]
    pub fn new() -> JsGame {
        JsGame {
            inner: Game::new(demo_world()),
        }
    }

    /// Return the opening room description / intro text.
    pub fn start(&self) -> String {
        self.inner.start()
    }

    /// Run a player command and return the response text.
    pub fn command(&mut self, input: &str) -> String {
        let response = self.inner.handle_command(input);
        response.text
    }

    /// Whether the session has ended (e.g. after `quit`).
    pub fn ended(&self) -> bool {
        self.inner.ended
    }
}

impl Default for JsGame {
    fn default() -> Self {
        Self::new()
    }
}
