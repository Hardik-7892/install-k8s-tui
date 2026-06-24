use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};
use std::io;

use crate::config::*;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Welcome,
    OsSelection,
    Distribution,
    Role,
    RuntimeSelection,
    CniSelection,
    AddonsSelection,
    WorkerConfig,
    Review,
    FormatSelection,
    FormatPackageManager,
    Output,
    Done,
}

struct App {
    screen: Screen,
    config: Config,
    should_quit: bool,

    os_state: ListState,
    dist_state: ListState,
    role_state: ListState,
    cni_state: ListState,

    runtime_list_state: ListState,
    addon_list_state: ListState,
    runtime_selected: Vec<bool>,
    addon_selected: Vec<bool>,

    worker_ip: String,
    worker_ip_cursor: usize,
    worker_token: String,
    worker_token_cursor: usize,
    worker_focus: usize,

    script_path: String,
    script_cursor: usize,
    execute_after: bool,

    format_state: ListState,
    pm_state: ListState,
}

impl App {
    fn new() -> Self {
        let mut os_state = ListState::default();
        os_state.select(Some(0));
        let mut dist_state = ListState::default();
        dist_state.select(Some(0));
        let mut role_state = ListState::default();
        role_state.select(Some(0));
        let mut cni_state = ListState::default();
        cni_state.select(Some(0));
        let mut runtime_list_state = ListState::default();
        runtime_list_state.select(Some(0));
        let mut addon_list_state = ListState::default();
        addon_list_state.select(Some(0));
        let mut format_state = ListState::default();
        format_state.select(Some(0));
        let mut pm_state = ListState::default();
        pm_state.select(Some(0));

        Self {
            screen: Screen::Welcome,
            config: Config::new(),
            should_quit: false,
            os_state,
            dist_state,
            role_state,
            cni_state,
            runtime_list_state,
            addon_list_state,
            runtime_selected: vec![true, false, false],
            addon_selected: vec![false; Addon::all().len()],
            worker_ip: String::new(),
            worker_ip_cursor: 0,
            worker_token: String::new(),
            worker_token_cursor: 0,
            worker_focus: 0,
            script_path: "install-k8s.sh".to_string(),
            script_cursor: 15,
            execute_after: false,
            format_state,
            pm_state,
        }
    }

    fn next_screen(&mut self) {
        self.screen = match self.screen {
            Screen::Welcome => Screen::OsSelection,
            Screen::OsSelection => Screen::Distribution,
            Screen::Distribution => Screen::Role,
            Screen::Role => Screen::RuntimeSelection,
            Screen::RuntimeSelection => match self.config.role {
                Some(Role::Master) => Screen::CniSelection,
                _ => Screen::WorkerConfig,
            },
            Screen::CniSelection => Screen::AddonsSelection,
            Screen::AddonsSelection => Screen::Review,
            Screen::WorkerConfig => Screen::Review,
            Screen::Review => Screen::FormatSelection,
            Screen::FormatSelection => Screen::FormatPackageManager,
            Screen::FormatPackageManager => Screen::Output,
            Screen::Output => Screen::Done,
            Screen::Done => Screen::Done,
        };
    }

    fn prev_screen(&mut self) {
        self.screen = match self.screen {
            Screen::Welcome => return,
            Screen::OsSelection => Screen::Welcome,
            Screen::Distribution => Screen::OsSelection,
            Screen::Role => Screen::Distribution,
            Screen::RuntimeSelection => Screen::Role,
            Screen::CniSelection => Screen::RuntimeSelection,
            Screen::AddonsSelection => Screen::CniSelection,
            Screen::WorkerConfig => Screen::RuntimeSelection,
            Screen::Review => {
                if self.config.role == Some(Role::Master) {
                    Screen::AddonsSelection
                } else {
                    Screen::WorkerConfig
                }
            }
            Screen::FormatSelection => Screen::Review,
            Screen::FormatPackageManager => Screen::FormatSelection,
            Screen::Output => Screen::FormatPackageManager,
            Screen::Done => Screen::Output,
        };
    }

