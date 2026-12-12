//! Lets an outside program play the game one frame at a time and film it.
//!
//! Only built with the `playback` feature, which also gives the game its own
//! save folder (see `game::SAVE_FOLDER`). `KESTRUM_PLAYBACK=host:port` names the
//! program to connect to. It sends one command per line:
//!
//! - `step <count>` draws that many frames and answers `ok`
//! - `film <count>` draws them and answers each with its pixels: RGBA rows,
//!   bottom row first, at the window's size
//! - `state` answers one line of JSON: the season, what is open, and where the
//!   places and armies on the map are in window pixels
//! - `quit` closes the game
//!
//! Mouse and keys arrive as ordinary window messages sent by that program.

use crate::game::Game;
use macroquad::prelude::*;
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
};

const FRAME_SECONDS: f32 = 1.0 / 30.0;

pub fn address() -> Option<String> {
    macroquad_toolkit::capture::env_string("KESTRUM_PLAYBACK")
}

pub async fn run(game: &mut Game, address: &str) -> std::io::Result<()> {
    let mut reply = TcpStream::connect(address)?;
    reply.set_nodelay(true)?;
    let mut commands = BufReader::new(reply.try_clone()?).lines();
    while let Some(line) = commands.next().transpose()? {
        let mut words = line.split_whitespace();
        let command = words.next().unwrap_or_default();
        let count = words.next().and_then(|word| word.parse().ok()).unwrap_or(1);
        match command {
            "step" => {
                for _ in 0..count {
                    draw(game, None).await?;
                }
                reply.write_all(b"ok\n")?;
            }
            "film" => {
                for _ in 0..count {
                    draw(game, Some(&mut reply)).await?;
                }
            }
            "state" => writeln!(reply, "{}", game.playback_state())?,
            "quit" => break,
            _ => {
                return Err(std::io::Error::other(format!(
                    "unknown playback command: {line}"
                )))
            }
        }
        if !game.running {
            break;
        }
    }
    Ok(())
}

async fn draw(game: &mut Game, film: Option<&mut TcpStream>) -> std::io::Result<()> {
    if macroquad_toolkit::menu::begin_frame() {
        game.frame(FRAME_SECONDS);
        macroquad_toolkit::menu::end_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
    if let Some(film) = film {
        // Read before presenting; the swapped buffer is empty.
        film.write_all(&get_screen_data().bytes)?;
    }
    next_frame().await;
    Ok(())
}
