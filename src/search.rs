use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::{Index, TantivyDocument};

pub fn search(index: &Index, query_text: &str, limit: usize) -> anyhow::Result<()> {
    let reader = index.reader()?;
    let searcher = reader.searcher();
    let title = index.schema().get_field("title")?;
    let content = index.schema().get_field("content")?;

    let parser = QueryParser::for_index(index, vec![title, content]);
    let query = parser.parse_query(query_text)?;
    let results = searcher.search(&query, &TopDocs::with_limit(limit).order_by_score())?;

    for (score, address) in results {
        let document: TantivyDocument = searcher.doc(address)?;
        println!("Score: {score}\n{document:?}");
    }

    Ok(())
}
