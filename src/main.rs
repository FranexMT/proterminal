#![allow(clippy::too_many_lines)]

use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use terminal_pro::app::App;
use terminal_pro::widgets::render_app;

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    run(terminal)?;
    ratatui::restore();
    Ok(())
}

fn run(mut terminal: DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();
    let mut tick_count = 0u64;

    loop {
        terminal.draw(|frame| {
            render_app(frame, &mut app);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Esc => {
                            if app.is_in_terminal_mode() {
                                app.set_normal_mode();
                            } else if app.show_help {
                                app.toggle_help();
                            } else if app.show_settings {
                                app.toggle_settings();
                            }
                        }
                        KeyCode::Char('q') => {
                            if app.is_in_terminal_mode() {
                                app.set_normal_mode();
                            } else {
                                break Ok(());
                            }
                        }
                        KeyCode::Tab => {
                            app.next_tab();
                        }
                        KeyCode::BackTab => {
                            app.prev_tab();
                        }
                        KeyCode::Char('?') | KeyCode::Char('h') | KeyCode::F(1) => {
                            app.toggle_help();
                        }
                        KeyCode::Char('1') => app.set_tab(0),
                        KeyCode::Char('2') => app.set_tab(1),
                        KeyCode::Char('3') => app.set_tab(2),
                        KeyCode::Char('4') => app.set_tab(3),
                        KeyCode::Char('5') => app.set_tab(4),
                        KeyCode::Char('t') => app.set_tab(0),
                        KeyCode::Char('c') => app.set_tab(1),
                        KeyCode::Char('p') => app.set_tab(2),
                        KeyCode::Char('n') => app.set_tab(3),
                        KeyCode::Char('s') | KeyCode::F(2) => {
                            app.toggle_settings();
                        }
                        KeyCode::Char('r') => {
                            app.refresh_data();
                        }
                        KeyCode::Char(']') => {
                            app.next_theme();
                        }
                        KeyCode::Char('[') => {
                            app.prev_theme();
                        }
                        KeyCode::Enter if app.current_tab == 4 && !app.is_in_terminal_mode() => {
                            app.set_terminal_mode();
                        }
                        _ => {
                            if app.is_in_terminal_mode() {
                                app.handle_terminal_input(key);
                            } else {
                                app.handle_key(key);
                            }
                        }
                    }
                }
            }
        }

        tick_count += 1;
        if tick_count >= 10 {
            app.tick();
            tick_count = 0;
        }
    }
}
