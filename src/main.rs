use std::env;

use teloxide::prelude::*;

mod commands;
mod game;
mod player;
mod state;
mod words;

use commands::{Command, handle_command};
use state::Games;
use words::{Words, prepare_words};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();

    let bot = Bot::new(env::var("TELOXIDE_TOKEN").expect("TELOXIDE_TOKEN is not set"));
    let words = prepare_words();
    let games: Games = Default::default();

    let handler = Update::filter_message()
        .filter_command::<Command>()
        .endpoint(
            |bot: Bot, msg: Message, cmd: Command, games: Games, words: Words| async move {
                handle_command(bot, msg, cmd, games, words).await
            },
        );

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![games, words])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}
