use std::path::Path;
use tantivy::{Index, IndexWriter, directory::MmapDirectory, doc, schema::*};

use crate::ingest::chatgpt::ExportConversation;

fn build_schema() -> Schema {
    let mut schema_builder = Schema::builder();
    schema_builder.add_text_field("title", TEXT | STORED);
    schema_builder.add_text_field("conversation_id", STRING | STORED);
    schema_builder.add_text_field("message_id", STRING | STORED);
    schema_builder.add_text_field("role", STRING | STORED);
    schema_builder.add_text_field("content", TEXT | STORED);
    schema_builder.add_f64_field("created_at", INDEXED | STORED | FAST);

    schema_builder.build()
}

pub fn open_or_create_index(path: &Path) -> tantivy::Result<Index> {
    std::fs::create_dir_all(path)?;
    let directory = MmapDirectory::open(path)?;
    Index::open_or_create(directory, build_schema())
}

pub fn index_conversation(
    writer: &IndexWriter,
    schema: &Schema,
    conversation: &ExportConversation,
) -> tantivy::Result<()> {
    let title = schema.get_field("title")?;
    let content = schema.get_field("content")?;
    let conversation_id = schema.get_field("conversation_id")?;
    let message_id = schema.get_field("message_id")?;
    let role = schema.get_field("role")?;
    let created_at = schema.get_field("created_at")?;

    for node in conversation.mapping.values() {
        let Some(message) = node.message.as_ref() else {
            continue;
        };

        let Some(text) = message.extract_text() else {
            continue;
        };

        if text.trim().is_empty() {
            continue;
        }

        writer.add_document(doc!(
            title => conversation.title.as_deref().unwrap_or("Untitled"),
            content => text,
            conversation_id => conversation.id.as_str(),
            message_id => message.id.as_str(),
            role => message.author.role.as_str(),
            created_at => message.create_time.unwrap_or(0.0)
        ))?;
    }

    Ok(())
}
