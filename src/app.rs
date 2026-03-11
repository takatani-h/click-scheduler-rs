use anyhow::Result;
use chrono::{DateTime, Local, NaiveTime};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{backend::Backend, Terminal};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Input,
    Waiting,
    Done,
}

pub struct App {
    pub state: AppState,
    /// ユーザーが入力中の時刻文字列
    pub input: String,
    /// 確定したクリック目標時刻（表示用）
    pub target_time: Option<NaiveTime>,
    /// 待機開始時刻（プログレスバー計算用）
    pub wait_start: Option<DateTime<Local>>,
    /// 実際にクリックを発火する絶対時刻
    pub fire_at: Option<DateTime<Local>>,
    /// 入力エラーメッセージ
    pub error_message: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::Input,
            input: String::new(),
            target_time: None,
            wait_start: None,
            fire_at: None,
            error_message: None,
            should_quit: false,
        }
    }

    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<()> {
        loop {
            terminal.draw(|f| crate::ui::draw(f, self))?;

            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key(key.code);
                    }
                }
            }

            self.tick()?;

            if self.should_quit {
                break;
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyCode) {
        match self.state {
            AppState::Input => self.handle_input_key(key),
            AppState::Waiting => self.handle_waiting_key(key),
            AppState::Done => self.handle_done_key(key),
        }
    }

    fn handle_input_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') if self.input.is_empty() => {
                self.should_quit = true;
            }
            KeyCode::Char(c) => {
                if self.input.len() < 8 {
                    self.input.push(c);
                }
                self.error_message = None;
            }
            KeyCode::Backspace => {
                self.input.pop();
                self.error_message = None;
            }
            KeyCode::Esc => {
                self.input.clear();
                self.error_message = None;
            }
            KeyCode::Enter => {
                self.confirm_input();
            }
            _ => {}
        }
    }

    fn handle_waiting_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('c') | KeyCode::Esc => {
                self.state = AppState::Input;
                self.target_time = None;
                self.wait_start = None;
                self.fire_at = None;
                self.error_message = None;
            }
            KeyCode::Char('q') => {
                self.should_quit = true;
            }
            _ => {}
        }
    }

    fn handle_done_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Enter | KeyCode::Esc => {
                self.should_quit = true;
            }
            _ => {}
        }
    }

    fn confirm_input(&mut self) {
        match crate::scheduler::parse_time(&self.input) {
            Ok(time) => {
                let now = Local::now();
                // time_until は翌日補正込みの Duration を返すので、それを now に加算して
                // 絶対発火時刻を確定する。NaiveTime 同士の比較では判断できない境界を回避。
                let remaining = crate::scheduler::time_until(time);
                self.target_time = Some(time);
                self.wait_start = Some(now);
                self.fire_at = Some(now + remaining);
                self.state = AppState::Waiting;
                self.error_message = None;
            }
            Err(e) => {
                self.error_message = Some(e.to_string());
            }
        }
    }

    fn tick(&mut self) -> Result<()> {
        if self.state == AppState::Waiting {
            // fire_at（絶対時刻）と現在時刻を直接比較して発火判定する。
            // time_until() は負の値を +24h 補正するため、残り時間 <= 0 の比較では
            // 発火条件が永遠に成立しないバグを回避するための修正。
            if let Some(fire_at) = self.fire_at {
                if Local::now() >= fire_at {
                    crate::mouse::left_click();
                    self.state = AppState::Done;
                }
            }
        }
        Ok(())
    }
}
