use teloxide::{
    Bot,
    prelude::{Requester, ResponseResult},
    types::{ChatId, Message, UserId},
};

use crate::state::Player;

use crate::state::Games;

pub async fn join_handler(bot: Bot, msg: Message, games: Games) -> ResponseResult<()> {
    let user = match msg.from() {
        Some(u) => u,
        None => return Ok(()),
    };

    let mut games = games.lock().await;
    let game = match games.get_mut(&msg.chat.id) {
        Some(g) => g,
        None => {
            bot.send_message(msg.chat.id, "No active game. Use /start")
                .await?;
            return Ok(());
        }
    };

    if game.players.iter().any(|p| p.id == user.id) {
        bot.send_message(msg.chat.id, "You are already in the game.")
            .await?;
    } else {
        game.players.push(Player {
            id: user.id,
            name: user.first_name.clone(),
        });

        bot.send_message(msg.chat.id, format!("{} joined the game.", user.first_name))
            .await?;
    }
    Ok(())
}

pub async fn leave_handler(bot: Bot, msg: Message, games: Games) -> ResponseResult<()> {
    let user = match msg.from() {
        Some(u) => u,
        None => return Ok(()),
    };

    let mut games = games.lock().await;
    let game = match games.get_mut(&msg.chat.id) {
        Some(g) => g,
        None => {
            bot.send_message(msg.chat.id, "No active game.").await?;
            return Ok(());
        }
    };

    let before = game.players.len();
    game.players.retain(|p| p.id != user.id);

    if game.players.len() == before {
        bot.send_message(msg.chat.id, "You are not in the game.")
            .await?;
    } else {
        bot.send_message(msg.chat.id, format!("{} left the game.", user.first_name))
            .await?;
    }

    if game.players.is_empty() {
        games.remove(&msg.chat.id);
        bot.send_message(msg.chat.id, "gg").await?;
    }
    Ok(())
}

pub async fn send_dm(bot: &Bot, user_id: UserId, text: &str) -> ResponseResult<()> {
    bot.send_message(ChatId(user_id.0 as i64), text).await?;
    Ok(())
}
