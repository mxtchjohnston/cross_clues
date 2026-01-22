from telegram import Update
from telegram.ext import (
    ApplicationBuilder,
    MessageHandler,
    ContextTypes,
    CommandHandler,
    filters,
)
from dotenv import load_dotenv
import os
import random
from pathlib import Path


def load_words(path: str) -> list[str]:
    return [
        line.strip()
        for line in Path(path).read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]


WORDS = load_words("nouns.txt")


def random_word() -> str:
    return random.choice(WORDS)


load_dotenv()
BOT_TOKEN = os.environ["BOT_TOKEN"]


async def echo(update: Update, context: ContextTypes.DEFAULT_TYPE):
    if update.message and update.message.text:
        await update.message.reply_text(update.message.text)


async def reply_with_random_word(
    update: Update,
    context: ContextTypes.DEFAULT_TYPE,
):
    word = random_word()
    await update.message.reply_text(word)


app = ApplicationBuilder().token(BOT_TOKEN).build()
app.add_handler(CommandHandler("word", reply_with_random_word))

app.run_polling()
