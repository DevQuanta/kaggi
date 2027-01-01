use crate::search::{ConversationHit, search};
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{prelude::*, widgets::*};
use ratatui_textarea::TextArea;
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use tantivy::Index;

const BG: Color = Color::Rgb(17, 17, 27);
const PANEL: Color = Color::Rgb(30, 30, 46);
const SELECT: Color = Color::Rgb(49, 50, 68);
const FG: Color = Color::Rgb(205, 214, 244);
const MUTED: Color = Color::Rgb(147, 153, 178);
const ACCENT: Color = Color::Rgb(137, 180, 250);
const GREEN: Color = Color::Rgb(166, 227, 161);
const MAUVE: Color = Color::Rgb(203, 166, 247);

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Search,
    Chats,
    Preview,
}

struct App {
    input: TextArea<'static>,
    results: Vec<ConversationHit>,
    list: ListState,
    focus: Focus,
    message: usize,
    scroll: u16,
    max_scroll: u16,
    full: bool,
    status: String,
    pending: Option<Instant>,
    generation: u64,
    busy: bool,
}

impl App {
    fn new(initial: &str) -> Self {
        let mut input = TextArea::default();
        input.set_style(Style::default().fg(FG).bg(PANEL));
        input.set_cursor_line_style(Style::default());
        input.set_cursor_style(Style::default().fg(BG).bg(ACCENT));
        input.set_placeholder_text("Search your conversations…");
        input.insert_str(initial.replace(['\n', '\r'], " "));
        Self {
            input,
            results: vec![],
            list: ListState::default(),
            focus: Focus::Search,
            message: 0,
            scroll: 0,
            max_scroll: 0,
            full: false,
            status: String::new(),
            pending: Some(Instant::now()),
            generation: 0,
            busy: false,
        }
    }
    fn selected(&self) -> Option<&ConversationHit> {
        self.results.get(self.list.selected()?)
    }
    fn reset_preview(&mut self) {
        self.message = 0;
        self.scroll = 0;
    }
    fn move_chat(&mut self, delta: isize) {
        if self.results.is_empty() {
            return;
        }
        let i = self
            .list
            .selected()
            .unwrap_or(0)
            .saturating_add_signed(delta)
            .min(self.results.len() - 1);
        self.list.select(Some(i));
        self.reset_preview();
    }
    fn move_message(&mut self, delta: isize) {
        let n = self.selected().map_or(0, |c| c.matches.len());
        if n > 0 {
            self.message = self.message.saturating_add_signed(delta).min(n - 1);
            self.scroll = 0;
        }
    }
    fn changed(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.pending = Some(Instant::now());
        self.busy = true;
    }
    fn accept(&mut self, result: Result<Vec<ConversationHit>>) {
        self.busy = false;
        match result {
            Ok(results) => {
                let previous = self.selected().map(|c| c.conversation_id.clone());
                self.results = results;
                let i = previous
                    .and_then(|id| self.results.iter().position(|c| c.conversation_id == id))
                    .unwrap_or(0);
                self.list.select((!self.results.is_empty()).then_some(i));
                self.reset_preview();
                self.status.clear();
            }
            Err(e) => {
                self.status = format!("Search: {e}");
            }
        }
    }
    fn open(&mut self) {
        if let Some(chat) = self.selected() {
            let url = format!("https://chatgpt.com/c/{}", chat.conversation_id);
            self.status = match open::that(url) {
                Ok(()) => "Opened conversation".into(),
                Err(e) => e.to_string(),
            };
        }
    }
    fn copy(&mut self, clipboard: &mut Option<arboard::Clipboard>, link: bool) {
        let Some(chat) = self.selected() else {
            return;
        };
        let text = if link {
            format!("https://chatgpt.com/c/{}", chat.conversation_id)
        } else if let Some(hit) = chat.matches.get(self.message) {
            hit.content.clone()
        } else {
            return;
        };
        self.status = match clipboard.as_mut() {
            Some(c) => match c.set_text(text) {
                Ok(()) => "Copied to clipboard".into(),
                Err(e) => e.to_string(),
            },
            None => "Clipboard unavailable".into(),
        };
    }
}