    fn screen_index(&self) -> (usize, usize) {
        let master_path: Vec<Screen> = vec![
            Screen::Welcome,
            Screen::OsSelection,
            Screen::Distribution,
            Screen::Role,
            Screen::RuntimeSelection,
            Screen::CniSelection,
            Screen::AddonsSelection,
            Screen::Review,
            Screen::FormatSelection,
            Screen::FormatPackageManager,
            Screen::Output,
        ];
        let worker_path: Vec<Screen> = vec![
            Screen::Welcome,
            Screen::OsSelection,
            Screen::Distribution,
            Screen::Role,
            Screen::RuntimeSelection,
            Screen::WorkerConfig,
            Screen::Review,
            Screen::FormatSelection,
            Screen::FormatPackageManager,
            Screen::Output,
        ];
        let path = if self.config.role == Some(Role::Worker) {
            &worker_path
        } else {
            &master_path
        };
        let idx = path.iter().position(|s| *s == self.screen).unwrap_or(0);
        (idx + 1, path.len())
    }
}

pub fn run_wizard() -> io::Result<Config> {
    let mut terminal = ratatui::init();
    let result = run_app(&mut terminal);
    ratatui::restore();
    result
}

fn run_app(terminal: &mut ratatui::Terminal<impl ratatui::backend::Backend>) -> io::Result<Config> {
    let mut app = App::new();
    while !app.should_quit {
        terminal.draw(|f| render(f, &mut app))?;
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                handle_key(&mut app, key.code)?;
            }
        }
    }
    Ok(app.config)
}

fn centered_rect(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn render(frame: &mut Frame, app: &mut App) {
    let main = centered_rect(frame.area(), 80, 90);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(main);

    render_header(frame, chunks[0], app);
    render_content(frame, chunks[1], app);
    render_footer(frame, chunks[2], app);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let (step, total) = app.screen_index();
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    let title = format!(" k8s-installer  v{} ", VERSION);
    let step_text = format!(" Step {}/{} ", step, total);

    let header = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().cyan())
        .title(Line::from(Span::styled(
            title,
            Style::new().cyan().add_modifier(Modifier::BOLD),
        )))
        .title(
            Line::from(Span::styled(&step_text, Style::new().dim())).alignment(Alignment::Right),
        );

    frame.render_widget(header, area);
}

fn render_content(frame: &mut Frame, area: Rect, app: &mut App) {
    match app.screen {
        Screen::Welcome => render_welcome(frame, area),
        Screen::OsSelection => render_list_screen(
            frame,
            area,
            "Select Operating System",
            Os::all(),
            &mut app.os_state,
        ),
        Screen::Distribution => render_list_screen(
            frame,
            area,
            "Select Kubernetes Distribution",
            Distribution::all(),
            &mut app.dist_state,
        ),
        Screen::Role => render_role_screen(frame, area, app),
        Screen::RuntimeSelection => render_multi_select_screen(
            frame,
            area,
            "Select Container Runtime(s)",
            Runtime::all(),
            &app.runtime_selected,
            &mut app.runtime_list_state,
        ),
        Screen::CniSelection => render_list_screen(
            frame,
            area,
            "Select CNI Network Plugin",
            Cni::all(),
            &mut app.cni_state,
        ),
        Screen::AddonsSelection => render_multi_select_screen(
            frame,
            area,
            "Select Addons",
            Addon::all(),
            &app.addon_selected,
            &mut app.addon_list_state,
        ),
        Screen::WorkerConfig => render_worker_config(frame, area, app),
        Screen::Review => render_review(frame, area, app),
        Screen::FormatSelection => render_list_screen(
            frame,
            area,
            "Select Script Format",
            ScriptFormat::all(),
            &mut app.format_state,
        ),
        Screen::FormatPackageManager => render_list_screen(
            frame,
            area,
            "Select Package Manager (for Windows tools)",
            PackageManager::all(),
            &mut app.pm_state,
        ),
        Screen::Output => render_output(frame, area, app),
        Screen::Done => render_done(frame, area),
    }
}

