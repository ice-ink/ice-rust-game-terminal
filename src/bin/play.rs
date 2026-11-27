use std::io::{self, BufRead, Write};

use ice_rust_game_terminal::{demo_world, Game};

fn main() -> io::Result<()> {
    let mut game = Game::new(demo_world());
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    writeln!(stdout, "{}", game.start())?;
    write!(stdout, "\n> ")?;
    stdout.flush()?;

    for line in stdin.lock().lines() {
        let line = line?;
        let response = game.handle_command(&line);
        writeln!(stdout)?;
        writeln!(stdout, "{}", response.text)?;
        stdout.flush()?;

        if response.ended {
            break;
        }

        write!(stdout, "\n> ")?;
        stdout.flush()?;
    }

    Ok(())
}