// One worker, with queued searches coalesced to the newest query.
pub fn run(index: &Index, initial: &str) -> Result<()> {
    let (tx, rx) = mpsc::channel::<(u64, String)>();
    let (out, results) = mpsc::channel();
    let index = index.clone();
    thread::spawn(move || {
        while let Ok(mut request) = rx.recv() {
            while let Ok(next) = rx.try_recv() {
                request = next;
            }
            let (id, query) = request;
            let result = if query.trim().is_empty() {
                Ok(vec![])
            } else {
                search(&index, &query, usize::MAX)
            };
            if out.send((id, result)).is_err() {
                break;
            }
        }
    });
    let mut terminal = ratatui::init();
    let result = (|| -> Result<()> {
        let mut app = App::new(initial);
        let mut clipboard = arboard::Clipboard::new().ok();
        loop {
            if app
                .pending
                .is_some_and(|t| t.elapsed() >= Duration::from_millis(250))
            {
                tx.send((app.generation, app.input.lines().join(" ")))?;
                app.pending = None;
                app.busy = true;
            }
            while let Ok((id, result)) = results.try_recv() {
                if id == app.generation {
                    app.accept(result);
                }
            }
            terminal.draw(|f| draw(f, &mut app))?;
            if !event::poll(Duration::from_millis(40))? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            if key.code == KeyCode::Esc
                || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
            {
                break;
            }
            match key.code {
                KeyCode::Tab => {
                    app.focus = match app.focus {
                        Focus::Search => Focus::Chats,
                        Focus::Chats => Focus::Preview,
                        Focus::Preview => Focus::Search,
                    };
                    continue;
                }
                KeyCode::BackTab => {
                    app.focus = match app.focus {
                        Focus::Search => Focus::Preview,
                        Focus::Preview => Focus::Chats,
                        Focus::Chats => Focus::Search,
                    };
                    continue;
                }
                _ => {}
            }
            if app.focus == Focus::Search {
                match key.code {
                    KeyCode::Enter => {
                        if app.pending.is_some() {
                            app.pending = Some(Instant::now() - Duration::from_millis(250));
                        }
                        app.focus = Focus::Chats;
                    }
                    KeyCode::Down => app.focus = Focus::Chats,
                    _ => {
                        let before = app.input.lines().join(" ");
                        app.input.input(key);
                        if app.input.lines().join(" ") != before {
                            app.changed();
                        }
                    }
                }
                continue;
            }
            match key.code {
                KeyCode::Char('/') => app.focus = Focus::Search,
                KeyCode::Char('q') => break,
                KeyCode::Char('o') => app.open(),
                KeyCode::Char('y') => app.copy(&mut clipboard, false),
                KeyCode::Char('Y') => app.copy(&mut clipboard, true),
                KeyCode::Char('m') => {
                    app.full = !app.full;
                    app.scroll = 0;
                }
                KeyCode::Char('n') => app.move_message(1),
                KeyCode::Char('p') => app.move_message(-1),
                KeyCode::Enter if app.focus == Focus::Chats => app.focus = Focus::Preview,
                KeyCode::Enter => app.open(),
                KeyCode::Up | KeyCode::Char('k') => {
                    if app.focus == Focus::Chats {
                        app.move_chat(-1);
                    } else {
                        app.scroll = app.scroll.saturating_sub(1);
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if app.focus == Focus::Chats {
                        app.move_chat(1);
                    } else {
                        app.scroll = app.scroll.saturating_add(1).min(app.max_scroll);
                    }
                }
                KeyCode::PageDown => {
                    if app.focus == Focus::Chats {
                        app.move_chat(10);
                    } else {
                        app.scroll = app.scroll.saturating_add(15).min(app.max_scroll);
                    }
                }
                KeyCode::PageUp => {
                    if app.focus == Focus::Chats {
                        app.move_chat(-10);
                    } else {
                        app.scroll = app.scroll.saturating_sub(15);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    })();
    ratatui::restore();
    result
}

fn panel(title: impl Into<Line<'static>>, focused: bool) -> Block<'static> {
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if focused { ACCENT } else { SELECT }))
        .style(Style::default().bg(PANEL).fg(FG))
        .padding(Padding::horizontal(1))
}

fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG).fg(FG)), area);
    let [header, search_area, body, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .areas(area);
    let total: usize = app.results.iter().map(|c| c.matches.len()).sum();
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" KAGGI ", Style::default().fg(BG).bg(ACCENT).bold()),
            Span::styled(
                format!(
                    "  LOCAL ARCHIVE   /   {} chats · {} matches",
                    app.results.len(),
                    total
                ),
                Style::default().fg(MUTED),
            ),
            Span::styled(
                if app.busy { "   searching…" } else { "" },
                Style::default().fg(MAUVE),
            ),
        ])),
        header,
    );
    app.input
        .set_block(panel(" Search ", app.focus == Focus::Search));
    f.render_widget(&app.input, search_area);
    if body.width < 76 {
        if app.focus == Focus::Preview {
            preview(f, app, body);
        } else {
            chats(f, app, body);
        }
    } else {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(34), Constraint::Percentage(66)])
                .areas(body);
        chats(f, app, left);
        preview(f, app, right);
    }
    let keys = if app.focus == Focus::Search {
        "Enter results  ·  Tab focus  ·  Esc quit"
    } else {
        "Tab focus  ·  / search  ·  ↑↓ move  ·  n/p match  ·  m full/snippet  ·  o open  ·  y copy  ·  Y link  ·  Esc quit"
    };
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(keys, Style::default().fg(MUTED)),
            Line::styled(app.status.as_str(), Style::default().fg(MAUVE)),
        ]),
        footer,
    );
}