fn render_welcome(frame: &mut Frame, area: Rect) {
    let logo = vec![
        "",
        "   ╔═══════════════════════════════════╗",
        "   ║                                   ║",
        "   ║     k8s-installer  v0.1.0         ║",
        "   ║     Kubernetes Cluster Setup      ║",
        "   ║                                   ║",
        "   ╚═══════════════════════════════════╝",
        "",
        "   This tool will guide you through",
        "   setting up a Kubernetes cluster.",
        "",
        "   Choose your distribution, container",
        "   runtime, CNI plugin, and addons.",
        "",
        "   Press any key to continue...",
        "",
    ];
    let text: Vec<Line> = logo
        .iter()
        .map(|s| {
            if s.contains("╔") || s.contains("║") || s.contains("╚") {
                Line::from(Span::styled(*s, Style::new().cyan()))
            } else if s.contains("k8s-installer") {
                Line::from(Span::styled(
                    *s,
                    Style::new().cyan().add_modifier(Modifier::BOLD),
                ))
            } else {
                Line::from(Span::raw(*s))
            }
        })
        .collect();

    let paragraph = Paragraph::new(Text::from(text))
        .block(Block::default())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

fn render_list_screen<'a, T: 'a>(
    frame: &mut Frame,
    area: Rect,
    title: &'a str,
    items: &'a [(T, &'a str, &'a str)],
    state: &mut ListState,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(4)])
        .split(area);

    let list_items: Vec<ListItem> = items
        .iter()
        .map(|(_, name, _)| ListItem::new(*name))
        .collect();

    let selected_idx = state.selected().unwrap_or(0);
    let description = items
        .get(selected_idx)
        .map(|(_, _, desc)| *desc)
        .unwrap_or("");

    let list = List::new(list_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(title)
                .title_style(Style::new().bold()),
        )
        .highlight_style(
            Style::new()
                .bg(Color::Cyan)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(list, chunks[0], state);

    let info = Paragraph::new(Line::from(Span::styled(description, Style::new().dim()))).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::new().dim()),
    );
    frame.render_widget(info, chunks[1]);
}

fn render_role_screen(frame: &mut Frame, area: Rect, app: &mut App) {
    let items = [
        (
            "Master (control-plane)",
            "Installs control-plane components, CNI, and addons",
        ),
        (
            "Worker (node)",
            "Installs runtimes and joins an existing cluster",
        ),
    ];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(4)])
        .split(area);

    let list_items: Vec<ListItem> = items.iter().map(|(name, _)| ListItem::new(*name)).collect();

    let selected_idx = app.role_state.selected().unwrap_or(0);
    let description = items.get(selected_idx).map(|(_, d)| *d).unwrap_or("");

    let list = List::new(list_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Select Node Role ")
                .title_style(Style::new().bold()),
        )
        .highlight_style(
            Style::new()
                .bg(Color::Cyan)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(list, chunks[0], &mut app.role_state);

    let info = Paragraph::new(Line::from(Span::styled(description, Style::new().dim()))).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::new().dim()),
    );
    frame.render_widget(info, chunks[1]);
}

fn render_multi_select_screen<'a, T: 'a>(
    frame: &mut Frame,
    area: Rect,
    title: &'a str,
    items: &'a [(T, &'a str, &'a str)],
    selected: &[bool],
    state: &mut ListState,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(4)])
        .split(area);

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, (_, name, _))| {
            let checkbox = if selected[i] { "☑" } else { "☐" };
            ListItem::new(format!(" {}  {}", checkbox, name))
        })
        .collect();

    let list = List::new(list_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(title)
                .title_style(Style::new().bold()),
        )
        .highlight_style(
            Style::new()
                .bg(Color::Cyan)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸");

    frame.render_stateful_widget(list, chunks[0], state);
}

fn render_worker_config(frame: &mut Frame, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Min(1),
        ])
        .split(area);

    let ip_style = if app.worker_focus == 0 {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };

    let ip_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" Master IP Address ")
        .border_style(ip_style);

    let ip_text = if app.worker_ip.is_empty() {
        "Enter the master node IP address..."
    } else {
        app.worker_ip.as_str()
    };
    let ip_para = Paragraph::new(ip_text).block(ip_block);
    frame.render_widget(ip_para, chunks[0]);

    let token_style = if app.worker_focus == 1 {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };

    let token_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" Join Token ")
        .border_style(token_style);

    let token_text = if app.worker_token.is_empty() {
        "Paste the join token from 'kubeadm token create --print-join-command'..."
    } else {
        app.worker_token.as_str()
    };
    let token_para = Paragraph::new(token_text).block(token_block);
    frame.render_widget(token_para, chunks[1]);

    if app.worker_focus == 0 {
        frame.set_cursor_position((
            chunks[0].x + 1 + app.worker_ip_cursor.min(app.worker_ip.len()) as u16,
            chunks[0].y + 1,
        ));
    } else {
        frame.set_cursor_position((
            chunks[1].x + 1 + app.worker_token_cursor.min(app.worker_token.len()) as u16,
            chunks[1].y + 1,
        ));
    }
}

