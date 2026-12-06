//! agentbar：用 tmux 的 OSC 7501 pane 状态渲染顶栏 session tab 和底栏 window 标记。

use std::collections::BTreeMap;
use std::process::Command;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Debug)]
enum Status {
    Done,
    Running,
    Waiting,
}

impl Status {
    fn from_program_state(state: &str) -> Option<Self> {
        match state {
            "idle" | "done" | "error" => Some(Self::Done),
            "working" => Some(Self::Running),
            "blocked" => Some(Self::Waiting),
            _ => None,
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let current = args.next().unwrap_or_default();
    match current.as_str() {
        "win" => {
            if let Some(window) = args.next() {
                window_mark(&window);
            }
        }
        "--version" => println!("{}", env!("CARGO_PKG_VERSION")),
        "next" | "prev" => navigate(current == "next", &args.next().unwrap_or_default()),
        "at" => {
            let n = args.next().and_then(|s| s.parse::<usize>().ok());
            if let (Some(names), Some(n)) = (tmux_sessions(), n) {
                if let Some(target) = names.get(n.wrapping_sub(1)) {
                    switch_to(target);
                }
            }
        }
        _ => session_tabs(&current),
    }
}

fn session_tabs(current: &str) {
    let Ok(out) = Command::new("tmux")
        .args([
            "list-panes",
            "-a",
            "-F",
            "#{session_created}\t#{session_name}\t#{pane_program_state}",
        ])
        .output()
    else {
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut sessions = BTreeMap::new();
    for line in text.lines() {
        let Some((created, rest)) = line.split_once('\t') else {
            continue;
        };
        let (Ok(created), Some((session, state))) =
            (created.parse::<u64>(), rest.rsplit_once('\t'))
        else {
            continue;
        };
        let best = sessions.entry((created, session)).or_insert(None);
        *best = (*best).max(Status::from_program_state(state));
    }
    for (i, ((_, session), status)) in sessions.into_iter().enumerate() {
        let style = tab_style(status, session == current);
        print!("{style} {}│{session} #[default]─", i + 1);
    }
}

/// 按顶栏顺序切换到下一个/上一个 session
fn navigate(forward: bool, current: &str) {
    let Some(names) = tmux_sessions() else {
        return;
    };
    let Some(i) = names.iter().position(|n| n == current) else {
        return;
    };
    let target = if forward {
        &names[(i + 1) % names.len()]
    } else {
        &names[(i + names.len() - 1) % names.len()]
    };
    switch_to(target);
}

fn switch_to(target: &str) {
    let _ = Command::new("tmux")
        .args(["switch-client", "-t", &format!("={target}")])
        .status();
}

/// 所有 session 名，按创建时间排序：旧的在前，新建的追加在后
fn tmux_sessions() -> Option<Vec<String>> {
    let out = Command::new("tmux")
        .args(["list-sessions", "-F", "#{session_created}\t#{session_name}"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut order: Vec<(u64, String)> = text
        .lines()
        .filter_map(|l| {
            let (created, name) = l.split_once('\t')?;
            Some((created.parse().ok()?, name.to_string()))
        })
        .collect();
    order.sort();
    (!order.is_empty()).then(|| order.into_iter().map(|(_, s)| s).collect())
}

fn tab_style(status: Option<Status>, current: bool) -> &'static str {
    match status {
        Some(Status::Waiting) => "#[fg=black,bg=#E5C07B]",
        Some(Status::Running) => "#[fg=black,bg=#56B6C2]",
        _ if current => "#[fg=black,bg=green,bold]",
        _ => "#[fg=white,bg=colour238]",
    }
}

fn mark(status: Option<Status>) -> &'static str {
    match status {
        Some(Status::Waiting) => " 🔔",
        Some(Status::Running) => " ⚡",
        Some(Status::Done) => " 💤",
        None => "",
    }
}

fn window_mark(window: &str) {
    if window.is_empty() {
        return;
    }
    let Ok(out) = Command::new("tmux")
        .args(["list-panes", "-t", window, "-F", "#{pane_program_state}"])
        .output()
    else {
        return;
    };
    let status = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(Status::from_program_state)
        .max();
    print!("{}", mark(status));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_background_reflects_status() {
        assert_eq!(
            tab_style(Some(Status::Waiting), false),
            "#[fg=black,bg=#E5C07B]"
        );
        assert_eq!(
            tab_style(Some(Status::Running), false),
            "#[fg=black,bg=#56B6C2]"
        );
        assert_eq!(
            tab_style(Some(Status::Done), false),
            "#[fg=white,bg=colour238]"
        );
        assert_eq!(tab_style(None, false), "#[fg=white,bg=colour238]");
        assert_eq!(
            tab_style(Some(Status::Running), true),
            "#[fg=black,bg=#56B6C2]"
        );
        assert_eq!(
            tab_style(Some(Status::Done), true),
            "#[fg=black,bg=green,bold]"
        );
        assert_eq!(tab_style(None, true), "#[fg=black,bg=green,bold]");
    }
}
