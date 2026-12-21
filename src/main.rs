use std::env;
extern crate dotenv;
use dotenv::dotenv;

use domparser;

use serenity::all::Color;
use serenity::async_trait;
use serenity::model::channel::{Message, Embed};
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
                let embed = build_embed_from_dom(body);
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

fn walk_tree<'a>(dom: &domparser::DomNode, fields: & mut Vec<(&'static str, String, bool)>)
{
    for child in dom.child_nodes()
    {
        match child.node_type()
        {
            1 =>  // Element
            {
                let class_name = child.class_name();
                match class_name.as_str()
                {
                    "title" =>
                    {
                        println!("title");
                    }
                    "trait" =>
                    {
                        println!("trait");
                    }
                    _ => 
                    {
                        //try matching a tag
                        if let Some(tag_name) = child.tag_name()
                        {
                            match tag_name.as_str()
                            {
                                "HR" => 
                                {
                                    println!("HR");
                                }
                                "BR" =>
                                {
                                    println!("BR");
                                }
                                "IMG" =>
                                {
                                    //ignore
                                }
                                _ =>
                                {
                                    println!("unmatched tag_name: {tag_name}");
                                }
                            }
                        }
                    }
                }
            }
            2 =>  // Attribute
            {
                let v = child.node_value().unwrap();
                println!("NodeType Attribute: {v}");
            }
            3 =>  // Text
            {
                let v = child.node_value().unwrap();
                println!("NodeType Text: {v}");
            }
            _ =>  // see [https://developer.mozilla.org/en-US/docs/Web/API/Node/nodeType] for the rest
            {
                println!("unmatched node type");
                let v = child.node_value().unwrap();
                println!("NodeType Text: {v}");
            }
        }
        walk_tree(&child, fields)
    }
}

fn build_embed_from_dom(body: String) -> CreateEmbed
{
    let root = domparser::parse(body);
    let title = root.title();
    // looking for <h1 class="title">
    let nodes = root.get_elements_by_class_name(String::from("title"));
    let mut fields = Vec::new();
    for n in nodes
    {
        if let Some(tag_name) = n.tag_name()
        {
            if tag_name == "H1"
            {
                let parent = n.parent_element().unwrap();
                walk_tree(&parent, &mut fields);
            }
        }
    }

    CreateEmbed::new()
        .title(title)
        .color(Color::from_rgb(0x4f, 0x2f, 0x2d))
        .fields(fields)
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