fn render_review(frame: &mut Frame, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)])
        .split(area);

    let mut lines: Vec<Line> = Vec::new();

    let os_val = app
        .config
        .os
        .and_then(|o| {
            Os::all()
                .iter()
                .find(|(v, _, _)| *v == o)
                .map(|(_, n, _)| *n)
        })
        .unwrap_or("Not set");
    lines.push(Line::from(format!(" {:<16}  {}", "OS:", os_val)));

    let dist_val = app
        .config
        .distribution
        .and_then(|d| {
            Distribution::all()
                .iter()
                .find(|(v, _, _)| *v == d)
                .map(|(_, n, _)| *n)
        })
        .unwrap_or("Not set");
    lines.push(Line::from(format!(
        " {:<16}  {}",
        "Distribution:", dist_val
    )));

    let role_val = match app.config.role {
        Some(Role::Master) => "Master (control-plane)",
        Some(Role::Worker) => "Worker (node)",
        None => "Not set",
    };
    lines.push(Line::from(format!(" {:<16}  {}", "Role:", role_val)));

    let rt_val: Vec<&str> = app
        .config
        .runtimes
        .iter()
        .map(|r| {
            Runtime::all()
                .iter()
                .find(|(v, _, _)| *v == *r)
                .map(|(_, n, _)| *n)
                .unwrap_or("?")
        })
        .collect();
    lines.push(Line::from(format!(
        " {:<16}  {}",
        "Runtimes:",
        rt_val.join(", ")
    )));

    if app.config.role == Some(Role::Master) {
        let cni_val = app
            .config
            .cni
            .and_then(|c| {
                Cni::all()
                    .iter()
                    .find(|(v, _, _)| *v == c)
                    .map(|(_, n, _)| *n)
            })
            .unwrap_or("Not set");
        lines.push(Line::from(format!(" {:<16}  {}", "CNI:", cni_val)));

        let addon_vals: Vec<&str> = app
            .config
            .addons
            .iter()
            .map(|a| {
                Addon::all()
                    .iter()
                    .find(|(v, _, _)| *v == *a)
                    .map(|(_, n, _)| *n)
                    .unwrap_or("?")
            })
            .collect();
        let addon_str = if addon_vals.is_empty() {
            "None".to_string()
        } else {
            addon_vals.join(", ")
        };
        lines.push(Line::from(format!(" {:<16}  {}", "Addons:", addon_str)));
    }

    if let Some(ip) = &app.config.worker_master_ip {
        lines.push(Line::from(format!(" {:<16}  {}", "Master IP:", ip)));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " Press Enter to generate the script, Esc to go back",
        Style::new().dim(),
    )));

    let paragraph = Paragraph::new(Text::from(lines))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Configuration Review ")
                .title_style(Style::new().bold()),
        )
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, chunks[0]);
}

fn render_output(frame: &mut Frame, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(1),
        ])
        .split(area);

    let path_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" Script Path ")
        .border_style(Style::default().fg(Color::Cyan));

    let path_para = Paragraph::new(app.script_path.as_str()).block(path_block);
    frame.render_widget(path_para, chunks[0]);

    frame.set_cursor_position((
        chunks[0].x + 1 + app.script_cursor.min(app.script_path.len()) as u16,
        chunks[0].y + 1,
    ));

    let checkbox = if app.execute_after { "☑" } else { "☐" };
    let exec_text = format!(" {} Execute script after saving (requires sudo)", checkbox);
    let exec_para = Paragraph::new(exec_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );
    frame.render_widget(exec_para, chunks[1]);

    let format_name = match app.config.format {
        ScriptFormat::Bash => "Bash (Linux/macOS)",
        ScriptFormat::PowerShell => "PowerShell (Windows)",
    };
    let format_text = format!(" Format: {}", format_name);
    let format_para = Paragraph::new(format_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::new().dim()),
    );
    frame.render_widget(format_para, chunks[2]);
}

