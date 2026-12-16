use std::env;

use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::builder::{CreateEmbed, CreateMessage};
use serenity::prelude::*;
use regex::Regex;

const AON_HEADER : &str = "https://2e.aonprd.com/";
struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.content.contains(AON_HEADER) {
            //extract url from message
            let regex_str = AON_HEADER.to_owned() + r"(.*)\?ID=([0-9]+)$";
            let re = Regex::new(regex_str.as_str()).unwrap();
            let mut results = vec![];
            for (_, [page_type, id]) in re.captures_iter(msg.content.as_str()).map(|c| c.extract())
            {
                if let Ok(_) = id.parse::<u64>()
                {
                    results.push((page_type, id));
                }
            }

            for (page_type, id) in results
            {
                let url = AON_HEADER.to_owned() + page_type + "?" + "ID=" + id;
                let body = reqwest::get(url)
                    .await
                    .unwrap()
                    .text()
                    .await;
                println!("body = {body:?}");
            }


            //get page , look for <div class="siderbarlook hide-on-print">
            // if let Err(why) = msg.channel_id.say(&ctx.http, "Pong!").await {
            //     println!("Error sending message: {why:?}");
            // }
        }
    }
}

#[tokio::main]
async fn main() {
    // Login with a bot token from the environment
    let token = env::var("CLIENT_KEY").expect("Expected a token in the environment");
    // Set gateway intents, which decides what events the bot will be notified about
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    // Create a new instance of the Client, logging in as a bot.
    let mut client =
        Client::builder(&token, intents).event_handler(Handler).await.expect("Err creating client");

    // Start listening for events by starting a single shard
    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
