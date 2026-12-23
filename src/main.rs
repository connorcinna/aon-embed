use std::env;
extern crate dotenv;
use dotenv::dotenv;

use domparser;

use serenity::all::Color;
use serenity::async_trait;
use serenity::model::channel::{Message, Embed};
use serenity::builder::{CreateEmbed, CreateMessage};
use serenity::prelude::*;
use std::collections::HashMap;
use lazy_static::lazy_static;

use regex::Regex;

const AON_HEADER : &str = "https://2e.aonprd.com/";

#[derive(Eq, Copy, Clone, Hash, PartialEq, Debug)]
enum MarkdownType
{
    Italics,
    Bold,
    HTTPLinkTextToShow,
    HTTPLinkURL,
    SingleBlockQuote,
    SingleBlockCode,
    BulletList,
}

lazy_static! {
    static ref MARKDOWN_MAP: HashMap<MarkdownType, (String, String)> = {
        let mut map = HashMap::new();
        map.insert(MarkdownType::Italics, (String::from("*"), String::from("*")));
        map.insert(MarkdownType::Bold, (String::from("**"), String::from("**")));
        map.insert(MarkdownType::HTTPLinkTextToShow, (String::from("["), String::from("]")));
        map.insert(MarkdownType::HTTPLinkURL, (String::from("("), String::from(")")));
        map.insert(MarkdownType::SingleBlockQuote, (String::from("\n> "), String::from(" \n")));
        map.insert(MarkdownType::SingleBlockCode, (String::from("`"), String::from("`")));
        map.insert(MarkdownType::BulletList, (String::from("\n- "), String::from(" \n")));
        map
    };
}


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
                let body = reqwest::get(&url)
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap();
                let embed = build_embed(body, url, page_type.to_owned()).await;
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

async fn build_embed(body: String, url: String, page_type: String) -> CreateEmbed
{
    let title_description = build_text(body);
    CreateEmbed::new()
        .title(title_description.0)
        .url(url)
        .color(Color::from_rgb(0x4f, 0x2f, 0x2d))
        .description(title_description.1)
}

fn build_text(body: String) -> (String, String)
{
    let root = domparser::parse(body);
    let title = root.title();
    // looking for <h1 class="title">
    let nodes = root.get_elements_by_class_name(String::from("title"));
    let mut full_description = String::new();
    for n in nodes
    {
        if let Some(tag_name) = n.tag_name()
        {
            if tag_name == "H1"
            {
                let parent = n.parent_element().unwrap();
                let mut desc = Vec::new();
                let mut markdown = Vec::new();
                let mut href_link = String::new();
                walk_tree(&parent, &mut desc, &mut markdown, &mut href_link);
                for s in desc
                {
                    full_description = full_description + &s;
                }
            }
        }
    }
    return (title, full_description);
}

fn walk_tree<'a>(dom: &domparser::DomNode, desc: &mut Vec<String>, markdown: &mut Vec<MarkdownType>, href_link: &mut String)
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
                        markdown.push(MarkdownType::SingleBlockQuote);
                    }
                    "trait" =>
                    {
                        markdown.push(MarkdownType::SingleBlockCode);
                    }
                    "traituncommon" =>
                    {

                    }
                    "trait-entry" =>
                    {
                        markdown.push(MarkdownType::BulletList);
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
                                    desc.push(String::from("\n         ----------------------------------         \n"));
                                }
                                "BR" =>
                                {
                                    desc.push(String::from("\n"));
                                }
                                "IMG" =>
                                {
                                    //ignore
                                }
                                "SPAN" =>
                                {
                                    desc.push(String::from(" "));
                                }
                                "A" =>
                                {
                                    // //TODO need better way to handle markdown to support links
                                    if let Some(href) = child.get_attribute(String::from("href"))
                                    {
                                        println!("some href found: {href}");
                                        *href_link = href;
                                        // markdown.push(MarkdownType::HTTPLinkTextToShow);
                                        // markdown.push(MarkdownType::HTTPLinkURL);
                                        // let text = child.text();
                                        // desc.push(format!("{AON_HEADER}{href}"));
                                        // desc.push(format!("{MARKDOWN_MAP.get(MarkdownType::HTTPLinkTextToShow).unwrap().0}
                                        //         {text}
                                        //         {MARKDOWN_MAP.get(MarkdownType::HTTPLinkTextToShow).unwrap().1}
                                        //         {MARKDOWN_MAP.get(MarkdownType::HTTPLinkURL).unwrap().0}
                                        //         {AON_HEADER}
                                        //         {href}
                                        //         {MARKDOWN_MAP.get(MarkdownType::HTTPLinkURL).unwrap().1}"));
                                    }
                                }
                                "B" =>
                                {
                                    markdown.push(MarkdownType::Bold);
                                }
                                "I" =>
                                {
                                    markdown.push(MarkdownType::Italics);
                                }
                                "P" =>
                                {
                                    desc.push(String::from("\n"));
                                }
                                "DIV" =>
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
                if !markdown.is_empty()
                {
                    let mut reverse_stack = markdown.clone();
                    reverse_stack.reverse();
                    for c in &* markdown
                    {
                        let modifier = MARKDOWN_MAP.get(c).unwrap();
                        desc.push(modifier.0.clone());
                    }
                    if ! &href_link.is_empty()
                    {
                        let link_text = v.clone();
                        let link_url = format!("{AON_HEADER}{href_link}");
                        println!("text: {link_text} link: {link_url}");
                        let link_text_open = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkTextToShow).unwrap().0;
                        let link_text_close = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkTextToShow).unwrap().1;
                        let link_url_open = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkURL).unwrap().0;
                        let link_url_close = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkURL).unwrap().1;
                        desc.push(format!("{link_text_open}{link_text}{link_text_close}{link_url_open}{link_url}{link_url_close}"));
                        *href_link = String::new();
                    }
                    else 
                    {
                        desc.push(v.clone());
                    }
                    for c in &* reverse_stack
                    {
                        let modifier = MARKDOWN_MAP.get(c).unwrap();
                        desc.push(modifier.1.clone());
                    }
                }
                else
                {
                    desc.push(v);
                }
                markdown.clear();
            }
            _ =>  // see [https://developer.mozilla.org/en-US/docs/Web/API/Node/nodeType] for the rest
            {
                println!("unmatched node type");
            }
        }
        walk_tree(&child, desc, markdown, href_link)
    }
}


#[tokio::main]
async fn main() {
    dotenv().ok();
    let token = env::var("PRIVATE_TOKEN").expect("Expected a token in the environment");
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client =
        Client::builder(&token, intents).event_handler(Handler).await.expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