fn render_done(frame: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(Span::styled(
            " ✓ Script generated successfully! ",
            Style::new().green().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(" Returning to terminal..."),
    ];
    let paragraph = Paragraph::new(Text::from(text))
        .block(Block::default())
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, area);
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let hints = match app.screen {
        Screen::Welcome => "Press any key to continue",
        Screen::OsSelection
        | Screen::Distribution
        | Screen::Role
        | Screen::CniSelection
        | Screen::FormatSelection
        | Screen::FormatPackageManager => "↑↓ Navigate  |  Enter Select  |  Esc Back  |  q Quit",
        Screen::RuntimeSelection | Screen::AddonsSelection => {
            "↑↓ Navigate  |  Space Toggle  |  Enter Confirm  |  Esc Back  |  q Quit"
        }
        Screen::WorkerConfig => {
            "Tab Switch field  |  Type to enter  |  Enter Confirm  |  Esc Back  |  q Quit"
        }
        Screen::Review => "Enter Generate script  |  Esc Back  |  q Quit",
        Screen::Output => {
            "Type path  |  Space Toggle execute  |  Enter Confirm  |  Esc Back  |  q Quit"
        }
        Screen::Done => "",
    };

    let footer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().dim());

    let text = Paragraph::new(Line::from(Span::styled(
        format!(" {} ", hints),
        Style::new().dim(),
    )))
    .block(footer)
    .alignment(Alignment::Center);

    frame.render_widget(text, area);
}

