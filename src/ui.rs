use crate::app::{App, AppState};
use crate::scheduler;
use chrono::Local;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // タイトル
            Constraint::Min(10),   // コンテンツ
            Constraint::Length(3), // ヘルプ
        ])
        .split(area);

    // タイトル
    frame.render_widget(
        Paragraph::new("Click Scheduler")
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL)),
        chunks[0],
    );

    // コンテンツ
    match app.state {
        AppState::Input => draw_input(frame, chunks[1], app),
        AppState::Waiting => draw_waiting(frame, chunks[1], app),
        AppState::Done => draw_done(frame, chunks[1], app),
    }

    // ヘルプバー
    let help = match app.state {
        AppState::Input => "[Enter] 確定  [Esc] クリア  [q] 終了",
        AppState::Waiting => "[c / Esc] キャンセル  [q] 終了",
        AppState::Done => "[Enter / q] 終了",
    };
    frame.render_widget(
        Paragraph::new(help)
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL)),
        chunks[2],
    );
}

fn draw_input(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" 時刻入力 ")
        .style(Style::default().fg(Color::White));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let now = Local::now().format("%H:%M:%S").to_string();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1), // 現在時刻
            Constraint::Length(1), // スペーサ
            Constraint::Length(3), // 入力ボックス
            Constraint::Length(1), // エラー or ヒント
            Constraint::Min(0),
        ])
        .split(inner);

    frame.render_widget(
        Paragraph::new(format!("現在時刻: {now}")).style(Style::default().fg(Color::Yellow)),
        chunks[0],
    );

    let border_color = if app.error_message.is_some() {
        Color::Red
    } else {
        Color::Green
    };
    frame.render_widget(
        Paragraph::new(format!("> {}_", app.input))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" クリック時刻 (HH:MM または HH:MM:SS) ")
                    .style(Style::default().fg(border_color)),
            )
            .style(Style::default().fg(Color::White)),
        chunks[2],
    );

    if let Some(ref err) = app.error_message {
        frame.render_widget(
            Paragraph::new(err.as_str()).style(Style::default().fg(Color::Red)),
            chunks[3],
        );
    } else {
        frame.render_widget(
            Paragraph::new("例: 14:30 または 14:30:00").style(Style::default().fg(Color::DarkGray)),
            chunks[3],
        );
    }
}

fn draw_waiting(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let target = app.target_time.unwrap();
    let remaining = scheduler::time_until(target);
    let now = Local::now().format("%H:%M:%S").to_string();
    let target_str = target.format("%H:%M:%S").to_string();
    let remaining_str = format!(
        "{:02}:{:02}:{:02}",
        remaining.num_hours(),
        remaining.num_minutes() % 60,
        remaining.num_seconds() % 60,
    );

    let progress_ratio = match (app.wait_start, app.fire_at) {
        (Some(start), Some(fire_at)) => scheduler::progress(fire_at, start),
        _ => 0.0,
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" スケジュール実行中 ")
        .style(Style::default().fg(Color::Green));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1), // 現在時刻
            Constraint::Length(1), // クリック時刻
            Constraint::Length(1), // 残り時間
            Constraint::Length(1), // スペーサ
            Constraint::Length(3), // プログレスバー
            Constraint::Length(1), // ステータス
            Constraint::Min(0),
        ])
        .split(inner);

    frame.render_widget(
        Paragraph::new(format!("現在時刻:     {now}")).style(Style::default().fg(Color::Yellow)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(format!("クリック時刻: {target_str}"))
            .style(Style::default().fg(Color::Cyan)),
        chunks[1],
    );
    frame.render_widget(
        Paragraph::new(format!("残り時間:     {remaining_str}")).style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        chunks[2],
    );

    frame.render_widget(
        Gauge::default()
            .block(Block::default().borders(Borders::ALL).title(" 進捗 "))
            .gauge_style(Style::default().fg(Color::Green).bg(Color::DarkGray))
            .ratio(progress_ratio),
        chunks[4],
    );

    frame.render_widget(
        Paragraph::new("待機中...").style(Style::default().fg(Color::Green)),
        chunks[5],
    );
}

fn draw_done(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let target_str = app
        .target_time
        .map(|t| t.format("%H:%M:%S").to_string())
        .unwrap_or_default();

    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  クリックを実行しました！",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("  実行時刻: {target_str}")),
    ];

    frame.render_widget(
        Paragraph::new(text).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" 完了 ")
                .style(Style::default().fg(Color::Green)),
        ),
        area,
    );
}
