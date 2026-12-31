use crate::index::{index_conversation, open_or_create_index};
use regex::Regex;
use std::fs;
use std::io::{BufRead, BufReader, Read, Seek};
use std::path::Path;
use zip::ZipArchive;

use crate::ingest::chatgpt::parse_shard;

pub fn discover_shards<R: Read + Seek>(archive: &ZipArchive<R>) -> Vec<String> {
    let re = Regex::new(r"^conversations-\d{3,3}.json").expect("invalid  regex");
    let mut shards: Vec<String> = archive
        .file_names()
        .flatten()
        .filter(|x| re.is_match(x))
        .map(String::from)
        .collect();

    shards.sort();
    shards
}

pub fn import_archive(path: &Path, index_path: &Path) -> anyhow::Result<()> {
    let index = open_or_create_index(index_path)?;
    let schema = index.schema();
    let mut writer = index.writer::<tantivy::TantivyDocument>(50_000_000)?;
    let file = fs::File::open(path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();

    let shards = discover_shards(&archive);

    let mut count = 0;

    for filename in &shards {
        println!("Importing {}", filename);
        let file = archive.by_name(filename)?;

        let reader = BufReader::new(file);
        let conversations = parse_shard(reader)?;
    
        count += conversations.len();
        for conversation in &conversations {
            index_conversation(&writer, &schema, conversation)?;
        }

    }
    writer.commit()?;
    println!("Imported {count} conversations.");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_archive() {
        let openai_zip = Path::new("/Users/ikigai/Downloads/openai.zip");
        let index_path = Path::new("/tmp/loreterm-index");
        import_archive(openai_zip, index_path);
    }
}