fn chats(f: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = app
        .results
        .iter()
        .map(|chat| {
            let date = chat
                .matches
                .iter()
                .filter_map(|h| h.created_at)
                .filter(|t| *t > 0.0)
                .max_by(f64::total_cmp)
                .and_then(|t| chrono::DateTime::<chrono::Utc>::from_timestamp(t as i64, 0))
                .map(|d| d.format("%d %b %Y").to_string())
                .unwrap_or_default();
            let title = chat.title.replace(['\n', '\r'], " ");
            ListItem::new(vec![
                Line::styled(title, Style::default().fg(FG).bold()),
                Line::styled(
                    format!("{} matches   {}", chat.matches.len(), date),
                    Style::default().fg(MUTED),
                ),
                Line::default(),
            ])
        })
        .collect();
    let list = List::new(items)
        .block(panel(" Conversations ", app.focus == Focus::Chats))
        .highlight_style(Style::default().bg(SELECT).fg(ACCENT))
        .highlight_symbol("▌ ");
    f.render_stateful_widget(list, area, &mut app.list);
}

fn preview(f: &mut Frame, app: &mut App, area: Rect) {
    let block = panel(" Message preview ", app.focus == Focus::Preview);
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let Some(chat) = app.selected() else {
        f.render_widget(
            Paragraph::new("Type a query to explore your archive.")
                .style(Style::default().fg(MUTED)),
            inner,
        );
        return;
    };
    let Some(hit) = chat.matches.get(app.message) else {
        return;
    };
    let [heading, content] =
        Layout::vertical([Constraint::Length(5), Constraint::Min(0)]).areas(inner);
    let role = if hit.role == "user" { GREEN } else { MAUVE };
    let date = hit
        .created_at
        .filter(|t| *t > 0.0)
        .and_then(|t| chrono::DateTime::<chrono::Utc>::from_timestamp(t as i64, 0))
        .map(|d| d.format("%d %b %Y · %H:%M UTC").to_string())
        .unwrap_or_default();
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(chat.title.as_str(), Style::default().fg(FG).bold()),
            Line::styled(
                format!(
                    "MATCH {} / {}   ·   {}",
                    app.message + 1,
                    chat.matches.len(),
                    if app.full { "FULL MESSAGE" } else { "SNIPPET" }
                ),
                Style::default().fg(ACCENT),
            ),
            Line::from(vec![
                Span::styled(hit.role.to_uppercase(), Style::default().fg(role).bold()),
                Span::styled(format!("   {date}"), Style::default().fg(MUTED)),
            ]),
            Line::styled(
                "─".repeat(inner.width as usize),
                Style::default().fg(SELECT),
            ),
        ]),
        heading,
    );
    let source = if app.full || hit.snippet.is_empty() {
        hit.content.as_str()
    } else {
        hit.snippet.as_str()
    };
    let text = tui_markdown::from_str(source);
    let paragraph = Paragraph::new(text).wrap(Wrap { trim: false });
    if content.width == 0 || content.height == 0 {
        return;
    }
    let max = paragraph
        .line_count(content.width)
        .saturating_sub(content.height as usize)
        .min(u16::MAX as usize) as u16;

    let scroll = app.scroll.min(max);

    f.render_widget(paragraph.scroll((scroll, 0)), content);

    app.max_scroll = max;
    app.scroll = scroll;
}
