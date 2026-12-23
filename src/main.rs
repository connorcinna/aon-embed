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
    let desc = title_description.1;
    println!("{desc}");
    CreateEmbed::new()
        .title(title_description.0)
        .url(url)
        .color(Color::from_rgb(0x4f, 0x2f, 0x2d))
        .description(desc)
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
                walk_tree(&parent, &mut desc, &mut markdown);
                for s in desc
                {
                    full_description = full_description + &s;
                }
            }
        }
    }
    return (title, full_description);
}

fn walk_tree<'a>(dom: &domparser::DomNode, desc: &mut Vec<String>, markdown: &mut Vec<MarkdownType>)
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
                        println!("MATCH: ELEMENT->title");
                        let blockquote_start = &MARKDOWN_MAP.get(&MarkdownType::SingleBlockQuote).unwrap().0;
                        let blockquote_end = &MARKDOWN_MAP.get(&MarkdownType::SingleBlockQuote).unwrap().1;
                        let text = child.text();
                        if text != "Traits"
                        {
                            desc.push(format!("{blockquote_start}{text}{blockquote_end}"));
                        }
                    }
                    "trait" =>
                    {
                        println!("MATCH: ELEMENT->trait");
                        let blockcode_start = &MARKDOWN_MAP.get(&MarkdownType::SingleBlockCode).unwrap().0;
                        let blockcode_end = &MARKDOWN_MAP.get(&MarkdownType::SingleBlockCode).unwrap().1;
                        let text = child.text();
                        desc.push(format!("{blockcode_start}{text}{blockcode_end}"));
                    }
                    "traituncommon" =>
                    {
                        println!("MATCH: ELEMENT->traituncommon");
                        let blockquote_start = &MARKDOWN_MAP.get(&MarkdownType::SingleBlockQuote).unwrap().0;
                        let blockquote_end = &MARKDOWN_MAP.get(&MarkdownType::SingleBlockQuote).unwrap().1;
                        let text = child.text();
                        desc.push(format!("{blockquote_start}{text}{blockquote_end}"));
                    }
                    "trait-entry" =>
                    {
                        println!("MATCH: ELEMENT->trait-entry");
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
                                    println!("MATCH: ELEMENT->HR");
                                    desc.push(String::from("\n         ----------------------------------         \n"));
                                }
                                "BR" =>
                                {
                                    println!("MATCH: ELEMENT->BR");
                                    desc.push(String::from("\n"));
                                }
                                "IMG" =>
                                {
                                    println!("MATCH: ELEMENT->IMG");
                                    //ignore
                                }
                                "SPAN" =>
                                {
                                    println!("MATCH: ELEMENT->SPAN");
                                    desc.push(String::from(" "));
                                }
                                "A" =>
                                {
                                    println!("MATCH: ELEMENT->A");
                                    if let Some(href) = child.get_attribute(String::from("href"))
                                    {
                                        let text = child.text();
                                        if !text.is_empty()
                                        {
                                            let text_wrapper_start = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkTextToShow).unwrap().0;
                                            let text_wrapper_end = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkTextToShow).unwrap().1;
                                            let link_wrapper_start = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkURL).unwrap().0;
                                            let link_wrapper_end = &MARKDOWN_MAP.get(&MarkdownType::HTTPLinkURL).unwrap().1;
                                            desc.push(format!("{text_wrapper_start}{text}{text_wrapper_end}{link_wrapper_start}{AON_HEADER}{href}{link_wrapper_end}"));
                                        }
                                    }
                                }
                                "B" =>
                                {
                                    println!("MATCH: ELEMENT->B");
                                    let bold_start = &MARKDOWN_MAP.get(&MarkdownType::Bold).unwrap().0;
                                    let bold_end = &MARKDOWN_MAP.get(&MarkdownType::Bold).unwrap().1;
                                    let text = child.text();
                                    desc.push(format!("{bold_start}{text}{bold_end}"));
                                }
                                "I" =>
                                {
                                    println!("MATCH: ELEMENT->I");
                                    let italics_start = &MARKDOWN_MAP.get(&MarkdownType::Italics).unwrap().0;
                                    let italics_end = &MARKDOWN_MAP.get(&MarkdownType::Italics).unwrap().1;
                                    let text = child.text();
                                    desc.push(format!("{italics_start}{text}{italics_end}"));
                                }
                                "P" =>
                                {
                                    desc.push(child.text());
                                    println!("MATCH: ELEMENT->P");
                                    desc.push(String::from("\n"));
                                }
                                "DIV" =>
                                {
                                    println!("MATCH: ELEMENT->DIV");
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
                println!("MATCH: ATTRIBUTE");
                let v = child.node_value().unwrap();
                println!("NodeType Attribute: {v}");
            }
            3 =>  // Text
            {
                let v = child.node_value().unwrap();
                let parent_node = child.parent_node();
                match parent_node
                {
                    Some(node) =>
                    {
                        match node.tag_name().unwrap_or(String::from("")).as_ref()
                        {
                            //for these tags, we've already wrapped the text in markdown and pushed
                            //it, so no need to process it again
                            "B" =>
                            {

                            }
                            "I" =>
                            {

                            }
                            "P" =>
                            {

                            }
                            "A" =>
                            {

                            }
                            _ =>
                            {
                                let class_name = child.class_name();
                                match class_name.as_str()
                                {
                                    "title" =>
                                    {

                                    }
                                    "trait" =>
                                    {

                                    }
                                    "traituncommon" =>
                                    {

                                    }
                                    "trait-entry" =>
                                    {

                                    }
                                    _ => 
                                    {
                                        desc.push(v);
                                    }
                                }
                            }
                        }
                    }
                    None =>
                    {
                        desc.push(v);
                    }
                }
                // println!("MATCH: TEXT: {v}");
                // if !markdown.is_empty()
                // {
                //     let mut reverse_stack = markdown.clone();
                //     reverse_s
                //     tack.reverse();
                //     for c in &* markdown
                //     {
                //         let modifier = MARKDOWN_MAP.get(c).unwrap();
                //         desc.push(modifier.0.clone());
                //     }
                //     desc.push(v.clone());
                //     for c in &* reverse_stack
                //     {
                //         let modifier = MARKDOWN_MAP.get(c).unwrap();
                //         desc.push(modifier.1.clone());
                //     }
                // }
                // else
                // {
                //     desc.push(v);
                // }
                // markdown.clear();
            }
            _ =>  // see [https://developer.mozilla.org/en-US/docs/Web/API/Node/nodeType] for the rest
            {
                println!("unmatched node type");
            }
        }
        walk_tree(&child, desc, markdown);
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
