use tantivy::collector::TopDocs;
use std::collections::HashMap;
use tantivy::query::QueryParser;
use tantivy::snippet::SnippetGenerator;
use tantivy::{Index, TantivyDocument, schema::Value};

pub struct SearchHit {
    pub score: f32,
    pub conversation_id: String,
    pub message_id: String,
    pub title: String,
    pub role: String,
    pub content: String,
    pub snippet: String,
    pub created_at: Option<f64>,
}

pub struct ConversationHit {
    pub conversation_id: String,
    pub title: String,
    pub score: f32,
    pub matches: Vec<SearchHit>,
}

pub fn search(index: &Index, query_text: &str, limit: usize) -> anyhow::Result<Vec<ConversationHit>> {
    let reader = index.reader()?;
    let searcher = reader.searcher();
    let title = index.schema().get_field("title")?;
    let content = index.schema().get_field("content")?;
    let conversation_id = index.schema().get_field("conversation_id")?;
    let message_id = index.schema().get_field("message_id")?;
    let created_at = index.schema().get_field("created_at")?;
    let role = index.schema().get_field("role")?;

    let mut parser = QueryParser::for_index(index, vec![title, content]);
    parser.set_field_fuzzy(title, false, 1, true);
    parser.set_field_fuzzy(content, false, 1, true);
    let query = parser.parse_query(query_text)?;
    use tantivy::collector::{Count, TopDocs};

    let count = searcher.search(&query, &Count)?;

    if count == 0 {
        return Ok(Vec::new());
    }

    let results = searcher.search(&query, &TopDocs::with_limit(count).order_by_score())?;
    let mut search_hits: Vec<SearchHit> = Vec::new();

    let mut generator = SnippetGenerator::create(&searcher, &query, content)?;

    generator.set_max_num_chars(240);

    for (score, address) in results {
        let document: TantivyDocument = searcher.doc(address)?;
        let title = document
            .get_first(title)
            .and_then(|value| value.as_str())
            .unwrap_or("Untitled")
            .to_owned();
        let conversation_id = document
            .get_first(conversation_id)
            .and_then(|value| value.as_str())
            .unwrap_or("Unknown")
            .to_owned();
        let message_id = document
            .get_first(message_id)
            .and_then(|value| value.as_str())
            .unwrap_or("Unknown")
            .to_owned();
        let role = document
            .get_first(role)
            .and_then(|value| value.as_str())
            .unwrap_or("Unknown")
            .to_owned();
        let created_at = document
            .get_first(created_at)
            .and_then(|value| value.as_f64());
        let content = document
            .get_first(content)
            .and_then(|value| value.as_str())
            .unwrap_or("Unknown")
            .to_owned();
        let snippet = generator.snippet_from_doc(&document).fragment().to_owned();

        search_hits.push(SearchHit {
            score,
            conversation_id,
            message_id,
            title,
            role,
            content,
            snippet,
            created_at,
        })
    }

    let mut grouped: HashMap<String, ConversationHit> = HashMap::new();

    for hit in search_hits {
        let group = grouped
            .entry(hit.conversation_id.clone())
            .or_insert_with(|| ConversationHit {
                conversation_id: hit.conversation_id.clone(),
                title: hit.title.clone(),
                score: hit.score,
                matches: Vec::new(),
            });

        group.score = group.score.max(hit.score);
        group.matches.push(hit);
    }

    let mut conversations: Vec<ConversationHit> = grouped.into_values().collect();

    conversations.sort_by(|a, b| b.score.total_cmp(&a.score));

    Ok(conversations)
}

