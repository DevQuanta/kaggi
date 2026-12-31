use chrono::{DateTime, Utc};

use crate::search::SearchHit;

use console::{style, Term};

pub fn print_results(hits: &[SearchHit]) {
    let terminal = Term::stdout();
    let (_, width) = terminal.size();
    let width = (width as usize).clamp(20, 100);
    let separator = "─".repeat(width);

    println!();
    println!(
        "{}  {}",
        style("KAGGI").cyan().bold(),
        style(format!("{} results", hits.len())).dim()
    );

    if hits.is_empty() {
        println!("\n{}", style("No matching messages found.").yellow());
        return;
    }

    println!("{}", style(&separator).dim());

    for (i, hit) in hits.iter().enumerate() {
        let date = hit
            .created_at
            .filter(|&timestamp| timestamp > 0.0)
            .and_then(|timestamp| {
                DateTime::<Utc>::from_timestamp(timestamp as i64, 0)
            })
            .map(|date| date.format("%d %b %Y").to_string())
            .unwrap_or_else(|| "Unknown date".to_owned());

        let role = match hit.role.as_str() {
            "user" => style("USER").green().bold(),
            "assistant" => style("ASSISTANT").magenta().bold(),
            _ => style(hit.role.as_str()).yellow(),
        };

        let snippet = if hit.snippet.trim().is_empty() {
            hit.content.chars().take(240).collect::<String>()
        } else {
            hit.snippet.clone()
        };

        println!();

        println!(
            "{}  {}",
            style(format!("{:02}", i + 1)).dim(),
            style(&hit.title).cyan().bold()
        );

        println!(
            "    {} · {} · {}",
            style(date).dim(),
            role,
            style(format!("Score {:.2}", hit.score)).dim()
        );

        println!();
        println!("    {}", snippet.replace('\n', "\n    "));

        println!();
        println!(
            "    {}",
            style(format!("ID: {}", hit.conversation_id)).dim()
        );

        println!("{}", style(&separator).dim());
    }

    println!();
}