fn handle_key(app: &mut App, key: KeyCode) -> io::Result<()> {
    match app.screen {
        Screen::Welcome => {
            app.next_screen();
        }
        Screen::OsSelection => {
            if handle_list_nav(key, &mut app.os_state, Os::all().len()) {
                let idx = app.os_state.selected().unwrap_or(0);
                app.config.os = Some(Os::all()[idx].0);
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::Distribution => {
            if handle_list_nav(key, &mut app.dist_state, Distribution::all().len()) {
                let idx = app.dist_state.selected().unwrap_or(0);
                app.config.distribution = Some(Distribution::all()[idx].0);
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::Role => {
            if handle_list_nav(key, &mut app.role_state, 2) {
                let idx = app.role_state.selected().unwrap_or(0);
                app.config.role = Some(if idx == 0 { Role::Master } else { Role::Worker });
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::RuntimeSelection => {
            if handle_multi_nav(key, &mut app.runtime_selected, &mut app.runtime_list_state) {
                app.config.runtimes = app
                    .runtime_selected
                    .iter()
                    .enumerate()
                    .filter(|(_, &s)| s)
                    .map(|(i, _)| Runtime::all()[i].0)
                    .collect();
                if app.config.runtimes.is_empty() {
                    app.runtime_selected[0] = true;
                    app.config.runtimes.push(Runtime::Containerd);
                }
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::CniSelection => {
            if handle_list_nav(key, &mut app.cni_state, Cni::all().len()) {
                let idx = app.cni_state.selected().unwrap_or(0);
                app.config.cni = Some(Cni::all()[idx].0);
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::AddonsSelection => {
            if handle_multi_nav(key, &mut app.addon_selected, &mut app.addon_list_state) {
                app.config.addons = app
                    .addon_selected
                    .iter()
                    .enumerate()
                    .filter(|(_, &s)| s)
                    .map(|(i, _)| Addon::all()[i].0)
                    .collect();
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::WorkerConfig => match key {
            KeyCode::Tab => {
                app.worker_focus = (app.worker_focus + 1) % 2;
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            KeyCode::Char(c) => {
                if app.worker_focus == 0 {
                    app.worker_ip.insert(app.worker_ip_cursor, c);
                    app.worker_ip_cursor += 1;
                } else {
                    app.worker_token.insert(app.worker_token_cursor, c);
                    app.worker_token_cursor += 1;
                }
            }
            KeyCode::Backspace => {
                if app.worker_focus == 0 && app.worker_ip_cursor > 0 {
                    app.worker_ip_cursor -= 1;
                    app.worker_ip.remove(app.worker_ip_cursor);
                } else if app.worker_focus == 1 && app.worker_token_cursor > 0 {
                    app.worker_token_cursor -= 1;
                    app.worker_token.remove(app.worker_token_cursor);
                }
            }
            KeyCode::Delete => {
                if app.worker_focus == 0 && app.worker_ip_cursor < app.worker_ip.len() {
                    app.worker_ip.remove(app.worker_ip_cursor);
                } else if app.worker_focus == 1 && app.worker_token_cursor < app.worker_token.len()
                {
                    app.worker_token.remove(app.worker_token_cursor);
                }
            }
            KeyCode::Left => {
                if app.worker_focus == 0 && app.worker_ip_cursor > 0 {
                    app.worker_ip_cursor -= 1;
                } else if app.worker_focus == 1 && app.worker_token_cursor > 0 {
                    app.worker_token_cursor -= 1;
                }
            }
            KeyCode::Right => {
                if app.worker_focus == 0 && app.worker_ip_cursor < app.worker_ip.len() {
                    app.worker_ip_cursor += 1;
                } else if app.worker_focus == 1 && app.worker_token_cursor < app.worker_token.len()
                {
                    app.worker_token_cursor += 1;
                }
            }
            KeyCode::Home => {
                if app.worker_focus == 0 {
                    app.worker_ip_cursor = 0;
                } else {
                    app.worker_token_cursor = 0;
                }
            }
            KeyCode::End => {
                if app.worker_focus == 0 {
                    app.worker_ip_cursor = app.worker_ip.len();
                } else {
                    app.worker_token_cursor = app.worker_token.len();
                }
            }
            KeyCode::Enter => {
                app.config.worker_master_ip = Some(app.worker_ip.clone());
                app.config.worker_token = Some(app.worker_token.clone());
                app.next_screen();
            }
            KeyCode::Esc => {
                app.prev_screen();
            }
            _ => {}
        },
        Screen::Review => match key {
            KeyCode::Enter => {
                app.next_screen();
            }
            KeyCode::Esc => {
                app.prev_screen();
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            _ => {}
        },
        Screen::FormatSelection => {
            if handle_list_nav(key, &mut app.format_state, ScriptFormat::all().len()) {
                let idx = app.format_state.selected().unwrap_or(0);
                app.config.format = ScriptFormat::all()[idx].0;
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::FormatPackageManager => {
            if handle_list_nav(key, &mut app.pm_state, PackageManager::all().len()) {
                let idx = app.pm_state.selected().unwrap_or(0);
                app.config.package_manager = PackageManager::all()[idx].0;
                app.next_screen();
            }
            if handle_back_or_quit(key, app) {
                return Ok(());
            }
        }
        Screen::Output => match key {
            KeyCode::Char(' ') => {
                app.execute_after = !app.execute_after;
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            KeyCode::Char(c) => {
                app.script_path.insert(app.script_cursor, c);
                app.script_cursor += 1;
            }
            KeyCode::Backspace => {
                if app.script_cursor > 0 {
                    app.script_cursor -= 1;
                    app.script_path.remove(app.script_cursor);
                }
            }
            KeyCode::Delete => {
                if app.script_cursor < app.script_path.len() {
                    app.script_path.remove(app.script_cursor);
                }
            }
            KeyCode::Left => {
                if app.script_cursor > 0 {
                    app.script_cursor -= 1;
                }
            }
            KeyCode::Right => {
                if app.script_cursor < app.script_path.len() {
                    app.script_cursor += 1;
                }
            }
            KeyCode::Home => {
                app.script_cursor = 0;
            }
            KeyCode::End => {
                app.script_cursor = app.script_path.len();
            }
            KeyCode::Enter => {
                let mut path = app.script_path.clone();
                if app.config.format == ScriptFormat::PowerShell && !path.ends_with(".ps1") {
                    path = path.trim_end_matches(".sh").to_string() + ".ps1";
                }
                app.config.script_path = path;
                app.config.execute_after = app.execute_after;
                app.should_quit = true;
            }
            KeyCode::Esc => {
                app.prev_screen();
            }
            _ => {}
        },
        Screen::Done => {
            app.should_quit = true;
        }
    }
    Ok(())
}

fn handle_list_nav(key: KeyCode, state: &mut ListState, len: usize) -> bool {
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            let i = state.selected().unwrap_or(0);
            if i > 0 {
                state.select(Some(i - 1));
            }
            false
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let i = state.selected().unwrap_or(0);
            if i + 1 < len {
                state.select(Some(i + 1));
            }
            false
        }
        KeyCode::Enter => true,
        _ => false,
    }
}

fn handle_multi_nav(key: KeyCode, selected: &mut [bool], state: &mut ListState) -> bool {
    let len = selected.len();
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            let i = state.selected().unwrap_or(0);
            if i > 0 {
                state.select(Some(i - 1));
            }
            false
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let i = state.selected().unwrap_or(0);
            if i + 1 < len {
                state.select(Some(i + 1));
            }
            false
        }
        KeyCode::Char(' ') => {
            let i = state.selected().unwrap_or(0);
            if i < selected.len() {
                selected[i] = !selected[i];
            }
            false
        }
        KeyCode::Enter => true,
        _ => false,
    }
}

fn handle_back_or_quit(key: KeyCode, app: &mut App) -> bool {
    match key {
        KeyCode::Esc => {
            app.prev_screen();
            true
        }
        KeyCode::Char('q') => {
            app.should_quit = true;
            true
        }
        _ => false,
    }
}
