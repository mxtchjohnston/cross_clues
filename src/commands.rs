use crate::state::Games;
//use teloxide::{dispatching::dialogue::GetChatId, utils::command};

use teloxide::prelude::*;
use teloxide::utils::command::BotCommands;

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
            bot.send_message(msg.chat.id, "Welcome to Cross Connections")
                .await?;
        }
        Command::Help => {
            bot.send_message(msg.chat.id, help_text()).await?;
        }
        Command::Board => {
            bot.send_message(msg.chat.id, "Board here").await?;
        }
        Command::New => {
            bot.send_message(msg.chat.id, "Starting a new game...")
                .await?;
        }
        Command::Word => {
            word_handler(bot, msg, words).await?;
        }
    }

    Ok(())
}

fn help_text() -> &'static str {
    "/static STATIC: Type = init;"
}
