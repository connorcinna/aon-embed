use std::env;
extern crate dotenv;
use dotenv::dotenv;

use domparser;

use serenity::all::ModelError::EmbedTooLarge;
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
                    .await
                    .unwrap();
                let root = domparser::parse(body);
                let nodes = root.get_elements_by_class_name(String::from("siderbarlook hide-on-print"));
                let mut fields = vec![];
                for n in nodes
                {
                    let parent = n.parent_element().unwrap();
                    for child in parent.children()
                    {
                        let class_name = child.class_name();
                        match class_name.as_str()
                        {
                            "title" =>
                            {
                                let txt = child.text();
                                fields.push(("title", txt.to_owned(), true));
                                println!("title: {txt}");
                            },
                            "trait" => 
                            {
                                let txt = child.text();
                                fields.push(("trait", txt.to_owned(), true));
                                println!("trait: {txt}");
                            },
                            _ =>
                            {
                                let txt = child.text();
                                println!("unknown type: {class_name}: {txt}");
                            },
                        }
                    }
                }
                drop(root);
                drop(nodes);
                let embed = CreateEmbed::new()
                    .fields(fields.clone());
                let builder = CreateMessage::new()
                    .embed(embed);
                let msg = msg.channel_id
                    .send_message(&ctx.http, builder)
                    .await;
                if let Err(why) = msg {
                    println!("Error sending message: {why:?}");
                }
            }
        }
    }
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    // Login with a bot token from the environment
    let token = env::var("PRIVATE_TOKEN").expect("Expected a token in the environment");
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
