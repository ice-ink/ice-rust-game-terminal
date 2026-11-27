import "./style.css";
import init, { JsGame } from "./pkg/ice_game.js";

const terminal = document.querySelector<HTMLElement>("#terminal");
const form = document.querySelector<HTMLFormElement>("#prompt-form");
const input = document.querySelector<HTMLInputElement>("#command-input");

if (!terminal || !form || !input) {
  throw new Error("Missing required DOM nodes");
}

function appendBlock(text: string, kind: "out" | "in" = "out"): void {
  const block = document.createElement("div");
  block.className = kind === "in" ? "line input-line" : "line";
  block.textContent = kind === "in" ? `> ${text}` : text;
  terminal!.appendChild(block);
  terminal!.scrollTop = terminal!.scrollHeight;
}

async function boot(): Promise<void> {
  appendBlock("Loading engine…");
  await init();

  const game = new JsGame();
  terminal!.replaceChildren();
  appendBlock(game.start());

  form!.addEventListener("submit", (event) => {
    event.preventDefault();
    const value = input!.value.trim();
    if (!value) {
      return;
    }

    appendBlock(value, "in");
    input!.value = "";

    if (game.ended()) {
      appendBlock("The game has ended. Refresh the page to play again.");
      return;
    }

    const response = game.command(value);
    appendBlock(response);

    if (game.ended()) {
      input!.disabled = true;
      input!.placeholder = "game over — refresh to restart";
    }

    input!.focus();
  });

  input!.focus();
}

boot().catch((err: unknown) => {
  const message = err instanceof Error ? err.message : String(err);
  appendBlock(`Failed to start: ${message}`);
});
