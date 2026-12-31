use chrono::{DateTime, Utc};
use console::{Term, style};
use termimad::MadSkin;

use crate::search::ConversationHit;

pub fn print_results(hits: &[ConversationHit]) {
    let (_, width) = Term::stdout().size();
    let width = (width as usize).clamp(24, 110);

    let skin = MadSkin::default();

    let total: usize = hits.iter().map(|chat| chat.matches.len()).sum();

    println!(
        "\n{}  {}\n",
        style(" KAGGI ").black().on_cyan().bold(),
        style(format!("{} chats · {} matches", hits.len(), total)).dim()
    );

    for (i, chat) in hits.iter().enumerate() {
        println!("{}", style(format!("╭{}", "─".repeat(width - 1))).cyan());

        println!(
            "{} {} {}",
            style("│").cyan(),
            style(format!("{:02}", i + 1)).cyan().bold(),
            style(&chat.title).bold()
        );

        println!(
            "{}    {}",
            style("│").cyan(),
            style(format!(
                "{} matches · Score {:.2}",
                chat.matches.len(),
                chat.score
            ))
            .dim()
        );

        println!(
            "{}    {}",
            style("│").cyan(),
            style(format!("https://chatgpt.com/c/{}", chat.conversation_id))
                .blue()
                .underlined()
        );

        println!("{}", style(format!("├{}", "─".repeat(width - 1))).cyan());

        for hit in &chat.matches {
            let date = hit
                .created_at
                .filter(|t| *t > 0.0)
                .and_then(|t| DateTime::<Utc>::from_timestamp(t as i64, 0))
                .map(|d| d.format("%d %b %Y").to_string())
                .unwrap_or_else(|| "Unknown date".into());

            let is_user = hit.role == "user";

            let role = if is_user {
                style("YOU".to_owned()).green().bold()
            } else {
                style(hit.role.to_uppercase()).magenta().bold()
            };

            let gutter = if is_user {
                style("▎").green()
            } else {
                style("▎").magenta()
            };

            println!("{}", style("│").cyan());

            println!(
                "{}  {} {}  {}",
                style("│").cyan(),
                gutter,
                role,
                style(date).dim()
            );

            let snippet = if hit.snippet.is_empty() {
                hit.content.chars().take(240).collect::<String>()
            } else {
                hit.snippet.clone()
            };

            let rendered = skin.text(&snippet, Some(width - 7)).to_string();

            for line in rendered.lines() {
                println!("{}  {} {}", style("│").cyan(), gutter, line);
            }
        }

        println!("{}\n", style(format!("╰{}", "─".repeat(width - 1))).cyan());
    }
}
