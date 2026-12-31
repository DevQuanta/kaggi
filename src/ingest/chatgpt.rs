use crate::ingest::clean::clean_text;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    io::Read,
};

#[derive(Debug, Deserialize, Serialize)]
pub struct ExportConversation {
    pub id: String,
    pub conversation_id: Option<String>,
    pub title: Option<String>,
    pub create_time: Option<f64>,
    update_time: Option<f64>,
    is_archived: Option<bool>,
    default_model_slug: Option<String>,
    current_node: Option<String>,
    pub mapping: HashMap<String, ExportNode>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ExportNode {
    parent: Option<String>,
    pub message: Option<ExportMessage>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ExportMessage {
    pub id: String,
    pub author: ExportAuthor,
    pub content: serde_json::Value,
    pub create_time: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ExportAuthor {
    pub role: String,
}

pub fn parse_shard<R: Read>(reader: R) -> serde_json::Result<Vec<ExportConversation>> {
    serde_json::from_reader(reader)
}

pub fn reconstruct_chat(conversation: &ExportConversation) -> Vec<&ExportMessage> {
    let mut conversation_tree: Vec<&ExportMessage> = Vec::new();
    let Some(mut curr) = conversation.current_node.as_deref() else {
        return conversation_tree;
    };

    let mut visited: HashSet<&str> = HashSet::new();

    while visited.insert(curr) {
        let node = conversation.mapping.get(curr).unwrap();
        if let Some(message) = node.message.as_ref() {
            conversation_tree.push(message);
        }

        if let Some(parent) = node.parent.as_deref() {
            curr = parent
        } else {
            break;
        }
    }

    conversation_tree
}

impl ExportMessage {
    pub fn extract_text(&self) -> Option<String> {
        self.content
            .get("parts")
            .and_then(|value| value.as_array())
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| part.as_str())
                    .collect::<Vec<&str>>()
                    .join("\n")
            })
            .map(|text| clean_text(&text))
            .filter(|text| !text.is_empty())
    }
}
