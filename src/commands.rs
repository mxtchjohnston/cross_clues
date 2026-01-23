use crate::{game::new_game, state::Games};
//use teloxide::{dispatching::dialogue::GetChatId, utils::command};

use teloxide::utils::command::BotCommands;
use teloxide::{prelude::*, utils::command};

use crate::words::{self, Words, word_handler};

#[derive(BotCommands, Clone)]
#[command(description = "Cross Connections commands", rename_rule = "lowercase")]
pub enum Command {
    #[command(description = "start the bot")]
    Start,

    #[command(description = "show help")]
    Help,

    #[command(description = "show the current Game State")]
    Board,

    #[command(description = "start a new game")]
    New,

    #[command(description = "Get a random word")]
    Word,

    #[command(description = "Get debug info")]
    Debug,
}

pub async fn handle_command(
    bot: Bot,
    msg: Message,
    cmd: Command,
    games: Games,
    words: Words,
) -> ResponseResult<()> {
    match cmd {
        Command::Start => {
            let mut games = games.lock().await;

            let game = new_game(msg.chat.id, &words);
            let board_text = game.render();

            games.insert(msg.chat.id, game);
            log::info!("Created Game: {}", msg.chat.id);
            bot.send_message(msg.chat.id, board_text).await?;
        }
        Command::Help => {
            bot.send_message(msg.chat.id, help_text()).await?;
        }
        Command::Board => {
            let games = games.lock().await;
            if let Some(game) = games.get(&msg.chat.id) {
                bot.send_message(msg.chat.id, game.render()).await?;
            } else {
                bot.send_message(msg.chat.id, "No active game here").await?;
            }
        }
        Command::New => {
            bot.send_message(msg.chat.id, "Starting a new game...")
                .await?;
        }
        Command::Word => {
            word_handler(bot, msg, words).await?;
        }
        Command::Debug => {
            let games = games.lock().await;
            if let Some(game) = games.get(&msg.chat.id) {
                bot.send_message(msg.chat.id, format!("{:?}", game)).await?;
            }
        }
    }

    Ok(())
}

fn help_text() -> &'static str {
    "/static STATIC: Type = init;"
}
