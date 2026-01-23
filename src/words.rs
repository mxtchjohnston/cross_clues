use rand::seq::IndexedRandom;
use std::sync::Arc;
use teloxide::prelude::*;

static WORDS: &str = include_str!("../nouns.txt");

pub type Words = Arc<Vec<String>>;

pub fn prepare_words() -> Words {
    log::info!("Preparing words...");
    Arc::new(
        WORDS
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect(),
    )
}

fn random_word(words: &[String]) -> String {
    words
        .choose(&mut rand::rng())
        .expect("word list is empty")
        .clone()
}

pub async fn word_handler(bot: Bot, msg: Message, words: Words) -> ResponseResult<()> {
    let word = random_word(&words);
    bot.send_message(msg.chat.id, word).await?;

    Ok(())
}
