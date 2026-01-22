use std::{
    collections::HashMap,
    env,
    sync::{Arc, Mutex},
};

use rand::seq::IndexedRandom;
use teloxide::{prelude::*, repls::CommandReplExt, utils::command::BotCommands};

mod commands;
mod state;
mod words;

use commands::{Command, handle_command};
use state::Games;
use words::prepare_words;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();

    let bot = Bot::new(env::var("TELOXIDE_TOKEN").expect("TELOXIDE_TOKEN is not set"));
    let words = prepare_words();
    let games: Games = Default::default();

    let handler = dptree::entry().branch(
        Update::filter_message()
            .filter_command::<Command>()
            .endpoint(handle_command),
    );

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![games, words])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}
