//! SigmaOS-panel — panel layout + theme spec CLI.
//!
//! Commands:
//!   panel <spec-file>     spec lines:
//!                           panel <top|bottom|left|right> [height=N]
//!                           item <id> <type> [hidden] <position>
//!                           theme <name>
//!                           color <role> #rrggbb|r,g,b
//!                         prints panel + theme summary
//!   color <#rrggbb|r,g,b> normalize a color to #rrggbb

use sigmaos_panel::panel_items::{Panel, PanelItem, PanelItemType, PanelPosition};
use sigmaos_panel::theme::{Color, Theme};
use std::io::Write;
use std::process::ExitCode;

fn parse_color(s: &str) -> Option<Color> {
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(Color::rgb(r, g, b));
        }
    }
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() == 3 {
        return Some(Color::rgb(
            parts[0].trim().parse().ok()?,
            parts[1].trim().parse().ok()?,
            parts[2].trim().parse().ok()?,
        ));
    }
    None
}

fn parse_item_type(s: &str) -> Option<PanelItemType> {
    match s {
        "launcher" | "app-launcher" => Some(PanelItemType::AppLauncher),
        "taskbar" => Some(PanelItemType::Taskbar),
        "tray" | "system-tray" => Some(PanelItemType::SystemTray),
        "clock" => Some(PanelItemType::Clock),
        "workspace" | "workspace-indicator" => Some(PanelItemType::WorkspaceIndicator),
        "separator" => Some(PanelItemType::Separator),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: panel panel <spec-file> | color <color>");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "color" => {
            let Some(s) = args.get(1) else {
                eprintln!("usage: panel color <#rrggbb|r,g,b>");
                return ExitCode::from(2);
            };
            match parse_color(s) {
                Some(c) => {
                    println!("{}", c.to_hex());
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("bad color: {s}");
                    ExitCode::FAILURE
                }
            }
        }
        "panel" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: panel panel <spec-file>");
                return ExitCode::from(2);
            };
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error reading {path}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut panel: Option<Panel> = None;
            let mut theme: Option<Theme> = None;
            for (i, raw) in text.lines().enumerate() {
                let line = raw.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let err = |m: &str| {
                    eprintln!("{path}:{}: {m}", i + 1);
                    ExitCode::FAILURE
                };
                let mut it = line.split_whitespace();
                match it.next() {
                    Some("panel") => {
                        let Some(pos_s) = it.next() else {
                            return err("panel needs position");
                        };
                        let pos = match pos_s {
                            "top" => PanelPosition::Top,
                            "bottom" => PanelPosition::Bottom,
                            "left" => PanelPosition::Left,
                            "right" => PanelPosition::Right,
                            _ => return err("bad position"),
                        };
                        panel = Some(Panel::new(pos));
                    }
                    Some("item") => {
                        let (Some(id), Some(ty)) = (it.next(), it.next()) else {
                            return err("item needs <id> <type>");
                        };
                        let Some(p) = panel.as_mut() else {
                            return err("item before panel");
                        };
                        let Some(t) = parse_item_type(ty) else {
                            return err("bad item type");
                        };
                        let mut pos = p.item_count() as u32;
                        let mut hidden = false;
                        for a in it {
                            if a == "hidden" {
                                hidden = true;
                            } else if let Ok(n) = a.parse::<u32>() {
                                pos = n;
                            }
                        }
                        let mut item = PanelItem::new(id, t, pos);
                        item.visible = !hidden;
                        p.add_item(item);
                    }
                    Some("theme") => {
                        let name = it.collect::<Vec<_>>().join(" ");
                        if name.is_empty() {
                            return err("theme needs a name");
                        }
                        theme = Some(Theme::new(name));
                    }
                    Some("color") => {
                        let (Some(role), Some(val)) = (it.next(), it.next()) else {
                            return err("color needs <role> <value>");
                        };
                        let Some(c) = parse_color(val) else {
                            return err("bad color value");
                        };
                        if let Some(t) = theme.as_mut() {
                            t.set_property(role.to_string(), c.to_hex());
                        }
                    }
                    other => return err(&format!("unknown directive: {other:?}")),
                }
            }
            let out = std::io::stdout();
            let mut w = out.lock();
            if let Some(p) = &panel {
                writeln!(
                    w,
                    "panel pos={:?} height={} items={} visible={}",
                    p.position(),
                    p.height(),
                    p.item_count(),
                    p.visible_count()
                )
                .ok();
                for i in 0..p.item_count() {
                    // items are private; report via count only
                    let _ = i;
                }
            } else {
                writeln!(w, "no panel defined").ok();
            }
            if let Some(t) = theme {
                writeln!(w, "theme '{}' props={}", t.name, t.custom_properties.len()).ok();
                for (k, v) in &t.custom_properties {
                    writeln!(w, "  {k}={v}").ok();
                }
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
