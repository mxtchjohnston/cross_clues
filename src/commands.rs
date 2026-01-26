use crate::state::Player;
use crate::{game::new_game, state::Games};
//use teloxide::{dispatching::dialogue::GetChatId, utils::command};

use teloxide::types::InputFile;
use teloxide::utils::command::BotCommands;
use teloxide::{prelude::*, utils::command};

use crate::words::{self, Words, word_handler};

use crate::player::{join_handler, leave_handler};

#[derive(BotCommands, Clone)]
#[command(description = "Cross Connections commands", rename_rule = "lowercase")]
pub enum Command {
    #[command(description = "start the bot")]
    Start,

    #[command(description = "show help")]
    Help,

    #[command(description = "Join the current game")]
    Join,

    #[command(description = "Leave the current game")]
    Leave,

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
            if msg.chat.is_private() {
                bot.send_message(msg.chat.id, "Hello, add me to a group and use /start to begin a new game. Or wait until it is your turn to receive a clue.").await?;
            } else {
                let mut games = games.lock().await;

                let mut game = new_game(msg.chat.id, &words);
                let sender = Player {
                    id: msg.from().unwrap().id,
                    name: msg.from().unwrap().first_name.clone(),
                };
                game.players.push(sender);
                let board_text = game.render();

                games.insert(msg.chat.id, game);
                log::info!("Created Game: {}", msg.chat.id);
                bot.send_message(msg.chat.id, board_text).await?;
            }
        }
        Command::Help => {
            bot.send_message(msg.chat.id, help_text()).await?;
        }
        Command::Join => {
            join_handler(bot, msg, games).await?;
        }
        Command::Leave => {
            leave_handler(bot, msg, games).await?;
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
                let json = serde_json::to_string_pretty(&game).unwrap();
                bot.send_document(
                    msg.chat.id,
                    InputFile::memory(json.into_bytes()).file_name("game.json"),
                )
                .await?;
            } else {
                bot.send_message(msg.chat.id, "No active game.").await?;
            }
        }
    }

    Ok(())
}

fn help_text() -> &'static str {
    "/static STATIC: Type = init;"
}
